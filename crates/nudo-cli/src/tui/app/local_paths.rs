//! Local paths in a task's notes and comments: the ones that exist on this machine are
//! links to the file or directory, which the system's opener opens.
//!
//! Whether a path exists is asked of the file system here, once per path written in the
//! open task and never while drawing: after each message, and when the data is replaced.
//! The view only reads the answers, which [`App::task_refs`] hands it. A reload forgets
//! them, so a file made or removed since is found again.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use nudo_core::model::{ProjectId, Task, TaskId};

use super::App;
use crate::tui::shared::links::{self, OpenUrl, TaskRefs};

/// What was found out about the paths written in tasks: for a project and a path as
/// written, the address that opens it, or `None` if there is nothing there.
#[derive(Default)]
pub(super) struct LocalPaths(HashMap<(ProjectId, String), Option<OpenUrl>>);

impl LocalPaths {
    pub(super) fn clear(&mut self) {
        self.0.clear();
    }
}

impl App {
    /// Looks for the paths written in the open task that have not been looked for yet.
    /// Over SSH there is nothing to look for: the files are on the server, not where the
    /// user is.
    ///
    /// It also finds what the text of each open task links to ([`Self::task_refs`]) when something
    /// changed it, so that a message that changes nothing costs nothing and a frame only
    /// reads the answer.
    pub(in crate::tui) fn resolve_local_paths(&mut self) {
        for id in self.detail.without_refs() {
            self.look_for_paths(id);
            if let Some(task) = self.task(id) {
                let refs = self.task_refs(task);
                self.detail.set_refs(id, refs);
            }
        }
    }

    fn look_for_paths(&mut self, id: TaskId) {
        if self.chrome.over_ssh() {
            return;
        }
        let Some(task) = self.task(id) else {
            return;
        };
        let project = task.project_id;
        let missing: Vec<String> = task_paths(task)
            .into_iter()
            .filter(|path| !self.local_paths.0.contains_key(&(project, path.clone())))
            .collect();
        if missing.is_empty() {
            return;
        }
        let dir = self.data.project_dir(project);
        for path in missing {
            let url = resolve(&path, dir.as_deref());
            self.local_paths.0.insert((project, path), url);
        }
    }

    /// Adds to `refs` the paths in `task`'s text that were found to exist.
    pub(super) fn add_path_refs(&self, task: &Task, refs: &mut TaskRefs) {
        if self.local_paths.0.is_empty() {
            return;
        }
        for path in task_paths(task) {
            let found = self.local_paths.0.get(&(task.project_id, path.clone()));
            if let Some(Some(url)) = found {
                refs.insert_path(&path, url.clone());
            }
        }
    }
}

/// The paths as written in the notes and comments of `task`, each once.
fn task_paths(task: &Task) -> Vec<String> {
    let texts = std::iter::once(task.notes_md.as_str())
        .chain(task.comments.iter().map(|c| c.body_md.as_str()));
    let mut paths: Vec<String> = Vec::new();
    for text in texts {
        for (_, path) in links::path_candidates(text) {
            if !paths.iter().any(|seen| seen == path) {
                paths.push(path.to_string());
            }
        }
    }
    paths
}

/// The address of the file or directory `path` names, if it exists. A relative path is
/// relative to `dir`, the project's directory on this machine; with none, it names nothing.
/// A path that names another machine names nothing either, and the disk is not asked.
fn resolve(path: &str, dir: Option<&Path>) -> Option<OpenUrl> {
    if names_a_server(path) {
        return None;
    }
    let full = if path.starts_with('~') {
        nudo_core::config::expand_tilde(path)
    } else if Path::new(path).is_absolute() {
        PathBuf::from(path)
    } else {
        dir?.join(path)
    };
    links::file_url(&full.canonicalize().ok()?)
}

/// Whether `path`, as written, names a server: it starts with two separators, of either
/// kind, as written or once a leading `~` is taken off, since what is left then replaces
/// the home directory. Such paths are linked on no system.
fn names_a_server(path: &str) -> bool {
    const SEPARATORS: [char; 2] = ['/', '\\'];
    let rest = match path.strip_prefix('~') {
        Some(rest) => rest.strip_prefix(SEPARATORS).unwrap_or(rest),
        None => path,
    };
    rest.strip_prefix(SEPARATORS)
        .is_some_and(|rest| rest.starts_with(SEPARATORS))
}

#[cfg(test)]
mod tests {
    use nudo_core::model::{ProjectKind, ProjectPath, TaskCount};

    use super::*;
    use crate::tui::tests::fixture::{local_noon, project, task};

    #[test]
    // Unix only: the notes link Unix-style paths (`/x`, `./x`, `~/x`); a Windows drive path is not recognised yet.
    #[cfg(unix)]
    fn a_path_is_resolved_against_the_directory_of_the_project() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("src")).unwrap();
        std::fs::write(dir.path().join("src/a b.rs"), "").unwrap();
        let dir = dir.path().canonicalize().unwrap();
        let url = resolve("src/a b.rs", Some(&dir)).unwrap();
        assert_eq!(
            url.as_str(),
            format!("file://{}/src/a%20b.rs", dir.display())
        );
        assert!(resolve("src", Some(&dir)).is_some(), "a directory too");
        assert!(resolve("src/none.rs", Some(&dir)).is_none());
        assert!(resolve("src/a b.rs", None).is_none(), "no directory");
        let absolute = dir.join("src");
        assert!(resolve(absolute.to_str().unwrap(), None).is_some());
    }

    #[test]
    fn a_path_that_starts_with_two_separators_names_a_server() {
        let servers = [
            "//s/r/x",
            r"\\s\r/x",
            r"/\s/r",
            r"\/s/r",
            "//?/UNC/s/r",
            "//./x",
            "~///s/r",
            r"~/\\s\r/x",
        ];
        for path in servers {
            assert!(names_a_server(path), "{path}");
        }
        for path in ["/etc/hosts", "~/a", "~", "./a", "src//a", "C:/a", "~//a"] {
            assert!(!names_a_server(path), "{path}");
        }
    }

    #[test]
    #[cfg(unix)]
    fn a_path_that_starts_with_two_separators_is_not_looked_for() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().canonicalize().unwrap().join("a.txt");
        std::fs::write(&path, "").unwrap();
        assert!(resolve(&format!("/{}", path.display()), None).is_none());
    }

    /// An app on a project at `dir`, with the task `t` open and these notes.
    fn open_with(dir: Option<&Path>, notes: &str) -> (App, Task) {
        let here = project("here", ProjectKind::Git);
        let p = here.project.id;
        let mut open = task("t", p, None, None);
        open.notes_md = notes.into();
        let mut app = App::new(Some(p), local_noon("2026-10-19").date_naive(), "t".into());
        app.set_data(vec![here], vec![open.clone()], TaskCount::default());
        if let Some(dir) = dir {
            app.set_paths(vec![ProjectPath {
                project_id: p,
                path: dir.display().to_string(),
            }]);
        }
        app.select_task(open.id);
        app.open_detail();
        (app, open)
    }

    #[test]
    fn only_the_paths_of_the_open_task_that_exist_are_links() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("here.txt"), "").unwrap();
        let notes = "see ./here.txt and ./gone.txt";
        let (mut app, open) = open_with(Some(dir.path()), notes);
        assert!(app.task_refs(&open).is_empty(), "drawing looks at nothing");
        app.resolve_local_paths();
        let refs = app.task_refs(&open);
        let ranges = links::link_ranges(notes, &refs, true);
        assert_eq!(ranges.len(), 1);
        assert_eq!(&notes[ranges[0].0.clone()], "./here.txt");
        // A reload forgets the answers.
        app.local_paths.clear();
        assert!(app.task_refs(&open).is_empty());
    }

    #[test]
    // Unix only: the notes link Unix-style paths (`/x`, `./x`, `~/x`); a Windows drive path is not recognised yet.
    #[cfg(unix)]
    fn a_project_without_a_directory_here_links_only_absolute_paths() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("a.txt"), "").unwrap();
        let notes = format!("./a.txt and {}", dir.path().join("a.txt").display());
        let (mut app, open) = open_with(None, &notes);
        app.resolve_local_paths();
        let ranges = links::link_ranges(&notes, &app.task_refs(&open), true);
        assert_eq!(ranges.len(), 1);
        assert!(notes[ranges[0].0.clone()].starts_with('/'));
    }

    #[test]
    fn over_ssh_nothing_is_looked_for() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("a.txt"), "").unwrap();
        let (mut app, open) = open_with(Some(dir.path()), "./a.txt");
        app.set_over_ssh(true);
        app.resolve_local_paths();
        assert!(app.task_refs(&open).is_empty());
    }
}
