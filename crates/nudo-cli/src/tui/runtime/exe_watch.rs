//! Finds out that the binary this TUI runs from was replaced while it was open (ADR 0167):
//! by another TUI that updated, a manual `brew upgrade`, the TUI of the Herdr mod. It
//! remembers what the file looked like at start and compares it on a focus report and every
//! [`EVERY`]; only when it changed does it ask the new binary for its version, once, on a
//! thread of its own. The answer reaches the loop as a [`BgMsg`](super::msg::BgMsg).

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant, SystemTime};

use crate::latest_release::clean;

/// How often the file is looked at while the terminal keeps its focus.
pub const EVERY: Duration = Duration::from_secs(60);

/// What identifies a file: when it was modified and, on unix, its inode, which a rename over
/// it changes; on Windows, where an inode is not at hand, its size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stamp {
    modified: Option<SystemTime>,
    ident: u64,
}

impl Stamp {
    pub fn new(modified: Option<SystemTime>, ident: u64) -> Self {
        Self { modified, ident }
    }

    /// The stamp of the file at `path`; `None` when it cannot be read, as while an installer
    /// has replaced it and not yet put the new one.
    pub fn of(path: &Path) -> Option<Self> {
        let meta = std::fs::metadata(path).ok()?;
        Some(Self::new(meta.modified().ok(), ident(&meta)))
    }
}

#[cfg(unix)]
fn ident(meta: &std::fs::Metadata) -> u64 {
    std::os::unix::fs::MetadataExt::ino(meta)
}

#[cfg(not(unix))]
fn ident(meta: &std::fs::Metadata) -> u64 {
    meta.len()
}

/// The binary being watched and what it looked like when last looked at.
#[derive(Debug)]
pub struct ExeWatch {
    exe: PathBuf,
    seen: Stamp,
    looked: Instant,
}

impl ExeWatch {
    /// Starts watching `exe`, remembering how it is now; `None` when it cannot be read.
    pub fn start(exe: PathBuf, now: Instant) -> Option<Self> {
        let seen = Stamp::of(&exe)?;
        Some(Self {
            exe,
            seen,
            looked: now,
        })
    }

    /// Starts watching the binary this nudo is started from again.
    pub fn of_this_nudo() -> Option<Self> {
        Self::start(crate::install_channel::stable_exe()?, Instant::now())
    }

    /// Looks at the file if the terminal was just focused (`focused`) or [`EVERY`] has passed
    /// since the last look. Returns the path when it changed since the last time it said so,
    /// which counts as seen then; a file that cannot be read now is looked at again later.
    pub fn poll(&mut self, now: Instant, focused: bool) -> Option<&Path> {
        if !focused && now.saturating_duration_since(self.looked) < EVERY {
            return None;
        }
        self.looked = now;
        let now_is = Stamp::of(&self.exe)?;
        (now_is != self.seen).then(|| {
            self.seen = now_is;
            self.exe.as_path()
        })
    }
}

/// The version that `--version` output names, when it is another than `running`: the
/// output is the program's name and its version, `nudo 0.3.0+abc1234`. Anything else gives
/// `None`, and so does the same version, which is a file touched and not updated.
pub fn newer_version(output: &str, running: &str) -> Option<String> {
    let found = clean(output.split_whitespace().last()?)?;
    (Some(&found) != clean(running).as_ref()).then(|| found.to_string())
}

/// Runs `exe --version` on a thread and sends what version it says, once, through `sender`;
/// `running` is the version of this process. A binary that does not answer, answers
/// something else or answers the same version sends `None`.
pub fn spawn<T: From<Option<String>> + Send + 'static>(
    exe: PathBuf,
    running: &'static str,
    sender: Sender<T>,
) {
    std::thread::spawn(move || {
        let found = Command::new(&exe)
            .arg("--version")
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .ok()
            .filter(|out| out.status.success())
            .and_then(|out| newer_version(&String::from_utf8_lossy(&out.stdout), running));
        // The loop may be gone by now.
        let _ = sender.send(found.into());
    });
}

#[cfg(test)]
mod tests {
    use std::time::UNIX_EPOCH;

    use super::*;

    fn at(secs: u64) -> Option<SystemTime> {
        UNIX_EPOCH.checked_add(Duration::from_secs(secs))
    }

    #[test]
    fn a_file_is_the_same_when_neither_its_time_nor_its_identity_changed() {
        assert_eq!(Stamp::new(at(5), 1), Stamp::new(at(5), 1));
    }

    #[test]
    fn another_inode_or_size_is_another_file() {
        assert_ne!(Stamp::new(at(5), 1), Stamp::new(at(5), 2));
    }

    #[test]
    fn another_modification_time_is_another_file() {
        assert_ne!(Stamp::new(at(5), 1), Stamp::new(at(6), 1));
        assert_ne!(Stamp::new(at(5), 1), Stamp::new(None, 1));
    }

    fn watched(dir: &Path) -> (ExeWatch, PathBuf, Instant) {
        let exe = dir.join("nudo");
        std::fs::write(&exe, "old").unwrap();
        let t0 = Instant::now();
        (ExeWatch::start(exe.clone(), t0).unwrap(), exe, t0)
    }

    #[test]
    fn it_looks_when_focused_or_after_a_minute_and_says_a_change_once() {
        let dir = tempfile::tempdir().unwrap();
        let (mut watch, exe, t0) = watched(dir.path());
        assert!(watch.poll(t0, true).is_none(), "nothing changed");
        // A new file in its place, as an installer leaves it (a new inode and size).
        let other = dir.path().join("new");
        std::fs::write(&other, "a longer new binary").unwrap();
        std::fs::rename(&other, &exe).unwrap();
        let soon = t0 + EVERY / 2;
        assert!(watch.poll(soon, false).is_none(), "not due yet");
        assert_eq!(watch.poll(soon, true), Some(exe.as_path()), "focused");
        assert!(watch.poll(soon + EVERY, false).is_none(), "said once");
    }

    #[test]
    fn it_looks_by_itself_every_minute() {
        let dir = tempfile::tempdir().unwrap();
        let (mut watch, exe, t0) = watched(dir.path());
        std::fs::write(&exe, "a longer binary than before").unwrap();
        assert!(watch.poll(t0 + EVERY / 2, false).is_none());
        assert_eq!(watch.poll(t0 + EVERY, false), Some(exe.as_path()));
    }

    #[test]
    fn a_file_that_cannot_be_read_is_looked_at_again_later() {
        let dir = tempfile::tempdir().unwrap();
        let (mut watch, exe, t0) = watched(dir.path());
        std::fs::remove_file(&exe).unwrap();
        assert!(watch.poll(t0, true).is_none());
        std::fs::write(&exe, "a longer binary than before").unwrap();
        assert_eq!(watch.poll(t0, true), Some(exe.as_path()));
    }

    #[test]
    fn a_missing_file_is_not_watched() {
        let dir = tempfile::tempdir().unwrap();
        assert!(ExeWatch::start(dir.path().join("nope"), Instant::now()).is_none());
    }

    #[test]
    fn the_version_is_the_last_word_of_the_output() {
        assert_eq!(
            newer_version("nudo 0.3.0\n", "0.2.0+abc1234").as_deref(),
            Some("0.3.0")
        );
        assert_eq!(
            newer_version("nudo 0.3.0+def5678\n", "0.2.0").as_deref(),
            Some("0.3.0")
        );
    }

    #[test]
    fn the_same_version_is_not_news() {
        assert_eq!(newer_version("nudo 0.2.0+def5678", "0.2.0+abc1234"), None);
    }

    #[test]
    fn output_that_is_not_a_version_gives_nothing() {
        for output in ["", "\n", "nudo", "error: not a nudo", "nudo v?"] {
            assert_eq!(newer_version(output, "0.2.0"), None, "{output:?}");
        }
    }

    #[cfg(unix)]
    fn script(dir: &Path, body: &str) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let path = dir.join("nudo");
        std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        path
    }

    #[cfg(unix)]
    fn answer(body: &str) -> Option<String> {
        let dir = tempfile::tempdir().unwrap();
        let exe = script(dir.path(), body);
        let (tx, rx) = std::sync::mpsc::channel::<Option<String>>();
        spawn(exe, "0.2.0", tx);
        rx.recv_timeout(Duration::from_secs(10)).unwrap()
    }

    #[cfg(unix)]
    #[test]
    fn the_new_binary_is_asked_for_its_version() {
        assert_eq!(answer("echo nudo 0.3.0").as_deref(), Some("0.3.0"));
    }

    #[cfg(unix)]
    #[test]
    fn a_binary_that_fails_or_babbles_sends_no_notice() {
        assert_eq!(answer("echo nudo 0.3.0; exit 1"), None);
        assert_eq!(answer("echo what is this"), None);
        assert_eq!(answer("exit 0"), None);
    }

    #[test]
    fn a_binary_that_is_not_there_sends_no_notice() {
        let (tx, rx) = std::sync::mpsc::channel::<Option<String>>();
        spawn(PathBuf::from("/nope/nudo"), "0.2.0", tx);
        assert_eq!(rx.recv_timeout(Duration::from_secs(10)).unwrap(), None);
    }
}
