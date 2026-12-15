//! Starting nudo again in the terminal it is in, after an update (ADR 0167). On unix the
//! process is replaced, so the shell sees one command from start to end; on Windows it has
//! no `exec`, so the parent waits for the child and leaves with its code, or the shell would
//! compete with the child for the console.

use std::ffi::OsString;
use std::path::Path;
use std::process::Command;

use super::resume::ENV;
use crate::error::{Error, Result};

/// The command that starts `exe` with `args` (the arguments this one was started with), told
/// where to find what to resume.
fn command(exe: &Path, args: impl IntoIterator<Item = OsString>, resume: &Path) -> Command {
    let mut command = Command::new(exe);
    command.args(args).env(ENV, resume);
    command
}

/// Starts the new nudo in place of this one. Returns only when it could not, with why.
pub fn relaunch(exe: &Path, resume: &Path) -> Result<()> {
    let command = command(exe, std::env::args_os().skip(1), resume);
    run(command, exe)
}

#[cfg(unix)]
fn run(mut command: Command, exe: &Path) -> Result<()> {
    use std::os::unix::process::CommandExt;
    let e = command.exec();
    Err(failed(exe, &e))
}

#[cfg(not(unix))]
fn run(mut command: Command, exe: &Path) -> Result<()> {
    match command.status() {
        Ok(status) => std::process::exit(status.code().unwrap_or(1)),
        Err(e) => Err(failed(exe, &e)),
    }
}

fn failed(exe: &Path, e: &std::io::Error) -> Error {
    Error::Io(fl!(
        "tui-error-relaunch",
        program = exe.display().to_string(),
        error = e.to_string()
    ))
}

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;

    use super::*;

    #[test]
    fn the_new_process_gets_the_same_arguments_and_the_resume_file() {
        let command = command(
            Path::new("/bin/nudo"),
            ["--all".into(), "list".into()],
            Path::new("/tmp/nudo-resume-1.json"),
        );
        assert_eq!(command.get_program(), "/bin/nudo");
        let args: Vec<_> = command.get_args().collect();
        assert_eq!(args, ["--all", "list"]);
        let env: Vec<_> = command.get_envs().collect();
        assert_eq!(
            env,
            [(OsStr::new(ENV), Some(OsStr::new("/tmp/nudo-resume-1.json")))]
        );
    }

    #[test]
    fn a_program_that_cannot_start_is_reported() {
        let e = failed(Path::new("/nope/nudo"), &std::io::Error::other("gone"));
        let text = e.to_string();
        assert!(
            text.contains("/nope/nudo") && text.contains("gone"),
            "{text}"
        );
    }
}
