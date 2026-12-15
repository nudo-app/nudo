//! Updating from the TUI (ADR 0167): gives the terminal to `nudo upgrade -y`, so its output
//! is seen as it would be typed, and, if that worked, starts nudo again in the same place.
//! The new process is the stable path of the binary, not the one running, which the update
//! may have replaced.

use std::io::Write;
use std::path::Path;
use std::process::Command;

use ratatui::DefaultTerminal;
use ratatui::crossterm::event::{self, Event, KeyEventKind};
use ratatui::crossterm::terminal::{disable_raw_mode, enable_raw_mode};

use super::editor::with_terminal_released;
use super::{relaunch, resume};
use crate::error::{Error, Result};
use crate::tui::shared::resume::Resume;

/// The command that updates, answering its question: the user said yes in the TUI.
fn command(exe: &Path) -> Command {
    let mut command = Command::new(exe);
    command.args(["upgrade", "-y"]);
    command
}

/// Updates nudo and nudod with the terminal released and, once that worked, replaces this
/// process with the new nudo, which opens at `resume`. Returns only when it did not get that
/// far, with the TUI back on screen as it was; if the update failed, after a key.
pub(in crate::tui) fn upgrade_and_relaunch(
    terminal: &mut DefaultTerminal,
    at: &Resume,
) -> Result<()> {
    let exe = crate::install_channel::stable_exe()
        .ok_or_else(|| Error::Invalid(fl!("tui-error-upgrade-exe")))?;
    with_terminal_released(terminal, || {
        updated(&exe)?;
        start_again(&exe, at)
    })
}

/// Writes where to resume and replaces this process with the nudo at `exe`.
fn start_again(exe: &Path, at: &Resume) -> Result<()> {
    let file = resume::write(at)?;
    relaunch::relaunch(exe, &file).inspect_err(|_| {
        let _ = std::fs::remove_file(&file);
    })
}

/// Replaces this process with the nudo on disk, which something else already updated, opening
/// at `at`. Returns only when that did not start, with the TUI back on screen as it was.
pub(in crate::tui) fn relaunch_only(terminal: &mut DefaultTerminal, at: &Resume) -> Result<()> {
    let exe = crate::install_channel::stable_exe()
        .ok_or_else(|| Error::Invalid(fl!("tui-error-upgrade-exe")))?;
    with_terminal_released(terminal, || start_again(&exe, at))
}

/// Runs the update, and when it fails says so and waits for a key, so that what it printed
/// can be read before the TUI covers it.
fn updated(exe: &Path) -> Result<()> {
    let failure = match command(exe).status() {
        Ok(status) if status.success() => return Ok(()),
        Ok(status) => fl!("tui-error-upgrade-exited", status = status.to_string()),
        Err(e) => fl!(
            "tui-error-upgrade-run",
            program = exe.display().to_string(),
            error = e.to_string()
        ),
    };
    let _ = writeln!(
        std::io::stdout().lock(),
        "\n{}",
        fl!("tui-upgrade-press-key")
    );
    wait_for_key();
    Err(Error::Io(failure))
}

/// Blocks until a key is pressed. Raw mode is on only for this, so a key needs no Enter.
fn wait_for_key() {
    if enable_raw_mode().is_err() {
        return;
    }
    while let Ok(event) = event::read() {
        if matches!(event, Event::Key(key) if key.kind == KeyEventKind::Press) {
            break;
        }
    }
    let _ = disable_raw_mode();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_runs_the_upgrade_without_asking() {
        let command = command(Path::new("/bin/nudo"));
        assert_eq!(command.get_program(), "/bin/nudo");
        let args: Vec<_> = command.get_args().collect();
        assert_eq!(args, ["upgrade", "-y"]);
    }
}
