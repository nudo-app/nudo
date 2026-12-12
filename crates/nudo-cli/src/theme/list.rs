//! The themes there are, for `nudo theme list`: the embedded ones and the files of the user's
//! themes folder.

use std::path::{Path, PathBuf};

use serde::Serialize;

use super::embedded;
use super::load::valid_name;

/// A theme a name gives.
#[derive(Debug, PartialEq, Serialize)]
pub struct Entry {
    pub name: String,
    /// `embedded` or `user`.
    pub source: &'static str,
    /// The file of a user theme.
    pub path: Option<PathBuf>,
    /// A user theme that stands in for the embedded one of its name.
    pub replaces_embedded: bool,
}

/// The themes of `dir` (the user themes folder, if there is one) and the embedded ones, by
/// name. A user theme of an embedded name replaces it, and so is listed in its place.
/// Files that cannot be theme names are skipped; whether a theme is valid is for
/// `nudo theme check`.
pub fn list(dir: Option<&Path>) -> Result<Vec<Entry>, std::io::Error> {
    let entries: Vec<Entry> = embedded()
        .map(|(name, _)| Entry {
            name: name.to_string(),
            source: "embedded",
            path: None,
            replaces_embedded: false,
        })
        .collect();
    let files = match dir.map(std::fs::read_dir) {
        None => return Ok(entries),
        Some(Err(e)) if e.kind() == std::io::ErrorKind::NotFound => return Ok(entries),
        Some(files) => files?,
    };
    let mut users = Vec::new();
    for file in files {
        let path = file?.path();
        let (Some(name), Some("toml")) = (
            path.file_stem().and_then(|s| s.to_str()),
            path.extension().and_then(|e| e.to_str()),
        ) else {
            continue;
        };
        if !valid_name(name) || !path.is_file() {
            continue;
        }
        users.push(Entry {
            name: name.to_string(),
            source: "user",
            path: Some(path),
            replaces_embedded: false,
        });
    }
    // An embedded theme is replaced when the file the loader opens for its name exists, which
    // follows the case rules of the volume; the file may be spelled otherwise on one that
    // ignores case. Every file is listed as itself.
    let mut embedded = Vec::new();
    for entry in entries {
        let opened = dir.is_some_and(|d| d.join(format!("{}.toml", entry.name)).is_file());
        let replacing = users
            .iter()
            .position(|u| u.name == entry.name)
            .or_else(|| {
                users
                    .iter()
                    .position(|u| u.name.eq_ignore_ascii_case(&entry.name))
            })
            .filter(|_| opened);
        match replacing {
            Some(at) => users[at].replaces_embedded = true,
            None => embedded.push(entry),
        }
    }
    embedded.extend(users);
    embedded.sort_by_key(|e| e.name.to_ascii_lowercase());
    Ok(embedded)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::catalog::CATALOG;

    /// The themes of `dir` that are not the catalog's, which have their own test.
    fn listed(dir: Option<&Path>) -> Vec<Entry> {
        let mut entries = list(dir).unwrap();
        entries.retain(|e| e.source == "user" || !CATALOG.iter().any(|(name, _)| *name == e.name));
        entries
    }

    #[test]
    fn themes_are_listed_by_name_with_the_users_among_them() {
        let dir = tempfile::tempdir().unwrap();
        for file in ["mine.toml", "mono.toml", "bad name.toml", "notes.txt"] {
            std::fs::write(dir.path().join(file), "").unwrap();
        }
        std::fs::create_dir(dir.path().join("dir.toml")).unwrap();
        let entries = listed(Some(dir.path()));
        let shown: Vec<_> = entries
            .iter()
            .map(|e| (e.name.as_str(), e.source, e.replaces_embedded))
            .collect();
        assert_eq!(
            shown,
            [
                ("default", "embedded", false),
                ("mine", "user", false),
                ("mono", "user", true)
            ]
        );
        assert_eq!(entries[2].path, Some(dir.path().join("mono.toml")));
    }

    /// Whether the volume of `dir` treats `a.toml` and `A.toml` as one file.
    fn ignores_case(dir: &Path) -> bool {
        std::fs::write(dir.join("probe.toml"), "").unwrap();
        let same = dir.join("PROBE.toml").is_file();
        std::fs::remove_file(dir.join("probe.toml")).unwrap();
        same
    }

    #[test]
    fn a_file_in_another_case_replaces_the_embedded_theme_only_where_the_loader_opens_it() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("Mono.toml"), "").unwrap();
        let entries = listed(Some(dir.path()));
        let shown: Vec<_> = entries
            .iter()
            .map(|e| (&*e.name, e.source, e.replaces_embedded))
            .collect();
        if ignores_case(dir.path()) {
            assert_eq!(
                shown,
                [("default", "embedded", false), ("Mono", "user", true)]
            );
        } else {
            // `tui.theme = "mono"` loads the embedded theme here, and `Mono` is its own.
            assert_eq!(
                shown,
                [
                    ("default", "embedded", false),
                    ("mono", "embedded", false),
                    ("Mono", "user", false)
                ]
            );
        }
    }

    #[test]
    fn files_that_differ_only_in_case_are_each_listed() {
        let dir = tempfile::tempdir().unwrap();
        if ignores_case(dir.path()) {
            return;
        }
        for file in ["mine.toml", "Mine.toml"] {
            std::fs::write(dir.path().join(file), "").unwrap();
        }
        let entries = listed(Some(dir.path()));
        let users: Vec<_> = entries
            .iter()
            .filter(|e| e.source == "user")
            .map(|e| (&*e.name, e.replaces_embedded))
            .collect();
        assert_eq!(users.len(), 2);
        assert!(users.contains(&("mine", false)) && users.contains(&("Mine", false)));
    }

    #[test]
    fn without_a_folder_only_the_embedded_themes_are_there() {
        let dir = tempfile::tempdir().unwrap();
        let gone = dir.path().join("themes");
        for dir in [None, Some(gone.as_path())] {
            let names: Vec<_> = listed(dir).into_iter().map(|e| e.name).collect();
            assert_eq!(names, ["default", "mono"]);
        }
    }
}
