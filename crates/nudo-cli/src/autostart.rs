//! Local mode: when the configured server is on this machine and not running,
//! start `nudod` in the background and wait until it answers.
//!
//! Commands do not probe first: [`Client`] starts the server when a request finds
//! nobody listening (see [`Client::with_autostart`]).

use std::fs::OpenOptions;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

use crate::client::Client;
use crate::client_settings::{Config, LoopbackHost, loopback_host};
use crate::error::{Error, Result};

/// How long a started nudod may take to answer; a long migration runs before it does.
const START_TIMEOUT: Duration = Duration::from_secs(30);
/// How long a stopping nudod may take to stop answering.
const STOP_TIMEOUT: Duration = Duration::from_secs(5);
const POLL_INTERVAL: Duration = Duration::from_millis(50);

/// Windows process creation flags (`CREATE_NEW_PROCESS_GROUP`, `CREATE_NO_WINDOW`).
#[cfg(windows)]
const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Makes sure a server is reachable, starting a local one if needed.
/// Does nothing for remote servers or when autostart is disabled.
pub fn ensure_server(config: &Config, client: &Client) -> Result<()> {
    let Some(starter) = Starter::new(config) else {
        return Ok(());
    };
    match client.probe_health() {
        // Nothing is listening: start a server.
        Err(Error::Unreachable(_)) => starter.start(client),
        // Something listens but does not answer like nudod; starting one could not bind.
        Err(err @ Error::Transport(_)) => Err(Error::Transport(fl!(
            "cli-err-foreign-server",
            error = err.to_string(),
            server = config.server()
        ))),
        // Anything that answers HTTP is a server; let the real request report problems.
        _ => Ok(()),
    }
}

/// What starting the local server needs: where it listens and the token it accepts.
#[derive(Clone)]
pub struct Starter {
    listen: String,
    server: String,
    token: Option<String>,
}

impl Starter {
    /// `None` for remote servers or when autostart is disabled.
    pub fn new(config: &Config) -> Option<Self> {
        if !config.autostart() {
            return None;
        }
        Some(Self {
            listen: local_listen_addr(config.server())?,
            server: config.server().to_string(),
            token: config.token().map(str::to_string),
        })
    }

    /// A starter for a server that is listening, for tests.
    #[cfg(test)]
    pub(crate) fn for_server(server: &str) -> Option<Self> {
        Some(Self {
            listen: local_listen_addr(server)?,
            server: server.to_string(),
            token: None,
        })
    }

    /// Starts nudod and waits until `client` gets an answer, possibly from a server
    /// another nudo started at the same time.
    pub fn start(&self, client: &Client) -> Result<()> {
        let log_path = log_path().ok_or_else(|| Error::Io(fl!("cli-err-no-log-dir")))?;
        if let Some(dir) = log_path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| {
                Error::Io(fl!(
                    "cli-err-create",
                    path = dir.display().to_string(),
                    reason = e.to_string()
                ))
            })?;
        }
        let log = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&log_path)
            .map_err(|e| {
                Error::Io(fl!(
                    "cli-err-open",
                    path = log_path.display().to_string(),
                    reason = e.to_string()
                ))
            })?;
        let log_err = log.try_clone().map_err(|e| {
            Error::Io(fl!(
                "cli-err-open",
                path = log_path.display().to_string(),
                reason = e.to_string()
            ))
        })?;

        let nudod = nudod_path();
        let mut command = Command::new(&nudod);
        command
            .args(["--listen", &self.listen])
            .stdin(Stdio::null())
            .stdout(log)
            .stderr(log_err);
        if let Some(token) = &self.token {
            command.env("NUDO_TOKEN", token);
        }
        // Own process group, so Ctrl-C in this terminal does not stop the server.
        #[cfg(unix)]
        std::os::unix::process::CommandExt::process_group(&mut command, 0);
        // On Windows, a group of its own and no console window, for the same reason.
        #[cfg(windows)]
        std::os::windows::process::CommandExt::creation_flags(
            &mut command,
            CREATE_NEW_PROCESS_GROUP | CREATE_NO_WINDOW,
        );

        let mut child = without_inherited_stdio(|| command.spawn()).map_err(|e| {
            Error::Io(if e.kind() == std::io::ErrorKind::NotFound {
                fl!(
                    "cli-err-start-not-found",
                    server = self.server.as_str(),
                    path = nudod.display().to_string()
                )
            } else {
                fl!(
                    "cli-err-start",
                    path = nudod.display().to_string(),
                    reason = e.to_string()
                )
            })
        })?;

        let deadline = Instant::now() + START_TIMEOUT;
        loop {
            if client.probe_health().is_ok() {
                reap_in_background(child);
                return Ok(());
            }
            // Exiting early is fine if another nudo started a server at the same time.
            let exited = matches!(child.try_wait(), Ok(Some(_)));
            if exited || Instant::now() >= deadline {
                // Whatever happens next, the child is reaped when it exits, so a
                // long-lived process (the TUI) leaves no zombie per restart.
                reap_in_background(child);
                if client.probe_health().is_ok() {
                    return Ok(());
                }
                return Err(Error::Transport(fl!(
                    "cli-err-not-answering",
                    server = self.server.as_str(),
                    log = log_path.display().to_string()
                )));
            }
            std::thread::sleep(POLL_INTERVAL);
        }
    }
}

/// Runs `spawn` with this process's standard handles not inheritable.
///
/// A Windows child inherits every inheritable handle of its parent, not only the ones
/// given to it as stdio. The server would then keep the pipe `nudo` writes its output to
/// open for as long as it runs, and whoever reads that pipe (a script, `nudo ls | more`, a
/// test) would wait for the server to exit before it saw the end of the output. Best
/// effort: a handle that cannot be changed is left as it is.
#[cfg(windows)]
fn without_inherited_stdio<T>(spawn: impl FnOnce() -> T) -> T {
    use windows_sys::Win32::Foundation::{
        GetHandleInformation, HANDLE_FLAG_INHERIT, INVALID_HANDLE_VALUE, SetHandleInformation,
    };
    use windows_sys::Win32::System::Console::{
        GetStdHandle, STD_ERROR_HANDLE, STD_INPUT_HANDLE, STD_OUTPUT_HANDLE,
    };

    let mut changed = Vec::new();
    for id in [STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, STD_ERROR_HANDLE] {
        // SAFETY: `GetStdHandle`, `GetHandleInformation` and `SetHandleInformation` only
        // read or flip a flag of a handle this process owns; an invalid one makes them
        // fail, which is checked.
        unsafe {
            let handle = GetStdHandle(id);
            let mut flags = 0;
            if handle.is_null()
                || handle == INVALID_HANDLE_VALUE
                || GetHandleInformation(handle, &raw mut flags) == 0
                || flags & HANDLE_FLAG_INHERIT == 0
            {
                continue;
            }
            if SetHandleInformation(handle, HANDLE_FLAG_INHERIT, 0) != 0 {
                changed.push(handle);
            }
        }
    }
    let spawned = spawn();
    for handle in changed {
        // SAFETY: as above; the handle was valid a moment ago.
        unsafe {
            SetHandleInformation(handle, HANDLE_FLAG_INHERIT, HANDLE_FLAG_INHERIT);
        }
    }
    spawned
}

#[cfg(not(windows))]
fn without_inherited_stdio<T>(spawn: impl FnOnce() -> T) -> T {
    spawn()
}

/// What [`restart_local`] did to make the local nudod read the config again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Applied {
    /// It was running and has been stopped and started again.
    Restarted,
    /// It is running but autostart is off, so nothing would start it again: the user has to.
    RestartYourself,
    /// It was not running, so the next start reads the new value.
    NotRunning,
}

/// Makes a running local nudod read the config file again, by restarting it, unless
/// autostart is off: then it is left running, since stopping it would leave the server down.
/// The caller has checked that the server is local.
pub fn restart_local(config: &Config, client: &Client) -> Result<Applied> {
    if !config.autostart() {
        return Ok(if client.probe_health().is_ok() {
            Applied::RestartYourself
        } else {
            Applied::NotRunning
        });
    }
    if !stop_server(config, client)? {
        return Ok(Applied::NotRunning);
    }
    ensure_server(config, client)?;
    Ok(Applied::Restarted)
}

/// Starts the local server again after the caller stopped it (`nudo upgrade` does on
/// Windows, to replace the executable the server has open). With autostart off nothing
/// would start it, so that is left to the user. The caller has checked that the server is
/// local.
pub fn start_stopped(config: &Config, client: &Client) -> Result<Applied> {
    if !config.autostart() {
        return Ok(Applied::RestartYourself);
    }
    ensure_server(config, client)?;
    Ok(Applied::Restarted)
}

/// Waits for `child` on a thread, so it does not stay a zombie once it exits. In a short
/// command the thread dies with the process and init adopts nudod.
fn reap_in_background(mut child: Child) -> std::thread::JoinHandle<Option<ExitStatus>> {
    std::thread::Builder::new()
        .name("nudod-reaper".into())
        .spawn(move || child.wait().ok())
        .expect("spawn the nudod-reaper thread")
}

/// Stops the local server. Returns `false` if it was not running.
pub fn stop_server(config: &Config, client: &Client) -> Result<bool> {
    match stop_local(config, client)? {
        Shutdown::Stopped => Ok(true),
        Shutdown::NotRunning => Ok(false),
        Shutdown::Refused(message) => Err(Error::Stop(fl!(
            "cli-err-stop-container",
            message = message
        ))),
    }
}

/// How [`stop_local`] ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Shutdown {
    Stopped,
    NotRunning,
    /// The server would not stop: it runs in a container. `.0` is its explanation.
    Refused(String),
}

/// [`stop_server`], with a server that refuses to stop (one in a container) as an answer
/// instead of an error.
pub fn stop_local(config: &Config, client: &Client) -> Result<Shutdown> {
    if local_listen_addr(config.server()).is_none() {
        return Err(Error::Stop(fl!(
            "cli-err-stop-remote",
            server = config.server()
        )));
    }
    match client.shutdown() {
        Ok(()) => {}
        Err(Error::Unreachable(_)) => return Ok(Shutdown::NotRunning),
        Err(Error::Api { code, message, .. }) if code == "forbidden" => {
            return Ok(Shutdown::Refused(message));
        }
        Err(err) => return Err(err),
    }
    let deadline = Instant::now() + STOP_TIMEOUT;
    while client.probe_health().is_ok() {
        if Instant::now() >= deadline {
            return Err(Error::Stop(fl!(
                "cli-err-stop-timeout",
                server = config.server()
            )));
        }
        std::thread::sleep(POLL_INTERVAL);
    }
    Ok(Shutdown::Stopped)
}

/// Whether `server` points at this machine (so nudo may start and stop it).
pub fn is_local(server: &str) -> bool {
    local_listen_addr(server).is_some()
}

/// `host:port` to bind if `server` is a plain-HTTP URL on this machine. A URL with a path
/// is a server behind a proxy that strips it, which is not one nudo may start or stop.
///
/// Local is a subset of loopback: `localhost.` and `*.localhost` are loopback, but nudod
/// rejects them as `Host` without a token (`nudod::cross_site::is_local_host`), so a server
/// started for them would answer 403 to everything.
fn local_listen_addr(server: &str) -> Option<String> {
    let (scheme, rest) = server.split_once("://")?;
    if !scheme.eq_ignore_ascii_case("http") {
        return None;
    }
    let authority = match rest.split_once('/') {
        Some((authority, "")) => authority,
        Some(_) => return None,
        None => rest,
    };
    let (host, port) = loopback_host(authority)?;
    let ip = match host {
        LoopbackHost::Ip(ip) => ip,
        LoopbackHost::Localhost => IpAddr::V4(Ipv4Addr::LOCALHOST),
        LoopbackHost::LocalhostAlias => return None,
    };
    let port = match port {
        Some(port) => port.parse::<u16>().ok()?,
        None => 80,
    };
    Some(SocketAddr::new(ip, port).to_string())
}

/// `$NUDO_NUDOD`, else `nudod` next to this executable (where it will be after an update,
/// see [`crate::install_channel::stable_exe`]), else `nudod` from PATH.
fn nudod_path() -> PathBuf {
    if let Some(path) = std::env::var_os("NUDO_NUDOD") {
        return path.into();
    }
    let name = format!("nudod{}", std::env::consts::EXE_SUFFIX);
    // The stable path: after an update, `current_exe` may be a file that is gone.
    crate::install_channel::stable_exe()
        .and_then(|exe| Some(exe.parent()?.join(&name)))
        .filter(|sibling| sibling.exists())
        .unwrap_or_else(|| PathBuf::from(name))
}

/// `$XDG_STATE_HOME/nudo/nudod.log`, usually `~/.local/state/nudo/nudod.log`.
pub fn log_path() -> Option<PathBuf> {
    Some(nudo_core::config::state_dir()?.join("nudod.log"))
}

#[cfg(test)]
mod tests {
    use super::{local_listen_addr, reap_in_background};
    use crate::client_settings::is_loopback;

    #[test]
    fn a_started_child_is_reaped_when_it_exits() {
        let child = std::process::Command::new(std::env::current_exe().unwrap())
            .arg("--list")
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let status = reap_in_background(child).join().unwrap();
        assert!(status.is_some_and(|s| s.success()));
    }

    #[test]
    fn only_local_http_servers_are_started() {
        assert_eq!(
            local_listen_addr("http://127.0.0.1:7878"),
            Some("127.0.0.1:7878".into())
        );
        assert_eq!(
            local_listen_addr("http://localhost:9000/"),
            Some("127.0.0.1:9000".into())
        );
        assert_eq!(
            local_listen_addr("http://[::1]:7878"),
            Some("[::1]:7878".into())
        );
        assert_eq!(
            local_listen_addr("http://localhost"),
            Some("127.0.0.1:80".into())
        );
        assert_eq!(
            local_listen_addr("http://LOCALHOST:7878"),
            Some("127.0.0.1:7878".into())
        );
        assert_eq!(
            local_listen_addr("http://127.0.0.2:7878"),
            Some("127.0.0.2:7878".into())
        );
        assert_eq!(
            local_listen_addr("HTTP://127.0.0.1:7878"),
            Some("127.0.0.1:7878".into())
        );
        assert_eq!(local_listen_addr("http://host.example.ts.net:7878"), None);
        assert_eq!(local_listen_addr("https://127.0.0.1:7878"), None);
    }

    #[test]
    fn aliases_of_localhost_are_loopback_but_not_local() {
        for url in [
            "http://localhost.:7878",
            "http://nudo.localhost:7878",
            "http://[::ffff:127.0.0.1]:7878",
        ] {
            assert_eq!(local_listen_addr(url), None, "{url}");
        }
    }

    #[test]
    fn every_local_server_is_a_loopback_one() {
        for url in [
            "http://127.0.0.1:7878",
            "http://LOCALHOST:7878",
            "http://127.0.0.2:7878",
            "http://[::1]:7878",
            "http://localhost",
            "http://localhost.:7878",
            "http://nudo.localhost:7878",
            "http://[::ffff:127.0.0.1]:7878",
            "http://host.example.ts.net:7878",
            "https://127.0.0.1:7878",
            "http://127.0.0.1:7878/nudo",
        ] {
            assert!(
                local_listen_addr(url).is_none() || is_loopback(url),
                "{url}"
            );
        }
    }

    #[test]
    fn a_server_under_a_path_is_not_local() {
        assert_eq!(
            local_listen_addr("http://127.0.0.1:7878/"),
            Some("127.0.0.1:7878".into())
        );
        assert_eq!(local_listen_addr("http://127.0.0.1:7878/nudo"), None);
        assert_eq!(local_listen_addr("http://localhost/nudo/"), None);
    }
}
