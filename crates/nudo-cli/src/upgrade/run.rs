//! Runs what [`plan`](super::plan) decided (ADR 0167): the child processes with the
//! terminal's own handles, the downloads of the installers, and the restart of the server
//! with the check that the new one answers.

use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

use nudo_core::api::Health;
use ureq::Agent;

use super::plan::{Shell, Step};
use crate::autostart::Applied;
use crate::error::{Error, Result};

/// How long an installer may take to download, all told.
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(60);

/// Runs `steps` one after the other, and stops at the first that fails, with the exit code
/// of that child. With `to_stderr` the children's standard output goes to the standard
/// error, so that `--json` keeps stdout for its own answer.
pub fn run_steps(steps: &[Step], to_stderr: bool) -> Result<()> {
    steps.iter().try_for_each(|step| run_step(step, to_stderr))
}

fn run_step(step: &Step, to_stderr: bool) -> Result<()> {
    match step {
        Step::Run { program, args } => {
            let mut command = Command::new(program);
            command.args(args);
            wait(command, &step.describe(), to_stderr)
        }
        Step::Installer {
            url, shell, env, ..
        } => {
            // Kept until the installer has finished: it is the script's folder.
            let dir = tempfile::tempdir().map_err(|e| Error::Io(e.to_string()))?;
            let (program, extension, args): (&str, &str, &[&str]) = match shell {
                Shell::Sh => ("sh", "sh", &[]),
                Shell::PowerShell => (
                    "powershell",
                    "ps1",
                    &["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"],
                ),
            };
            let script = dir.path().join(format!("installer.{extension}"));
            download(url, &script)?;
            let mut command = Command::new(program);
            command.args(args).arg(&script).envs(env.iter().cloned());
            wait(command, &step.describe(), to_stderr)
        }
    }
}

/// Runs `command` to the end, with the terminal's input and error and, unless `to_stderr`,
/// its output. A failure carries the exit code of the child.
fn wait(mut command: Command, described: &str, to_stderr: bool) -> Result<()> {
    command.stdin(Stdio::inherit()).stderr(Stdio::inherit());
    command.stdout(if to_stderr {
        Stdio::from(std::io::stderr())
    } else {
        Stdio::inherit()
    });
    let status = command.status().map_err(|e| {
        Error::Io(fl!(
            "cli-err-upgrade-spawn",
            command = described,
            reason = e.to_string()
        ))
    })?;
    if status.success() {
        return Ok(());
    }
    // A child killed by a signal has no code; zero would read as success.
    let exit = status
        .code()
        .and_then(|code| u8::try_from(code).ok())
        .filter(|code| *code != 0)
        .unwrap_or(1);
    Err(Error::Child {
        exit,
        message: fl!(
            "cli-err-upgrade-step-failed",
            command = described,
            code = i32::from(exit)
        ),
    })
}

/// Downloads the script at `url` into the file `dest`.
fn download(url: &str, dest: &Path) -> Result<()> {
    let failed = |reason: String| {
        Error::Transport(fl!("cli-err-upgrade-download", url = url, reason = reason))
    };
    let agent: Agent = Agent::config_builder()
        .timeout_global(Some(DOWNLOAD_TIMEOUT))
        .build()
        .into();
    let mut response = agent
        .get(url)
        .header("User-Agent", format!("nudo/{}", nudo_core::VERSION))
        .call()
        .map_err(|e| failed(e.to_string()))?;
    let script = response
        .body_mut()
        .read_to_string()
        .map_err(|e| failed(e.to_string()))?;
    std::fs::write(dest, script).map_err(|e| failed(e.to_string()))
}

/// What happened to the server at the end of an upgrade.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Restart {
    /// The server is not on this machine: it is updated where it runs.
    Remote,
    /// It was not running, so the next command starts the new one.
    NotRunning,
    /// It runs the old version, and autostart is off, so only the user can start the new.
    Manual,
    /// The new server answers `/health` with this version.
    Restarted { version: String },
}

/// What [`restart_local`](crate::autostart::restart_local) did, as the summary says it;
/// `health` asks the server that was started for its version.
pub fn restarted(applied: Applied, health: impl FnOnce() -> Result<Health>) -> Result<Restart> {
    Ok(match applied {
        Applied::Restarted => Restart::Restarted {
            version: health()?.version,
        },
        Applied::RestartYourself => Restart::Manual,
        Applied::NotRunning => Restart::NotRunning,
    })
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};
    use std::net::TcpListener;

    use super::*;

    /// Serves `body` for one request on a local port, and returns the URL.
    fn serve(body: &'static str) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!(
            "http://{}/nudo-installer.sh",
            listener.local_addr().unwrap()
        );
        std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buffer = [0; 2048];
            let _ = stream.read(&mut buffer).unwrap();
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            stream.write_all(response.as_bytes()).unwrap();
        });
        url
    }

    #[test]
    fn a_script_is_downloaded_whole() {
        let url = serve("echo hi\n");
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("x.sh");
        download(&url, &file).unwrap();
        assert_eq!(std::fs::read_to_string(file).unwrap(), "echo hi\n");
    }

    #[test]
    fn a_download_that_fails_says_where_from() {
        let url = {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            format!("http://{}/gone.sh", listener.local_addr().unwrap())
        };
        let dir = tempfile::tempdir().unwrap();
        let err = download(&url, &dir.path().join("x.sh")).unwrap_err();
        assert_eq!(err.code(), "transport");
        assert!(err.to_string().contains(&url), "{err}");
    }

    #[cfg(unix)]
    fn installer(url: String, out: &Path) -> Step {
        use crate::upgrade::plan::App;
        Step::Installer {
            app: App::Nudo,
            url,
            shell: Shell::Sh,
            env: vec![
                ("NUDO_INSTALL_DIR".to_string(), "/some/prefix".to_string()),
                ("OUT".to_string(), out.display().to_string()),
            ],
        }
    }

    #[cfg(unix)]
    #[test]
    fn an_installer_is_downloaded_and_run_with_its_environment() {
        let dir = tempfile::tempdir().unwrap();
        let out = dir.path().join("out");
        let url = serve("printf '%s' \"$NUDO_INSTALL_DIR\" > \"$OUT\"\n");
        run_steps(&[installer(url, &out)], false).unwrap();
        assert_eq!(std::fs::read_to_string(out).unwrap(), "/some/prefix");
    }

    #[cfg(unix)]
    #[test]
    fn a_failing_child_stops_the_steps_with_its_exit_code() {
        let dir = tempfile::tempdir().unwrap();
        let (failing, after) = (dir.path().join("failing"), dir.path().join("after"));
        let url = serve("exit 7\n");
        let second = Step::Run {
            program: "touch".into(),
            args: vec![after.display().to_string()],
        };
        let err = run_steps(&[installer(url, &failing), second], false).unwrap_err();
        assert_eq!(err.exit_code(), 7);
        assert_eq!(err.code(), "upgrade_failed");
        assert!(err.to_string().contains("exit code 7"), "{err}");
        assert!(!after.exists(), "the step after the failure must not run");
    }

    #[cfg(unix)]
    #[test]
    fn a_child_that_was_killed_is_a_failure_too() {
        let step = Step::Run {
            program: "sh".into(),
            args: vec!["-c".into(), "kill -9 $$".into()],
        };
        let err = run_steps(&[step], true).unwrap_err();
        assert_eq!(err.exit_code(), 1);
    }

    #[test]
    fn a_program_that_does_not_exist_is_an_io_error() {
        let step = Step::Run {
            program: "/no/such/nudo-program".into(),
            args: Vec::new(),
        };
        let err = run_steps(&[step], false).unwrap_err();
        assert_eq!(err.code(), "io");
        assert!(err.to_string().contains("nudo-program"), "{err}");
    }

    #[test]
    fn the_summary_reads_the_version_only_of_a_server_that_was_started() {
        let health = || {
            Ok(Health {
                status: "ok".into(),
                version: "0.3.0".into(),
                api_version: 1,
            })
        };
        assert_eq!(
            restarted(Applied::Restarted, health).unwrap(),
            Restart::Restarted {
                version: "0.3.0".into()
            }
        );
        let never = || -> Result<Health> { panic!("not asked") };
        assert_eq!(
            restarted(Applied::RestartYourself, never).unwrap(),
            Restart::Manual
        );
        assert_eq!(
            restarted(Applied::NotRunning, never).unwrap(),
            Restart::NotRunning
        );
        let down = || -> Result<Health> { Err(Error::Unreachable("down".into())) };
        assert!(restarted(Applied::Restarted, down).is_err());
    }
}
