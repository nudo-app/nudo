//! Local mode: when the configured server is on this machine and not running,
//! start `nudod` in the background and wait until it answers.
//!
//! Commands do not probe first: [`Client`] starts the server when a request finds
//! nobody listening (see [`Client::with_autostart`]).

use std::fs::OpenOptions;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::client::Client;
use crate::client_settings::Config;
use crate::error::{Error, Result};

const STARTUP_TIMEOUT: Duration = Duration::from_secs(5);
const POLL_INTERVAL: Duration = Duration::from_millis(50);

/// Makes sure a server is reachable, starting a local one if needed.
/// Does nothing for remote servers or when autostart is disabled.
pub fn ensure_server(config: &Config, client: &Client) -> Result<()> {
    let Some(starter) = Starter::new(config) else {
        return Ok(());
    };
    match client.health() {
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
        let log_path = log_path().ok_or_else(|| Error::Transport(fl!("cli-err-no-log-dir")))?;
        if let Some(dir) = log_path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| {
                Error::Transport(fl!(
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
                Error::Transport(fl!(
                    "cli-err-open",
                    path = log_path.display().to_string(),
                    reason = e.to_string()
                ))
            })?;
        let log_err = log
            .try_clone()
            .map_err(|e| Error::Transport(e.to_string()))?;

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

        let mut child = command.spawn().map_err(|e| {
            Error::Transport(if e.kind() == std::io::ErrorKind::NotFound {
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

        let deadline = Instant::now() + STARTUP_TIMEOUT;
        loop {
            if client.health().is_ok() {
                return Ok(());
            }
            // Exiting early is fine if another nudo started a server at the same time.
            let exited = matches!(child.try_wait(), Ok(Some(_)));
            if exited || Instant::now() >= deadline {
                if client.health().is_ok() {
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

/// Stops the local server. Returns `false` if it was not running.
pub fn stop_server(config: &Config, client: &Client) -> Result<bool> {
    if local_listen_addr(config.server()).is_none() {
        return Err(Error::Stop(fl!(
            "cli-err-stop-remote",
            server = config.server()
        )));
    }
    match client.shutdown() {
        Ok(()) => {}
        Err(Error::Unreachable(_)) => return Ok(false),
        Err(Error::Api { code, message, .. }) if code == "forbidden" => {
            return Err(Error::Stop(fl!(
                "cli-err-stop-container",
                message = message
            )));
        }
        Err(err) => return Err(err),
    }
    let deadline = Instant::now() + STARTUP_TIMEOUT;
    while client.health().is_ok() {
        if Instant::now() >= deadline {
            return Err(Error::Stop(fl!(
                "cli-err-stop-timeout",
                server = config.server()
            )));
        }
        std::thread::sleep(POLL_INTERVAL);
    }
    Ok(true)
}

/// Whether `server` points at this machine (so nudo may start and stop it).
pub fn is_local(server: &str) -> bool {
    local_listen_addr(server).is_some()
}

/// `host:port` to bind if `server` is a plain-HTTP URL on this machine. A URL with a path
/// is a server behind a proxy that strips it, which is not one nudo may start or stop.
fn local_listen_addr(server: &str) -> Option<String> {
    let rest = server.strip_prefix("http://")?;
    let (authority, path) = rest.split_once('/').unwrap_or((rest, ""));
    if !path.is_empty() {
        return None;
    }
    let (host, port) = match authority.rsplit_once(':') {
        Some((host, port)) if !host.ends_with(':') => (host, port.parse::<u16>().ok()?),
        _ => (authority, 80),
    };
    match host {
        "127.0.0.1" | "localhost" => Some(format!("127.0.0.1:{port}")),
        "[::1]" => Some(format!("[::1]:{port}")),
        _ => None,
    }
}

/// `$NUDO_NUDOD`, else `nudod` next to this executable, else `nudod` from PATH.
fn nudod_path() -> PathBuf {
    if let Some(path) = std::env::var_os("NUDO_NUDOD") {
        return path.into();
    }
    let name = format!("nudod{}", std::env::consts::EXE_SUFFIX);
    std::env::current_exe()
        .ok()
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
    use super::local_listen_addr;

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
        assert_eq!(local_listen_addr("http://host.example.ts.net:7878"), None);
        assert_eq!(local_listen_addr("https://127.0.0.1:7878"), None);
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
