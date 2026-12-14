//! The nudo skill, written to disk by the binary so an agent can link it ([0160]).
//!
//! The files are those of this build: `SKILL.md` and the default theme it points to.
//! [`ensure_installed`] runs at every start and touches only the files whose content
//! differs, so after an update the first `nudo` run leaves the new skill in place.
//!
//! [0160]: ../../../docs/adr/0160-the-cli-writes-its-skill-to-disk.md

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::theme;

/// The skill's instructions. The source lives in the crate so `cargo publish` carries it;
/// `skills/nudo/SKILL.md` is a copy a test keeps equal.
pub(crate) const SKILL_MD: &str = include_str!("../skill/SKILL.md");

/// The files of the skill, theme first: `SKILL.md` looks for it beside itself, so a reader
/// that sees the new `SKILL.md` finds the theme it describes.
const FILES: [(&str, &str); 2] = [
    ("default-theme.toml", theme::DEFAULT),
    ("SKILL.md", SKILL_MD),
];

/// Where the skill goes: its own folder under the data directory (on Windows the data and
/// state directories are one, and the database lives there), named like the skill so a link
/// to it carries that name.
pub(crate) fn dir() -> Option<PathBuf> {
    nudo_core::config::data_dir().map(|dir| dir.join("skill").join("nudo"))
}

/// Writes the skill's files into `dir`, creating it, and returns `dir`.
pub(crate) fn install_into(dir: &Path) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    for (name, content) in FILES {
        let path = dir.join(name);
        if fs::read_to_string(&path).is_ok_and(|current| current == content) {
            continue;
        }
        // A reader never sees half a file: the content is written aside and renamed over.
        let mut file = tempfile::NamedTempFile::new_in(dir)?;
        file.write_all(content.as_bytes())?;
        file.persist(&path).map_err(|e| e.error)?;
    }
    Ok(())
}

/// Makes sure the skill of this build is on disk and returns its folder.
pub(crate) fn ensure_installed() -> io::Result<PathBuf> {
    let dir = dir().ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no data directory"))?;
    install_into(&dir)?;
    Ok(dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_creates_both_files() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("skill").join("nudo");
        install_into(&dir).unwrap();
        assert_eq!(fs::read_to_string(dir.join("SKILL.md")).unwrap(), SKILL_MD);
        assert_eq!(
            fs::read_to_string(dir.join("default-theme.toml")).unwrap(),
            theme::DEFAULT
        );
    }

    #[test]
    fn it_does_not_rewrite_files_that_are_equal() {
        let tmp = tempfile::tempdir().unwrap();
        install_into(tmp.path()).unwrap();
        let mtime = || {
            fs::metadata(tmp.path().join("SKILL.md"))
                .unwrap()
                .modified()
                .unwrap()
        };
        let before = mtime();
        std::thread::sleep(std::time::Duration::from_millis(30));
        install_into(tmp.path()).unwrap();
        assert_eq!(mtime(), before);
    }

    #[test]
    fn it_replaces_a_file_that_differs() {
        let tmp = tempfile::tempdir().unwrap();
        fs::write(tmp.path().join("SKILL.md"), "old").unwrap();
        install_into(tmp.path()).unwrap();
        assert_eq!(
            fs::read_to_string(tmp.path().join("SKILL.md")).unwrap(),
            SKILL_MD
        );
        // No temporary file is left behind.
        assert_eq!(fs::read_dir(tmp.path()).unwrap().count(), 2);
    }

    #[test]
    fn it_fails_without_panicking_when_it_cannot_write() {
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("in-the-way");
        fs::write(&file, "x").unwrap();
        assert!(install_into(&file.join("nudo")).is_err());
    }

    #[test]
    fn the_skill_in_the_repo_is_the_embedded_one() {
        assert_eq!(
            include_str!("../../../skills/nudo/SKILL.md"),
            SKILL_MD,
            "copy crates/nudo-cli/skill/SKILL.md to skills/nudo/SKILL.md"
        );
    }
}
