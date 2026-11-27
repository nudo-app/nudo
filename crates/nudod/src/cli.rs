//! The `nudod` command line, in the library so tests can run it from their own binary.

use std::future::Future;
use std::io::IsTerminal;
use std::net::{IpAddr, SocketAddr};
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

use clap::{Args as ClapArgs, Parser, Subcommand};
use nudo_core::Store;
use nudo_core::api::{CLIENT_HEADER, PAIRING_CODE_MINUTES, PairLink};
use nudo_core::config::{self, resolve, resolve_opt};
use tokio::task::JoinSet;

use crate::sessions::EnvToken;
use crate::{AppState, BackupSettings, Cidr, router};

/// nudo server: owns the task database and serves the HTTP API.
#[derive(Parser)]
#[command(version = nudo_core::VERSION)]
struct Args {
    /// SQLite database file, created if missing.
    /// Default: `$XDG_DATA_HOME/nudo/nudo.db` (usually `~/.local/share/nudo/nudo.db`).
    #[arg(long, env = "NUDO_DB")]
    db: Option<PathBuf>,

    /// Address to listen on. Use `tailscale:<port>` to bind only to this machine's
    /// Tailscale IPv4 address.
    #[arg(long, env = "NUDO_LISTEN", default_value = "127.0.0.1:7878")]
    listen: String,

    /// Optional bearer token required by every existing route except `/health`. At least 32
    /// characters, e.g. `openssl rand -hex 24`.
    #[arg(long, env = "NUDO_TOKEN", hide_env_values = true)]
    token: Option<String>,

    /// Take automatic snapshots (`[backup] enabled` in the config file). Default: true.
    #[arg(long, env = "NUDO_BACKUP_ENABLED", value_name = "BOOL")]
    backup_enabled: Option<bool>,

    /// Folder for snapshots (`[backup] dir`). Default: `backups/` next to the database.
    #[arg(long, env = "NUDO_BACKUP_DIR")]
    backup_dir: Option<String>,

    /// Most recent snapshots to keep (`[backup] keep`). Default: 10.
    #[arg(long, env = "NUDO_BACKUP_KEEP")]
    backup_keep: Option<usize>,

    /// Also keep one snapshot per day for this many days (`[backup] days`). Default: 30.
    #[arg(long, env = "NUDO_BACKUP_DAYS")]
    backup_days: Option<u32>,

    /// Seconds without changes before a snapshot, and at most 6 times that after the first change (`[backup] delay`). Default: 300.
    #[arg(long, env = "NUDO_BACKUP_DELAY", value_name = "SECONDS")]
    backup_delay: Option<u64>,

    /// Seconds added to every request except `/health`, to try clients on a slow
    /// connection. Accepts fractions, such as 0.3. Default: none.
    #[arg(long, env = "NUDO_DELAY", value_name = "SECONDS", value_parser = parse_delay)]
    delay: Option<Duration>,

    /// Days a deleted task is kept before it is removed for good. Checked at startup and
    /// then every 24 hours. 0 keeps deleted tasks forever.
    #[arg(
        long,
        env = "NUDO_PURGE_AFTER",
        value_name = "DAYS",
        default_value_t = 90
    )]
    purge_after: u32,

    /// Proxies whose `X-Forwarded-For` header is believed: IP addresses or networks
    /// (`10.0.0.0/8`) separated by commas. Replaces the default, loopback, which serves
    /// Tailscale Serve and a proxy on this machine.
    #[arg(
        long,
        env = "NUDO_TRUSTED_PROXIES",
        value_name = "IPS",
        value_delimiter = ',',
        value_parser = clap::value_parser!(Cidr)
    )]
    trusted_proxies: Vec<Cidr>,

    /// Check that a server answers on the --listen address and exit with 0 (healthy) or
    /// 1. Meant for container healthchecks.
    #[arg(long)]
    health_check: bool,

    #[command(subcommand)]
    command: Option<ServerCommand>,
}

#[derive(Subcommand)]
enum ServerCommand {
    /// Manage the devices that can use this server.
    Device {
        #[command(subcommand)]
        command: DeviceCommand,
    },
}

#[derive(Subcommand)]
enum DeviceCommand {
    /// Create a single-use code to pair a new device, from the machine the database is on.
    ///
    /// It only creates the code, never a token, and needs no session: whoever can open the
    /// database is the root of trust. It is also the way back in when no device is left.
    Add(AddDevice),
}

#[derive(ClapArgs)]
struct AddDevice {
    /// What the new device will be called.
    name: String,

    /// The address the new device reaches this server at, to print the exact command to run
    /// there.
    #[arg(long, value_name = "URL")]
    url: Option<String>,
}

fn parse_delay(seconds: &str) -> Result<Duration, String> {
    let seconds: f64 = seconds
        .parse()
        .map_err(|e: std::num::ParseFloatError| e.to_string())?;
    Duration::try_from_secs_f64(seconds).map_err(|e| e.to_string())
}

/// The purge retention for `--purge-after`: `None` (disabled) for 0 days.
fn purge_retention(days: u32) -> Option<chrono::TimeDelta> {
    (days > 0).then(|| chrono::TimeDelta::days(days.into()))
}

/// Flags and environment first, then the config file, then defaults.
fn backup_settings(
    args: &Args,
    file: &config::BackupSection,
    db: &std::path::Path,
) -> Result<Option<BackupSettings>, String> {
    let enabled = resolve(
        args.backup_enabled,
        file.enabled,
        config::DEFAULT_BACKUP_ENABLED,
    );
    if !enabled.value {
        return Ok(None);
    }
    let dir = match resolve_opt(args.backup_dir.as_deref(), file.dir.as_deref()).value {
        Some(dir) => config::expand_tilde(dir),
        None => db
            .parent()
            .unwrap_or(std::path::Path::new("."))
            .join("backups"),
    };
    if dir.to_str().is_none() {
        return Err(format!("backup.dir is not valid UTF-8: {}", dir.display()));
    }
    Ok(Some(BackupSettings {
        dir,
        keep: resolve(args.backup_keep, file.keep, BackupSettings::DEFAULT_KEEP).value,
        days: resolve(args.backup_days, file.days, BackupSettings::DEFAULT_DAYS).value,
        delay: Duration::from_secs(
            resolve(
                args.backup_delay,
                file.delay,
                config::DEFAULT_BACKUP_DELAY_SECS,
            )
            .value,
        ),
    }))
}

/// Parses the flags and runs the server until it is asked to stop: the whole of `nudod`.
pub fn main() -> Result<(), Box<dyn std::error::Error>> {
    // No color codes when logging to a file (e.g. when auto-started by `nudo`).
    tracing_subscriber::fmt()
        .with_ansi(std::io::stdout().is_terminal())
        .init();
    let args = Args::parse();
    if let Some(ServerCommand::Device {
        command: DeviceCommand::Add(add),
    }) = &args.command
    {
        let db = resolve_db(&args)?;
        let has_token = args.token.as_deref().is_some_and(|t| !t.is_empty());
        return device_add(&db, has_token, add, &mut std::io::stdout().lock());
    }
    if args.health_check {
        let mut addr = listen_addr(&args.listen)?;
        // A server bound to every interface is reachable on loopback.
        if addr.ip().is_unspecified() {
            addr.set_ip(std::net::Ipv4Addr::LOCALHOST.into());
        }
        let healthy = probe(addr, Duration::from_secs(3));
        std::process::exit(i32::from(!healthy));
    }
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?
        .block_on(serve(args))
}

#[allow(
    clippy::cognitive_complexity,
    reason = "false positive: clippy counts the desugaring of ? and .await in this async fn; SonarQube and rust-code-analysis rate it under 15"
)]
async fn serve(args: Args) -> Result<(), Box<dyn std::error::Error>> {
    let config::Loaded { file, unknown_keys } = config::load_server()?;
    for key in &unknown_keys {
        tracing::warn!(key, "unknown config key ignored");
    }

    crate::sessions::check_env_token(args.token.as_deref())?;
    let addr = listen_addr(&args.listen)?;
    // Bind before touching the database: if two servers start at once (e.g. two `nudo`
    // commands auto-starting one), the loser fails here and never opens the file.
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .map_err(|e| format!("cannot listen on {addr}: {e}"))?;

    let db = resolve_db(&args)?;
    if let Some(dir) = db.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir)?;
    }
    let store = Store::open(&db)?;
    // Log the absolute path so it is always clear which database is in use.
    let db = db.canonicalize()?;
    let mut state = AppState::try_new(store, args.token.clone())?;
    match backup_settings(&args, &file.backup, &db)? {
        Some(settings) => {
            tracing::info!(
                "backups in {} (keep {}, one a day for {} days, {}s after the last change)",
                settings.dir.display(),
                settings.keep,
                settings.days,
                settings.delay.as_secs()
            );
            state = state.with_backups(settings);
        }
        None => tracing::warn!("backups are disabled"),
    }
    match purge_retention(args.purge_after) {
        Some(retention) => {
            tracing::info!(
                "purging tasks deleted more than {} days ago, every 24 hours",
                args.purge_after
            );
            state = state.with_purge(retention);
        }
        None => tracing::info!("purge of deleted tasks is disabled"),
    }
    if let Some(delay) = args.delay.filter(|delay| !delay.is_zero()) {
        tracing::warn!("every request but /health takes {delay:?} longer (--delay)");
        state = state.with_delay(delay);
    }

    if !args.trusted_proxies.is_empty() {
        tracing::info!("trusting X-Forwarded-For from {:?}", args.trusted_proxies);
        state = state.with_trusted_proxies(args.trusted_proxies.clone());
    }
    state = accept_hosts(state, addr);
    log_session_requirement(&state, addr).await?;

    tracing::info!("nudod listening on {addr}, database {}", db.display());
    let mut loops = JoinSet::new();
    spawn_loop(
        &mut loops,
        "backup loop",
        &state,
        state.clone().run_backups(),
    );
    spawn_loop(&mut loops, "purge loop", &state, state.clone().run_purge());
    spawn_loop(
        &mut loops,
        "session flush",
        &state,
        state.clone().run_session_flush(),
    );
    let app = router(state.clone()).into_make_service_with_connect_info::<SocketAddr>();
    let served = serve_until_shutdown(listener, app, state.clone(), DRAIN_TIMEOUT).await;
    // Whatever ended the server, the loops must end too.
    state.shutdown();
    // The loops end on shutdown, the session flush included; the last snapshot comes after
    // them, so it has every write. The marker only follows a drain that finished. Every loop
    // is awaited even when the server failed or another loop fell. A loop that panicked has
    // already requested the shutdown, and `drained?` makes `nudod` exit with an error so
    // that the autostart or the container's restart policy starts it again.
    let drained = drain_loops(loops).await;
    state
        .finish_backups(matches!(served, Ok(Drain::Finished)))
        .await;
    served?;
    drained?;
    Ok(())
}

/// How long open connections get to finish once a shutdown is requested (ADR 0057).
const DRAIN_TIMEOUT: Duration = Duration::from_secs(10);

/// How the server stopped: every connection finished, or the drain timed out.
#[derive(Debug, PartialEq, Eq)]
enum Drain {
    Finished,
    TimedOut,
}

/// Serves until a shutdown is requested, then gives open connections `drain` to finish.
/// Connections still open after that are not waited for: they close when the runtime
/// shuts down as `nudod` exits.
async fn serve_until_shutdown(
    listener: tokio::net::TcpListener,
    app: axum::extract::connect_info::IntoMakeServiceWithConnectInfo<axum::Router, SocketAddr>,
    state: AppState,
    drain: Duration,
) -> std::io::Result<Drain> {
    let watcher = state.clone();
    let serving = axum::serve(listener, app).with_graceful_shutdown(shutdown_signal(state));
    tokio::select! {
        served = serving => served.map(|()| Drain::Finished),
        () = async {
            watcher.shutdown_requested().await;
            tokio::time::sleep(drain).await;
        } => {
            tracing::warn!("open connections did not finish in {drain:?}; closing them");
            Ok(Drain::TimedOut)
        }
    }
}

/// Runs a background loop so that a panic is logged when it happens, not at shutdown, and
/// reported by [`drain_loops`]. A loop that panics shuts the server down; one that returns
/// without a panic (no backups or purge configured) does not.
fn spawn_loop(
    loops: &mut JoinSet<Result<(), String>>,
    name: &'static str,
    state: &AppState,
    work: impl Future<Output = ()> + Send + 'static,
) {
    let state = state.clone();
    loops.spawn(async move {
        tokio::spawn(work).await.map_err(|err| {
            tracing::error!("{name} stopped: {err}; shutting down");
            state.shutdown();
            format!("{name} stopped: {err}")
        })
    });
}

/// Waits for every loop, whatever the others did, and fails if any of them fell.
async fn drain_loops(mut loops: JoinSet<Result<(), String>>) -> Result<(), String> {
    let mut failure = None;
    while let Some(joined) = loops.join_next().await {
        match joined {
            Ok(Ok(())) => {}
            Ok(Err(reason)) => failure = Some(reason),
            Err(err) => failure = Some(format!("a background task failed: {err}")),
        }
    }
    failure.map_or(Ok(()), Err)
}

/// Says at startup whether sessions are required and why (ADR 0048, R1), or what an open
/// server refuses.
async fn log_session_requirement(
    state: &AppState,
    addr: SocketAddr,
) -> Result<(), Box<dyn std::error::Error>> {
    if state.session_required() {
        log_session_required(state).await
    } else {
        log_open_mode(addr);
        Ok(())
    }
}

fn log_open_mode(addr: SocketAddr) {
    if !addr.ip().is_loopback() {
        tracing::warn!(
            "listening on {addr} without a token: anyone who can reach it has full access"
        );
    }
    tracing::info!("{}", tokenless_refusals(addr));
}

async fn log_session_required(state: &AppState) -> Result<(), Box<dyn std::error::Error>> {
    let store = state.store().await;
    let (info, warning) = session_requirement(
        state.env_token(),
        store.session_count()?,
        store.active_env_session()?.is_some(),
    );
    tracing::info!("{info}");
    if let Some(warning) = warning {
        tracing::warn!("{warning}");
    }
    Ok(())
}

/// The startup line that says why a session is required and, when `NUDO_TOKEN` is gone but
/// its session is still valid, a warning about it.
fn session_requirement(
    env_token: EnvToken,
    sessions: u64,
    env_session_active: bool,
) -> (String, Option<&'static str>) {
    if env_token != EnvToken::Unset {
        let warning = (env_token == EnvToken::Revoked).then_some(
            "the session of NUDO_TOKEN was revoked, so every request with it is refused; \
             set a new NUDO_TOKEN or pair a device",
        );
        return (
            format!("a session is required: NUDO_TOKEN is set ({sessions} sessions)"),
            warning,
        );
    }
    let warning = env_session_active.then_some(
        "the session of the previous NUDO_TOKEN is still valid; \
         revoke it with `nudo device revoke NUDO_TOKEN` if it should not be",
    );
    (
        format!(
            "a session is required: {sessions} sessions in the database, and NUDO_TOKEN is not set"
        ),
        warning,
    )
}

/// Off loopback, clients reach the server by a tailnet or LAN name, so without a token
/// it accepts any `Host` there (see `cross_site`).
fn accept_hosts(state: AppState, addr: SocketAddr) -> AppState {
    if addr.ip().is_loopback() {
        state
    } else {
        state.with_any_host()
    }
}

/// The startup line that says what a server without a token refuses (see `cross_site`).
fn tokenless_refusals(addr: SocketAddr) -> String {
    let host = if addr.ip().is_loopback() {
        "requests not addressed to localhost or a loopback IP, "
    } else {
        ""
    };
    format!(
        "without a token, {host}requests from web pages served elsewhere and writes without \
         the {CLIENT_HEADER} header are refused"
    )
}

/// The database file: `--db` or `NUDO_DB`, or the default one.
fn resolve_db(args: &Args) -> Result<PathBuf, Box<dyn std::error::Error>> {
    match args.db.clone() {
        Some(db) => Ok(db),
        None => default_db_path(),
    }
}

/// `nudod device add`: creates a pairing code in the database at `db` and tells how to use
/// it on `out`. `has_token` is whether this process has a `NUDO_TOKEN`.
///
/// With no token and no session in the database there is nothing to protect, so the server
/// is in open mode and a code is refused (ADR 0048, R2).
fn device_add(
    db: &std::path::Path,
    has_token: bool,
    add: &AddDevice,
    out: &mut impl std::io::Write,
) -> Result<(), Box<dyn std::error::Error>> {
    // Checked first: a code must not be created for a URL that is then refused.
    let url = add.url.as_deref().map(public_url).transpose()?;
    // A mistyped path would create an empty database and print a code no server accepts.
    if !db.is_file() {
        return Err(format!(
            "there is no database at {}; pass the server's with --db or NUDO_DB",
            db.display()
        )
        .into());
    }
    let mut store = Store::open_existing(db).map_err(|e| open_failure(db, &e))?;
    if !has_token && store.session_count()? == 0 {
        return Err(
            "this server requires no session (no NUDO_TOKEN and no devices), so there \
                    is nothing to pair; set NUDO_TOKEN, as the server runs with it, and try again"
                .into(),
        );
    }
    let pairing = store.create_pairing(&add.name, chrono::Utc::now())?;
    let server = url.unwrap_or("<server-url>");
    writeln!(
        out,
        "Pairing code for {:?}, valid once for {PAIRING_CODE_MINUTES} minutes:\n\n    {}\n\n\
         On the new device, run:\n\n    nudo login {server} {}",
        add.name.trim(),
        pairing.code,
        pairing.code,
    )?;
    if let Some(url) = url {
        let link = PairLink::new(url, &pairing.code).to_uri();
        if let Some(qr) = qr(&link) {
            writeln!(out, "\nOr scan this QR code with the nudo app:\n\n{qr}")?;
        }
    }
    Ok(())
}

/// The address given with `--url`, as `nudo login` takes it: without trailing slashes, an
/// `http` or `https` address with a host, and no query or fragment, which cannot go
/// before a route.
fn public_url(raw: &str) -> Result<&str, String> {
    let url = raw.trim().trim_end_matches('/');
    let host = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .unwrap_or_default();
    if host.is_empty() || host.starts_with('/') || url.contains(['?', '#']) {
        return Err(format!(
            "--url must be an http or https address with a host and no query or fragment, \
             such as https://nudo.example/nudo: {raw:?}"
        ));
    }
    Ok(url)
}

/// `link` as a QR code drawn with block characters, light modules as blocks, as it must be
/// on a dark terminal; `None` if it is too long for one.
fn qr(link: &str) -> Option<String> {
    use qrcode::render::unicode::Dense1x2;

    let code = qrcode::QrCode::new(link.as_bytes()).ok()?;
    Some(
        code.render::<Dense1x2>()
            .dark_color(Dense1x2::Light)
            .light_color(Dense1x2::Dark)
            .quiet_zone(true)
            .build(),
    )
}

/// Why the database could not be opened, in words: a locked one is usually a migration of
/// the running server.
fn open_failure(db: &std::path::Path, err: &nudo_core::Error) -> String {
    if let nudo_core::Error::SchemaVersion { database, expected } = err {
        let older = database.is_none_or(|v| v < *expected);
        let advice = if older {
            "start this version of nudod once so that it migrates the database, then try again"
        } else {
            "run the `nudod device add` of the server's version"
        };
        format!(
            "the database {} is not at this version's schema ({err}); {advice}",
            db.display()
        )
    } else if is_locked(err) {
        format!(
            "the database {} is locked by another process, perhaps the server while it \
             migrates; try again in a moment",
            db.display()
        )
    } else {
        format!("cannot open the database {}: {err}", db.display())
    }
}

/// Whether SQLite said the database is busy or locked, also while `refinery` applied the
/// migrations, which wraps the SQLite error.
fn is_locked(err: &nudo_core::Error) -> bool {
    let busy = |e: &rusqlite::Error| {
        matches!(
            e,
            rusqlite::Error::SqliteFailure(f, _)
                if matches!(
                    f.code,
                    rusqlite::ErrorCode::DatabaseBusy | rusqlite::ErrorCode::DatabaseLocked
                )
        )
    };
    match err {
        nudo_core::Error::Db(e) => busy(e),
        nudo_core::Error::Migration(e) => {
            let mut source = std::error::Error::source(e);
            while let Some(cause) = source {
                if cause.downcast_ref::<rusqlite::Error>().is_some_and(busy) {
                    return true;
                }
                source = cause.source();
            }
            false
        }
        _ => false,
    }
}

fn default_db_path() -> Result<PathBuf, Box<dyn std::error::Error>> {
    Ok(config::data_dir()
        .ok_or("HOME is not set; pass --db")?
        .join("nudo.db"))
}

fn listen_addr(listen: &str) -> Result<SocketAddr, Box<dyn std::error::Error>> {
    let Some(port) = listen.strip_prefix("tailscale:") else {
        return Ok(listen.parse()?);
    };
    let out = Command::new("tailscale").args(["ip", "-4"]).output()?;
    if !out.status.success() {
        return Err(format!(
            "`tailscale ip -4` failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        )
        .into());
    }
    let ip: IpAddr = String::from_utf8(out.stdout)?
        .lines()
        .next()
        .ok_or("`tailscale ip -4` returned no address")?
        .trim()
        .parse()?;
    Ok(SocketAddr::new(ip, port.parse()?))
}

/// Asks the server at `addr` for `/health`. True if it answers 200 within `timeout`.
/// Used by `nudod --health-check`, which container healthchecks run (the image has no
/// curl or wget).
fn probe(addr: SocketAddr, timeout: Duration) -> bool {
    use std::io::{Read, Write};

    let Ok(mut stream) = std::net::TcpStream::connect_timeout(&addr, timeout) else {
        return false;
    };
    let _ = stream.set_read_timeout(Some(timeout));
    let _ = stream.set_write_timeout(Some(timeout));
    let request = "GET /health HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n";
    if stream.write_all(request.as_bytes()).is_err() {
        return false;
    }
    let mut head = [0u8; 12];
    stream.read_exact(&mut head).is_ok() && head.starts_with(b"HTTP/1.1 200")
}

/// Waits for Ctrl-C, SIGTERM or `POST /shutdown`, then tells open streams to end.
async fn shutdown_signal(state: AppState) {
    tokio::select! {
        () = ctrl_c_or_never() => {},
        () = terminate_or_never() => {},
        () = state.shutdown_requested() => {},
    }
    tracing::info!("shutting down");
    state.shutdown();
}

async fn ctrl_c_or_never() {
    never_if_failed("Ctrl-C", tokio::signal::ctrl_c().await).await;
}

#[cfg(unix)]
async fn terminate_or_never() {
    use tokio::signal::unix::{SignalKind, signal};
    match signal(SignalKind::terminate()) {
        Ok(mut sig) => {
            let received = sig.recv().await.ok_or_else(|| {
                std::io::Error::new(std::io::ErrorKind::BrokenPipe, "the signal stream closed")
            });
            never_if_failed("SIGTERM", received).await;
        }
        Err(err) => never_if_failed::<()>("SIGTERM", Err(err)).await,
    }
}

#[cfg(not(unix))]
async fn terminate_or_never() {
    std::future::pending::<()>().await;
}

/// Returns when `signal` arrived. A signal that cannot be watched is logged and never
/// resolves, so it does not shut the server down; `POST /shutdown` still works.
async fn never_if_failed<T>(name: &str, signal: std::io::Result<T>) {
    if let Err(err) = signal {
        tracing::error!("cannot wait for {name}: {err}; it will not stop the server");
        std::future::pending::<()>().await;
    }
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;
    use config::{KEYS, Owner};

    use super::*;

    #[test]
    fn every_server_key_has_a_flag_and_env_var() {
        let command = Args::command();
        for key in KEYS.iter().filter(|k| k.owner == Owner::Server) {
            let found = command
                .get_arguments()
                .any(|arg| arg.get_env() == Some(std::ffi::OsStr::new(key.env)));
            assert!(found, "{} has no flag reading {}", key.name, key.env);
        }
    }

    #[cfg(unix)]
    #[test]
    fn backup_settings_rejects_a_dir_that_is_not_utf8() {
        use std::os::unix::ffi::OsStrExt;

        let args = Args::parse_from(["nudod"]);
        let db = std::path::Path::new(std::ffi::OsStr::from_bytes(b"/data-\xff/nudo.db"));
        let err = backup_settings(&args, &config::BackupSection::default(), db).unwrap_err();
        assert!(err.contains("backup.dir"), "{err}");
    }

    #[test]
    fn the_startup_log_says_why_a_session_is_required() {
        let (line, warning) = session_requirement(EnvToken::Valid, 1, true);
        assert!(line.contains("NUDO_TOKEN is set"), "{line}");
        assert_eq!(warning, None);
        let (_, warning) = session_requirement(EnvToken::Revoked, 1, false);
        assert!(warning.unwrap().contains("was revoked"));

        let (line, warning) = session_requirement(EnvToken::Unset, 3, false);
        assert!(line.contains("3 sessions in the database"), "{line}");
        assert_eq!(warning, None);

        let (_, warning) = session_requirement(EnvToken::Unset, 3, true);
        assert!(warning.unwrap().contains("nudo device revoke NUDO_TOKEN"));
    }

    #[test]
    fn a_locked_database_is_explained_and_any_other_failure_is_passed_on() {
        let db = std::path::Path::new("/data/nudo.db");
        let busy = nudo_core::Error::Db(rusqlite::Error::SqliteFailure(
            rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_BUSY),
            None,
        ));
        let message = open_failure(db, &busy);
        assert!(message.contains("locked by another process"), "{message}");
        assert!(message.contains("/data/nudo.db"), "{message}");

        let other = nudo_core::Error::Corrupt("bad".into());
        let message = open_failure(db, &other);
        assert!(message.starts_with("cannot open the database /data/nudo.db"));
    }

    #[test]
    fn device_add_parses_a_name_and_an_optional_url() {
        let args = Args::try_parse_from(["nudod", "device", "add", "phone", "--url", "https://x"])
            .unwrap();
        let Some(ServerCommand::Device {
            command: DeviceCommand::Add(add),
        }) = args.command
        else {
            panic!("a device command was expected");
        };
        assert_eq!(add.name, "phone");
        assert_eq!(add.url.as_deref(), Some("https://x"));
        assert!(Args::try_parse_from(["nudod"]).unwrap().command.is_none());
    }

    #[test]
    fn the_delay_takes_fractions_of_a_second() {
        assert_eq!(parse_delay("3"), Ok(Duration::from_secs(3)));
        assert_eq!(parse_delay("0.3"), Ok(Duration::from_millis(300)));
        for wrong in ["-1", "NaN", "soon", ""] {
            assert!(parse_delay(wrong).is_err(), "{wrong}");
        }
    }

    #[test]
    fn trusted_proxies_take_a_comma_separated_list_of_addresses_and_networks() {
        let args =
            Args::try_parse_from(["nudod", "--trusted-proxies", "10.0.0.0/8,fd00::1"]).unwrap();
        assert_eq!(args.trusted_proxies.len(), 2);
        assert!(args.trusted_proxies[0].contains("10.9.9.9".parse().unwrap()));
        assert!(
            Args::try_parse_from(["nudod", "--trusted-proxies", "10.0.0.0/40"]).is_err(),
            "a prefix beyond 32 is refused"
        );
    }

    #[test]
    fn purge_after_defaults_to_90_days_and_0_disables_it() {
        assert_eq!(purge_retention(0), None);
        assert_eq!(purge_retention(90), Some(chrono::TimeDelta::days(90)));
        // Not read from the environment, so a NUDO_PURGE_AFTER set here can't skew it.
        let args = Args::try_parse_from(["nudod", "--purge-after", "90"]).unwrap();
        assert_eq!(args.purge_after, 90);
        let default = Args::command()
            .get_arguments()
            .find(|arg| arg.get_id() == "purge_after")
            .unwrap()
            .get_default_values()
            .to_vec();
        assert_eq!(default, ["90"]);
    }

    #[test]
    fn only_a_loopback_server_checks_the_host() {
        let state = || AppState::new(Store::open_in_memory().unwrap(), None);
        for loopback in ["127.0.0.1:7878", "127.0.0.2:7878", "[::1]:7878"] {
            let state = accept_hosts(state(), loopback.parse().unwrap());
            assert!(!state.any_host, "{loopback}");
        }
        for beyond in ["100.64.0.1:7878", "0.0.0.0:7878", "[::]:7878"] {
            let state = accept_hosts(state(), beyond.parse().unwrap());
            assert!(state.any_host, "{beyond}");
        }
    }

    #[test]
    fn the_tokenless_startup_line_names_the_host_rule_only_on_loopback() {
        let loopback = tokenless_refusals("127.0.0.1:7878".parse().unwrap());
        assert!(loopback.contains("localhost"), "{loopback}");
        assert!(loopback.contains(CLIENT_HEADER), "{loopback}");
        let tailnet = tokenless_refusals("100.64.0.1:7878".parse().unwrap());
        assert!(!tailnet.contains("localhost"), "{tailnet}");
        assert!(tailnet.contains(CLIENT_HEADER), "{tailnet}");
    }

    #[tokio::test]
    async fn probe_reports_whether_the_server_answers() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let state = AppState::new(Store::open_in_memory().unwrap(), Some("secret".into()));
        tokio::spawn(
            axum::serve(
                listener,
                router(state).into_make_service_with_connect_info::<SocketAddr>(),
            )
            .into_future(),
        );

        // /health needs no token, so a server with one is still healthy.
        let up = tokio::task::spawn_blocking(move || probe(addr, Duration::from_secs(2)));
        assert!(up.await.unwrap());

        let closed = std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap();
        let down = tokio::task::spawn_blocking(move || probe(closed, Duration::from_secs(2)));
        assert!(!down.await.unwrap());
    }

    #[tokio::test]
    async fn a_failing_signal_never_ends_the_wait() {
        let failed = never_if_failed::<()>("test", Err(std::io::Error::other("no signals")));
        assert!(
            tokio::time::timeout(Duration::from_millis(100), failed)
                .await
                .is_err()
        );
        let arrived = never_if_failed("test", Ok(()));
        assert!(
            tokio::time::timeout(Duration::from_millis(100), arrived)
                .await
                .is_ok()
        );
    }

    #[tokio::test]
    async fn a_panicking_loop_is_logged_and_the_others_are_awaited() {
        use std::sync::Arc;
        use std::sync::atomic::{AtomicBool, Ordering};

        let finished = Arc::new(AtomicBool::new(false));
        let state = AppState::new(Store::open_in_memory().unwrap(), None);
        let mut loops = JoinSet::new();
        spawn_loop(&mut loops, "failing loop", &state, async { panic!("boom") });
        let flag = finished.clone();
        spawn_loop(&mut loops, "slow loop", &state, async move {
            tokio::time::sleep(Duration::from_millis(100)).await;
            flag.store(true, Ordering::SeqCst);
        });
        let drained = drain_loops(loops).await;
        assert!(finished.load(Ordering::SeqCst));
        assert!(drained.unwrap_err().contains("failing loop stopped"));
    }

    #[tokio::test]
    async fn a_panicking_loop_shuts_the_server_down() {
        let state = AppState::new(Store::open_in_memory().unwrap(), None);
        let mut loops = JoinSet::new();
        spawn_loop(&mut loops, "failing loop", &state, async { panic!("boom") });
        tokio::time::timeout(Duration::from_secs(1), state.shutdown_requested())
            .await
            .expect("the panic requests a shutdown");
        assert!(drain_loops(loops).await.is_err());
    }

    #[tokio::test]
    async fn a_loop_that_returns_leaves_the_server_running() {
        let state = AppState::new(Store::open_in_memory().unwrap(), None);
        let mut loops = JoinSet::new();
        spawn_loop(&mut loops, "idle loop", &state, async {});
        assert!(drain_loops(loops).await.is_ok());
        assert!(
            tokio::time::timeout(Duration::from_millis(100), state.shutdown_requested())
                .await
                .is_err()
        );
    }

    #[tokio::test]
    async fn a_shutdown_without_open_connections_finishes_the_drain() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let state = AppState::new(Store::open_in_memory().unwrap(), None);
        let app = router(state.clone()).into_make_service_with_connect_info::<SocketAddr>();
        let server = tokio::spawn(serve_until_shutdown(
            listener,
            app,
            state.clone(),
            Duration::from_secs(5),
        ));
        state.shutdown();
        let done = tokio::time::timeout(Duration::from_secs(4), server)
            .await
            .expect("the server did not stop")
            .unwrap();
        assert_eq!(done.unwrap(), Drain::Finished);
    }

    #[tokio::test]
    async fn a_connection_that_never_finishes_cannot_hold_the_shutdown() {
        use std::io::Write;

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let state = AppState::new(Store::open_in_memory().unwrap(), None);
        let app = router(state.clone()).into_make_service_with_connect_info::<SocketAddr>();
        let server = tokio::spawn(serve_until_shutdown(
            listener,
            app,
            state.clone(),
            Duration::from_millis(300),
        ));

        // Headers that never end keep the connection open.
        let mut slow = std::net::TcpStream::connect(addr).unwrap();
        slow.write_all(b"GET /health HTTP/1.1\r\nHost: localhost\r\n")
            .unwrap();
        tokio::time::sleep(Duration::from_millis(100)).await;

        let started = std::time::Instant::now();
        state.shutdown();
        let done = tokio::time::timeout(Duration::from_secs(5), server)
            .await
            .expect("the server did not stop")
            .unwrap();
        assert_eq!(done.unwrap(), Drain::TimedOut);
        assert!(started.elapsed() >= Duration::from_millis(250));
    }
}
