//! The file that carries the TUI across its relaunch after an update: written private by the
//! process that updated, named in `NUDO_TUI_RESUME`, and read and deleted by the one that
//! starts next (ADR 0167). Anything wrong with it is ignored: the TUI then opens as it
//! always does.

use std::ffi::OsStr;
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::error::{Error, Result};
use crate::tui::shared::resume::Resume;

/// The variable that names the file for the process that relaunches.
pub const ENV: &str = "NUDO_TUI_RESUME";

/// How every file starts its name, which is also what makes one safe to delete.
const PREFIX: &str = "nudo-resume-";

/// The most a file of ours can weigh: a view and an id.
const LIMIT: u64 = 4096;

/// Writes `resume` to a new file only the user can read, and leaves it there for the next
/// process to take.
pub fn write(resume: &Resume) -> Result<PathBuf> {
    let io = |e: std::io::Error| Error::Io(fl!("cli-err-notes-create", reason = e.to_string()));
    let mut file = tempfile::Builder::new()
        .prefix(PREFIX)
        .suffix(".json")
        .tempfile()
        .map_err(io)?;
    file.write_all(resume.to_json().as_bytes()).map_err(io)?;
    let (_, path) = file.keep().map_err(|e| io(e.error))?;
    Ok(path)
}

/// What the file named by `value` (the variable's) holds, which is deleted on the way. `None`
/// when there is no variable, no file, or it is unreadable, too big or foreign.
pub fn take(value: Option<&OsStr>) -> Option<Resume> {
    let path = Path::new(value?);
    let text = read(path);
    // Only what we named: the variable could point at any file.
    if path
        .file_name()
        .is_some_and(|name| name.to_string_lossy().starts_with(PREFIX))
    {
        let _ = std::fs::remove_file(path);
    }
    Resume::parse(&text?)
}

fn read(path: &Path) -> Option<String> {
    let meta = std::fs::symlink_metadata(path).ok()?;
    if !meta.is_file() || meta.len() > LIMIT {
        return None;
    }
    std::fs::read_to_string(path).ok()
}

#[cfg(test)]
mod tests {
    use nudo_core::model::TaskId;
    use uuid::Uuid;

    use super::*;
    use crate::tui::shared::resume::ResumeView;

    fn resume() -> Resume {
        let task = TaskId::from_uuid(Uuid::from_u128(7));
        Resume::new(ResumeView::All, Some(task))
    }

    #[test]
    fn the_file_is_taken_once_and_deleted() {
        let path = write(&resume()).unwrap();
        assert!(path.exists());
        assert_eq!(take(Some(path.as_os_str())), Some(resume()));
        assert!(!path.exists());
        assert_eq!(take(Some(path.as_os_str())), None);
    }

    #[cfg(unix)]
    #[test]
    fn the_file_is_private() {
        use std::os::unix::fs::PermissionsExt;
        let path = write(&resume()).unwrap();
        let mode = std::fs::metadata(&path).unwrap().permissions().mode();
        take(Some(path.as_os_str()));
        assert_eq!(mode & 0o077, 0, "{mode:o}");
    }

    #[test]
    fn the_file_holds_the_view_and_the_task_and_nothing_typed() {
        let path = write(&resume()).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        take(Some(path.as_os_str()));
        let json: serde_json::Value = serde_json::from_str(&text).unwrap();
        let mut keys: Vec<_> = json.as_object().unwrap().keys().cloned().collect();
        keys.sort();
        assert_eq!(keys, ["kind", "selected", "view"]);
    }

    #[test]
    fn a_missing_corrupt_or_foreign_file_is_ignored() {
        assert_eq!(take(None), None);
        let dir = tempfile::tempdir().unwrap();
        let missing = dir.path().join("nudo-resume-missing.json");
        assert_eq!(take(Some(missing.as_os_str())), None);

        let corrupt = dir.path().join("nudo-resume-corrupt.json");
        std::fs::write(&corrupt, "{ nope").unwrap();
        assert_eq!(take(Some(corrupt.as_os_str())), None);
        assert!(!corrupt.exists(), "it is one of ours, so it goes");

        let foreign = dir.path().join("notes.json");
        std::fs::write(&foreign, r#"{"kind":"another","view":"all"}"#).unwrap();
        assert_eq!(take(Some(foreign.as_os_str())), None);
        assert!(foreign.exists(), "what we did not name is left alone");

        let big = dir.path().join("nudo-resume-big.json");
        std::fs::write(&big, "x".repeat(5000)).unwrap();
        assert_eq!(take(Some(big.as_os_str())), None);

        assert_eq!(take(Some(dir.path().as_os_str())), None, "a directory");
    }
}
