//! Files and directories only their owner can read. The database and its backups hold every
//! task of every user, the server log says who connects and from where, and what a process
//! creates is readable by the whole machine under the usual umask. On a system without Unix
//! permissions these create the files and nothing else.

use std::fs::{File, OpenOptions};
use std::io;
use std::path::Path;

/// Opens `path` to append to it, creating it for its owner alone. One that the group or the
/// others could use stops being so; if it is not ours to change, it is opened as it is.
pub fn open_append(path: &Path) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.append(true).create(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let file = options.open(path)?;
    #[cfg(unix)]
    restrict_open(&file);
    Ok(file)
}

#[cfg(unix)]
fn restrict_open(file: &File) {
    use std::os::unix::fs::PermissionsExt;
    let Ok(metadata) = file.metadata() else {
        return;
    };
    let mode = metadata.permissions().mode();
    if mode & 0o077 != 0 {
        // A file that is not ours to change is no reason not to work.
        file.set_permissions(std::fs::Permissions::from_mode(mode & !0o077))
            .ok();
    }
}

/// Creates `path`, empty, unless it exists, and takes from the group and the others what they
/// can do with it. A file that is not ours to change stays as it is, with a warning: it is no
/// reason not to work.
#[cfg(feature = "store")]
pub(crate) fn ensure_file(path: &Path) -> io::Result<()> {
    let mut options = OpenOptions::new();
    options.append(true).create(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options.open(path)?;
    restrict(path);
    Ok(())
}

/// Creates `dir` and the parents it lacks. One that exists keeps its permissions: it may be
/// shared on purpose, and the files inside are private on their own.
pub fn create_dir(dir: &Path) -> io::Result<()> {
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(dir)
}

/// Leaves an existing file to its owner; nothing if there is none.
#[cfg(all(unix, feature = "store"))]
pub(crate) fn restrict(path: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let Ok(metadata) = std::fs::metadata(path) else {
        return;
    };
    let mode = metadata.permissions().mode();
    let private = mode & !0o077;
    if private == mode {
        return;
    }
    let private = std::fs::Permissions::from_mode(private);
    if let Err(err) = std::fs::set_permissions(path, private) {
        tracing::warn!(
            "{} can be read by other users of this machine: {err}",
            path.display()
        );
    }
}

#[cfg(all(not(unix), feature = "store"))]
pub(crate) fn restrict(_: &Path) {}

#[cfg(all(test, unix))]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    use super::*;
    #[cfg(feature = "store")]
    use crate::Store;

    fn mode(path: &Path) -> u32 {
        std::fs::metadata(path).unwrap().permissions().mode() & 0o777
    }

    fn set_mode(path: &Path, mode: u32) {
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
    }

    #[test]
    fn an_appended_file_is_created_for_its_owner_alone() {
        let dir = tempfile::tempdir().unwrap();
        let log = dir.path().join("log");
        open_append(&log).unwrap();
        assert_eq!(mode(&log), 0o600);
    }

    #[test]
    fn an_appended_file_from_before_is_restricted_and_keeps_its_content() {
        let dir = tempfile::tempdir().unwrap();
        let log = dir.path().join("log");
        std::fs::write(&log, "before\n").unwrap();
        set_mode(&log, 0o644);
        io::Write::write_all(&mut open_append(&log).unwrap(), b"after\n").unwrap();
        assert_eq!(mode(&log), 0o600);
        assert_eq!(std::fs::read_to_string(&log).unwrap(), "before\nafter\n");
    }

    #[test]
    fn a_stricter_file_is_not_opened_up() {
        let dir = tempfile::tempdir().unwrap();
        let log = dir.path().join("log");
        std::fs::write(&log, "").unwrap();
        set_mode(&log, 0o200);
        open_append(&log).unwrap();
        assert_eq!(mode(&log), 0o200);
    }

    #[cfg(feature = "store")]
    #[test]
    fn the_database_and_its_backups_are_only_for_their_owner() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("new/data");
        create_dir(&data).unwrap();
        assert_eq!(mode(&data), 0o700);
        let db = data.join("nudo.db");
        let mut store = Store::open(&db).unwrap();
        store.ensure_admin().unwrap();
        for file in ["nudo.db", "nudo.db-wal", "nudo.db-shm"] {
            assert_eq!(mode(&data.join(file)), 0o600, "{file}");
        }
        let backups = dir.path().join("backups");
        let pending = store.start_snapshot(&backups).unwrap();
        pending.finish(false).unwrap();
        assert_eq!(mode(&backups), 0o700);
        for file in std::fs::read_dir(&backups).unwrap() {
            assert_eq!(mode(&file.unwrap().path()), 0o600);
        }
    }

    #[cfg(feature = "store")]
    #[test]
    fn a_database_from_before_is_restricted_when_it_is_opened() {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("nudo.db");
        let link = dir.path().join("link.db");
        std::os::unix::fs::symlink(&db, &link).unwrap();
        // Left open, so that its `-wal` stays.
        let _server = Store::open(&db).unwrap();
        let wal = dir.path().join("nudo.db-wal");
        for file in [&db, &wal] {
            std::fs::set_permissions(file, std::fs::Permissions::from_mode(0o644)).unwrap();
        }
        drop(Store::open(&link).unwrap());
        assert_eq!((mode(&db), mode(&wal)), (0o600, 0o600));
    }
}
