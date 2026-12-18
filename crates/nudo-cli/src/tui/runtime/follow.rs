//! `--follow FILE`: another program (a terminal multiplexer, say) writes a directory to
//! FILE whenever its user moves to another place, and the TUI opens the project of that
//! directory; a git repo without a project gets one (see
//! [`crate::tui::ResolvePlace`]).
//!
//! The file is read every [`POLL`] on a thread of its own, which also resolves the
//! identity of the directory: that runs `git`, too slow for the thread that draws. It sends
//! the identity through the TUI's one background channel. It never talks to the server: the
//! worker thread does, when the project has to be created. Only changes count: a file that
//! keeps the same directory never takes the user back to it after they moved to another
//! view.

use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::time::Duration;

use nudo_core::project::{self, ProjectIdentity};

const POLL: Duration = Duration::from_millis(250);

/// Starts following `file`, sending the identities through `sender` until nobody listens.
/// Its first directory counts as a change too, so the TUI opens on the place the user is
/// at. A missing or empty file means nowhere; a directory that no longer exists sends
/// nothing.
pub fn spawn<T: From<ProjectIdentity> + Send + 'static>(file: PathBuf, sender: Sender<T>) {
    std::thread::spawn(move || {
        let mut last = None;
        loop {
            let dir = read(&file);
            if dir != last {
                if let Some(identity) = dir.as_deref().and_then(resolve)
                    && sender.send(identity.into()).is_err()
                {
                    return;
                }
                last = dir;
            }
            std::thread::sleep(POLL);
        }
    });
}

/// The directory in the file: its first line, trimmed.
fn read(file: &Path) -> Option<String> {
    let text = std::fs::read_to_string(file).ok()?;
    let line = text.lines().next()?.trim();
    (!line.is_empty()).then(|| line.to_string())
}

fn resolve(dir: &str) -> Option<ProjectIdentity> {
    project::resolve(Path::new(dir)).ok()
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::mpsc;

    use super::{Duration, read, spawn};
    use crate::tui::runtime::msg::BgMsg;

    fn temp_dir() -> PathBuf {
        let dir = std::env::temp_dir().join(format!("nudo-follow-{}", uuid::Uuid::now_v7()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn reads_the_first_line_trimmed_and_nothing_from_an_empty_or_missing_file() {
        let dir = temp_dir();
        let file = dir.join("follow");
        assert_eq!(read(&file), None);
        std::fs::write(&file, "  /Users/me/repo \nignored\n").unwrap();
        assert_eq!(read(&file).as_deref(), Some("/Users/me/repo"));
        std::fs::write(&file, "\n").unwrap();
        assert_eq!(read(&file), None);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_place_in_the_file_goes_through_the_channel_it_is_given() {
        let dir = temp_dir();
        let file = dir.join("follow");
        std::fs::write(&file, format!("{}\n", dir.display())).unwrap();
        let (tx, places) = mpsc::channel();
        spawn(file.clone(), tx);
        let place = places.recv_timeout(Duration::from_secs(5)).unwrap();
        let BgMsg::Follow(identity) = place else {
            panic!("{place:?}");
        };
        // Project identity strips the `\\?\` prefix Windows' `canonicalize` adds.
        let canonical = dir.canonicalize().unwrap();
        let expected = match canonical.to_str().and_then(|p| p.strip_prefix(r"\\?\")) {
            Some(plain) => plain.into(),
            None => canonical,
        };
        assert_eq!(identity.root, expected);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
