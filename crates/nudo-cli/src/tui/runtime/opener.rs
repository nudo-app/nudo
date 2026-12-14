//! The system's opener, for the web, mail and file links the TUI opens on a plain click
//! (ADR 0033): `open` on macOS, `explorer.exe` on Windows, `xdg-open` elsewhere. The address goes to it as an
//! argument, never through a shell, and only as an [`OpenUrl`], which always starts with
//! its scheme and so can never be read as an option.

use std::ffi::OsString;
use std::process::{Command, Stdio};

use crate::error::{Error, Result};
use crate::tui::shared::links::OpenUrl;

/// The program that opens an address with the application the user chose for it.
pub(in crate::tui) const PROGRAM: &str = program_for(std::env::consts::OS);

/// The opener of an operating system, by its `std::env::consts::OS` name.
const fn program_for(os: &str) -> &'static str {
    match os.as_bytes() {
        b"macos" => "open",
        b"windows" => "explorer.exe",
        _ => "xdg-open",
    }
}

/// The variables SSH sets in the sessions it opens.
const SSH_VARS: [&str; 3] = ["SSH_CONNECTION", "SSH_CLIENT", "SSH_TTY"];

/// Whether the TUI runs over SSH, by the variables `env` gives: then the opener is on the
/// server, not on the machine the user sits at.
pub(in crate::tui) fn over_ssh(env: impl Fn(&str) -> Option<OsString>) -> bool {
    SSH_VARS
        .iter()
        .any(|var| env(var).is_some_and(|value| !value.is_empty()))
}

/// Starts `program` on `url`, without waiting for it: a thread of its own waits for it to
/// end, so that it leaves no zombie behind. Only a failure to start it is an error; how it
/// ends is not watched.
pub(in crate::tui) fn spawn(program: &str, url: &OpenUrl) -> Result<()> {
    let mut child = Command::new(program)
        .arg(url.as_str())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| Error::Io(fl!("cli-err-start", path = program, reason = e.to_string())))?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env_with(vars: &[(&str, &str)]) -> impl Fn(&str) -> Option<OsString> {
        let vars: Vec<(String, OsString)> = vars
            .iter()
            .map(|(k, v)| ((*k).to_owned(), OsString::from(v)))
            .collect();
        move |key| vars.iter().find(|(k, _)| k == key).map(|(_, v)| v.clone())
    }

    #[test]
    fn the_opener_depends_on_the_os_family() {
        assert_eq!(program_for("macos"), "open");
        assert_eq!(program_for("windows"), "explorer.exe");
        assert_eq!(program_for("linux"), "xdg-open");
        assert_eq!(program_for("freebsd"), "xdg-open");
    }

    #[test]
    fn any_ssh_variable_set_means_over_ssh() {
        for var in SSH_VARS {
            assert!(over_ssh(env_with(&[(var, "x")])), "{var}");
        }
        assert!(!over_ssh(env_with(&[])));
        assert!(!over_ssh(env_with(&[("HOME", "/home/x")])));
        let empty: Vec<(&str, &str)> = SSH_VARS.iter().map(|v| (*v, "")).collect();
        assert!(!over_ssh(env_with(&empty)), "set but empty");
    }

    fn example() -> OpenUrl {
        OpenUrl::parse("https://example.com").unwrap()
    }

    #[test]
    fn a_program_that_starts_is_ok() {
        assert!(spawn("true", &example()).is_ok());
    }

    #[test]
    fn a_missing_program_is_an_error_that_names_it() {
        let err = spawn("nudo-no-such-opener", &example()).unwrap_err();
        assert!(err.to_string().contains("nudo-no-such-opener"), "{err}");
    }
}
