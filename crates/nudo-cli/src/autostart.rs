//! Local mode: when the configured server is on this machine and not running,
//! start `nudod` in the background and wait until it answers.

use std::fs::OpenOptions;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::client::{Client, ClientError};
use crate::config::Config;

const STARTUP_TIMEOUT: Duration = Duration::from_secs(5);
const POLL_INTERVAL: Duration = Duration::from_millis(50);

/// Makes sure a server is reachable, starting a local one if needed.
/// Does nothing for remote servers or when autostart is disabled.
pub fn ensure_server(config: &Config, client: &Client) -> Result<(), String> {
    if !config.autostart() {
        return Ok(());
    }
    let Some(listen) = local_listen_addr(config.server()) else {
        return Ok(());
    };
    match client.health() {
        // Anything that answers HTTP is a server; let the real request report problems.
        Ok(()) | Err(ClientError::Api { .. }) => return Ok(()),
        Err(ClientError::Transport(_)) => {}
    }

    let log_path = log_path().ok_or("cannot find a directory for the nudod log; set HOME")?;
    if let Some(dir) = log_path.parent() {
        std::fs::create_dir_all(dir)
            .map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    }
    let log = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_path)
        .map_err(|e| format!("cannot open {}: {e}", log_path.display()))?;
    let log_err = log.try_clone().map_err(|e| e.to_string())?;

    let nudod = nudod_path();
    let mut command = Command::new(&nudod);
    command
        .args(["--listen", &listen])
        .stdin(Stdio::null())
        .stdout(log)
        .stderr(log_err);
    if let Some(token) = config.token() {
        command.env("NUDO_TOKEN", token);
    }
    // Own process group, so Ctrl-C in this terminal does not stop the server.
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);

    let mut child = command.spawn().map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            format!(
                "nudod is not running at {} and could not be started: `{}` not found next to nudo or on PATH",
                config.server(),
                nudod.display()
            )
        } else {
            format!("cannot start {}: {e}", nudod.display())
        }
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
            return Err(format!(
                "started nudod but it is not answering at {}; see {}",
                config.server(),
                log_path.display()
            ));
        }
        std::thread::sleep(POLL_INTERVAL);
    }
}

/// Stops the local server. Returns `false` if it was not running.
pub fn stop_server(config: &Config, client: &Client) -> Result<bool, String> {
    if local_listen_addr(config.server()).is_none() {
        return Err(format!(
            "nudod at {} is not on this machine; stop it where it runs",
            config.server()
        ));
    }
    match client.post_empty::<()>("/shutdown") {
        Ok(()) => {}
        Err(ClientError::Transport(_)) => return Ok(false),
        Err(ClientError::Api { code, message }) if code == "forbidden" => {
            return Err(format!(
                "{message}; if it runs in a container, stop it with `docker compose stop`"
            ));
        }
        Err(err) => return Err(err.to_string()),
    }
    let deadline = Instant::now() + STARTUP_TIMEOUT;
    while client.health().is_ok() {
        if Instant::now() >= deadline {
            return Err(format!("nudod at {} did not stop in time", config.server()));
        }
        std::thread::sleep(POLL_INTERVAL);
    }
    Ok(true)
}

/// Whether `server` points at this machine (so nudo may start and stop it).
pub fn is_local(server: &str) -> bool {
    local_listen_addr(server).is_some()
}

/// `host:port` to bind if `server` is a plain-HTTP URL on this machine.
fn local_listen_addr(server: &str) -> Option<String> {
    let rest = server.strip_prefix("http://")?;
    let authority = rest.split('/').next()?;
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
}
