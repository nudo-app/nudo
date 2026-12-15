//! What Windows needs to replace `nudo.exe` while it runs: the file cannot be overwritten
//! or deleted, but it can be renamed. `nudo upgrade` renames it to `nudo.exe.<pid>.old`
//! before the installer writes the new one, and the first `nudo` started afterwards deletes
//! the `.old` files it finds beside itself, best effort (one still in use stays for next
//! time). The names and the cleanup work on every system, so they are tested on all.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// The suffix of a renamed executable, after the process id.
const OLD: &str = ".old";

/// The name `exe` is renamed to by the process `pid`: `nudo.exe` becomes
/// `nudo.exe.<pid>.old`.
pub fn old_name(exe: &Path, pid: u32) -> PathBuf {
    let mut name: OsString = exe.file_name().unwrap_or_default().to_owned();
    name.push(format!(".{pid}{OLD}"));
    exe.with_file_name(name)
}

/// The path a renamed executable had before: `nudo.exe.4242.old` is `nudo.exe`. `None`
/// for a path that is not a `.old` name.
pub fn original(path: &Path) -> Option<PathBuf> {
    let name = path.file_name()?.to_str()?;
    let stem = name.strip_suffix(OLD)?;
    let (original, pid) = stem.rsplit_once('.')?;
    let is_pid = !pid.is_empty() && pid.bytes().all(|b| b.is_ascii_digit());
    (is_pid && !original.is_empty()).then(|| path.with_file_name(original))
}

/// Renames the running executable at `exe` out of the way, and returns the new name.
pub fn retire(exe: &Path, pid: u32) -> std::io::Result<PathBuf> {
    let old = old_name(exe, pid);
    std::fs::rename(exe, &old)?;
    Ok(old)
}

/// Puts a retired executable back, when the update failed before it wrote a new one.
/// Does nothing if something is at `exe` already.
pub fn restore(exe: &Path, old: &Path) {
    if !exe.exists() {
        let _ = std::fs::rename(old, exe);
    }
}

/// Deletes the `.old` files of `exe` in its folder. A file that cannot be deleted (the
/// process that was renamed still runs) is left for the next time.
pub fn remove_old(exe: &Path) {
    let (Some(dir), Some(name)) = (exe.parent(), exe.file_name()) else {
        return;
    };
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if original(&path).is_some_and(|original| original.file_name() == Some(name)) {
            let _ = std::fs::remove_file(path);
        }
    }
}

/// [`remove_old`] for the running executable, on Windows; nothing elsewhere, where nothing
/// is ever renamed.
pub fn cleanup_at_startup() {
    if cfg!(windows)
        && let Ok(exe) = std::env::current_exe()
    {
        remove_old(&exe);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_old_name_has_the_pid_and_goes_back() {
        let old = old_name(Path::new(r"/x/bin/nudo.exe"), 4242);
        assert_eq!(old, Path::new("/x/bin/nudo.exe.4242.old"));
        assert_eq!(original(&old), Some(PathBuf::from("/x/bin/nudo.exe")));
    }

    #[test]
    fn only_a_pid_between_the_name_and_old_counts() {
        for not_old in [
            "/x/nudo.exe",
            "/x/nudo.exe.old",
            "/x/nudo.exe.abc.old",
            "/x/nudo.exe..old",
            "/x/.4242.old",
            "/x/",
        ] {
            assert_eq!(original(Path::new(not_old)), None, "{not_old}");
        }
    }

    #[test]
    fn retire_renames_and_restore_puts_it_back() {
        let dir = tempfile::tempdir().unwrap();
        let exe = dir.path().join("nudo.exe");
        std::fs::write(&exe, "old").unwrap();
        let old = retire(&exe, 7).unwrap();
        assert_eq!(old, dir.path().join("nudo.exe.7.old"));
        assert!(!exe.exists() && old.exists());
        restore(&exe, &old);
        assert_eq!(std::fs::read_to_string(&exe).unwrap(), "old");
        assert!(!old.exists());
    }

    #[test]
    fn restore_does_not_overwrite_a_new_executable() {
        let dir = tempfile::tempdir().unwrap();
        let exe = dir.path().join("nudo.exe");
        let old = retire_after_writing(&exe, "old");
        std::fs::write(&exe, "new").unwrap();
        restore(&exe, &old);
        assert_eq!(std::fs::read_to_string(&exe).unwrap(), "new");
        assert!(old.exists());
    }

    fn retire_after_writing(exe: &Path, content: &str) -> PathBuf {
        std::fs::write(exe, content).unwrap();
        retire(exe, 1).unwrap()
    }

    #[test]
    fn remove_old_deletes_only_the_old_files_of_this_executable() {
        let dir = tempfile::tempdir().unwrap();
        let exe = dir.path().join("nudo.exe");
        for name in [
            "nudo.exe",
            "nudo.exe.1.old",
            "nudo.exe.22.old",
            "nudod.exe.3.old",
            "notes.old",
        ] {
            std::fs::write(dir.path().join(name), "").unwrap();
        }
        remove_old(&exe);
        let mut left: Vec<String> = std::fs::read_dir(dir.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        left.sort();
        assert_eq!(left, ["notes.old", "nudo.exe", "nudod.exe.3.old"]);
    }

    #[test]
    fn remove_old_in_a_missing_folder_is_silent() {
        remove_old(Path::new("/no/such/folder/nudo.exe"));
        remove_old(Path::new("/"));
    }
}
