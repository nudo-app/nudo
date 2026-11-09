//! Folders on this machine that a cloud service keeps in sync. Used only to suggest a
//! backup folder; nudo never picks one by itself.

use std::path::{Path, PathBuf};

use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CloudFolder {
    pub path: PathBuf,
    pub label: String,
}

/// Cloud folders found under `home`, in a stable order.
pub fn detect(home: &Path) -> Vec<CloudFolder> {
    let mut found = Vec::new();
    // The same folder can be reached by several paths (`~/Dropbox` links to
    // `~/Library/CloudStorage/Dropbox`): list it once, under the first name found.
    let mut add = |path: PathBuf, label: &str| {
        let duplicate = found
            .iter()
            .any(|f: &CloudFolder| real_path(&f.path) == real_path(&path));
        if path.is_dir() && !duplicate {
            found.push(CloudFolder {
                path,
                label: label.to_string(),
            });
        }
    };

    add(
        home.join("Library/Mobile Documents/com~apple~CloudDocs"),
        "iCloud Drive",
    );
    // macOS File Provider: Google Drive, OneDrive, Dropbox, kDrive, Box…
    if let Ok(entries) = std::fs::read_dir(home.join("Library/CloudStorage")) {
        let mut entries: Vec<_> = entries.flatten().map(|e| e.path()).collect();
        entries.sort();
        for path in entries {
            let label = path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            add(path, &label);
        }
    }
    for (name, label) in [
        ("Dropbox", "Dropbox"),
        ("OneDrive", "OneDrive"),
        ("Google Drive", "Google Drive"),
        ("kDrive", "kDrive"),
        ("Nextcloud", "Nextcloud"),
        ("pCloudDrive", "pCloud"),
        ("Sync", "Sync.com"),
    ] {
        add(home.join(name), label);
    }
    found
}

/// Whether `dir` is inside one of `folders`.
pub fn is_synced(dir: &Path, folders: &[CloudFolder]) -> bool {
    let dir = real_path(dir);
    folders.iter().any(|f| dir.starts_with(real_path(&f.path)))
}

/// Resolves symlinks in the part of `path` that exists, so a folder that is not created
/// yet still compares correctly (e.g. `/var` vs `/private/var` on macOS).
fn real_path(path: &Path) -> PathBuf {
    for ancestor in path.ancestors() {
        if let Ok(real) = ancestor.canonicalize() {
            let rest = path.strip_prefix(ancestor).unwrap_or(Path::new(""));
            return real.join(rest);
        }
    }
    path.to_path_buf()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_known_folders_and_checks_membership() {
        let home = tempfile::TempDir::new().unwrap();
        let h = home.path();
        std::fs::create_dir_all(h.join("Library/Mobile Documents/com~apple~CloudDocs")).unwrap();
        std::fs::create_dir_all(h.join("Library/CloudStorage/GoogleDrive-me@example.com")).unwrap();
        std::fs::create_dir_all(h.join("kDrive/backups")).unwrap();
        std::fs::create_dir_all(h.join("Library/CloudStorage/Dropbox")).unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(h.join("Library/CloudStorage/Dropbox"), h.join("Dropbox"))
            .unwrap();
        std::fs::create_dir_all(h.join("Documents")).unwrap();

        let found = detect(h);
        let labels: Vec<_> = found.iter().map(|f| f.label.as_str()).collect();
        assert_eq!(
            labels,
            [
                "iCloud Drive",
                "Dropbox",
                "GoogleDrive-me@example.com",
                "kDrive"
            ]
        );

        assert!(is_synced(&h.join("kDrive/backups"), &found));
        assert!(is_synced(&h.join("kDrive/backups/not-yet-created"), &found));
        assert!(!is_synced(&h.join("Documents"), &found));
        assert!(!is_synced(&h.join("kDrive-old"), &found));
    }
}
