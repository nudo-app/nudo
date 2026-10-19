use std::io::IsTerminal;
use std::net::{IpAddr, SocketAddr};
use std::path::PathBuf;
use std::process::Command;

use clap::Parser;
use nudo_core::Store;
use nudod::{AppState, router};

/// nudo server: owns the task database and serves the HTTP API.
#[derive(Parser)]
#[command(version)]
struct Args {
    /// SQLite database file, created if missing.
    /// Default: `$XDG_DATA_HOME/nudo/nudo.db` (usually `~/.local/share/nudo/nudo.db`).
    #[arg(long, env = "NUDO_DB")]
    db: Option<PathBuf>,

    /// Address to listen on. Use `tailscale:<port>` to bind only to this machine's
    /// Tailscale IPv4 address.
    #[arg(long, env = "NUDO_LISTEN", default_value = "127.0.0.1:7878")]
    listen: String,

    /// Optional bearer token required by every route except `/health`.
    #[arg(long, env = "NUDO_TOKEN", hide_env_values = true)]
    token: Option<String>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // No color codes when logging to a file (e.g. when auto-started by `nudo`).
    tracing_subscriber::fmt()
        .with_ansi(std::io::stdout().is_terminal())
        .init();
    let args = Args::parse();

    let addr = listen_addr(&args.listen)?;
    // Bind before touching the database: if two servers start at once (e.g. two `nudo`
    // commands auto-starting one), the loser fails here and never opens the file.
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .map_err(|e| format!("cannot listen on {addr}: {e}"))?;

    let db = match args.db {
        Some(db) => db,
        None => default_db_path()?,
    };
    if let Some(dir) = db.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir)?;
    }
    let store = Store::open(&db)?;
    // Log the absolute path so it is always clear which database is in use.
    let db = db.canonicalize()?;
    let state = AppState::new(store, args.token.clone());

    if args.token.is_none() && !addr.ip().is_loopback() {
        tracing::warn!(
            "listening on {addr} without a token: anyone who can reach it has full access"
        );
    }

    tracing::info!("nudod listening on {addr}, database {}", db.display());
    let app = router(state.clone()).into_make_service_with_connect_info::<SocketAddr>();
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal(state))
        .await?;
    Ok(())
}

fn default_db_path() -> Result<PathBuf, Box<dyn std::error::Error>> {
    let data = match std::env::var_os("XDG_DATA_HOME").filter(|v| !v.is_empty()) {
        Some(dir) => PathBuf::from(dir),
        None => {
            let home = std::env::var_os("HOME").ok_or("HOME is not set; pass --db")?;
            PathBuf::from(home).join(".local/share")
        }
    };
    Ok(data.join("nudo/nudo.db"))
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

/// Waits for Ctrl-C, SIGTERM or `POST /shutdown`, then tells open streams to end.
async fn shutdown_signal(state: AppState) {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut sig) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            sig.recv().await;
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
        _ = state.shutdown_requested() => {},
    }
    tracing::info!("shutting down");
    state.shutdown();
}
