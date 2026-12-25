//! The files that notes and comments link to: the local paths that exist on this machine
//! are links to the file or directory, which the system's opener opens, and every `file:`
//! link is examined before it is opened, to ask first about the ones that can run
//! something or are on another machine.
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

/// What to do with a link that is about to be opened.
#[derive(Debug, PartialEq)]
pub(super) enum Vetted {
    /// Hand this address to the opener.
    Open(OpenUrl),
    /// Ask about `path` first, and hand `url` to the opener on a yes.
    Ask {
        url: OpenUrl,
        path: String,
        reason: Reason,
    },
    /// The file is not there.
    Gone,
}

/// Why opening a link is asked about first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Reason {
    /// It may run or install something, or nudo cannot tell what it is.
    Runs,
    /// It is on another machine.
    Elsewhere,
}

/// Where a `file:` address points, told from its text alone.
#[derive(Debug, PartialEq)]
enum Place {
    Here(String),
    Elsewhere,
    Unreadable,
}

/// What opening `url` takes. Only `file:` links are examined: a web or mail address opens
/// as it is. A file on this machine is judged by what it resolves to, and that is what the
/// opener is given, not what was written.
pub(super) fn vet(url: OpenUrl) -> Vetted {
    if !url.names_file() {
        return Vetted::Open(url);
    }
    match place(url.as_str(), cfg!(windows)) {
        Place::Here(path) => vet_path(Path::new(&path), url),
        Place::Elsewhere => ask(url.clone(), url.as_str(), Reason::Elsewhere),
        Place::Unreadable => ask(url.clone(), url.as_str(), Reason::Runs),
    }
}

fn ask(url: OpenUrl, path: &str, reason: Reason) -> Vetted {
    Vetted::Ask {
        url,
        path: path.to_owned(),
        reason,
    }
}

/// [`vet`] for the path on this machine that `written` names.
fn vet_path(path: &Path, written: OpenUrl) -> Vetted {
    use std::io::ErrorKind::{NotADirectory, NotFound};

    let found = path
        .canonicalize()
        .and_then(|full| full.metadata().map(|meta| (full, meta)));
    let (full, meta) = match found {
        Ok(found) => found,
        Err(e) if matches!(e.kind(), NotFound | NotADirectory) => return Vetted::Gone,
        Err(_) => {
            let shown = path.display().to_string();
            return ask(written, &shown, Reason::Runs);
        }
    };
    let shown = full.display().to_string();
    let Some(url) = links::file_url(&full) else {
        return ask(written, &shown, Reason::Runs);
    };
    // A network share, which Windows resolves to a path of this form.
    let reason = if cfg!(windows) && shown.starts_with(r"\\?\UNC\") {
        Some(Reason::Elsewhere)
    } else {
        #[cfg(unix)]
        let executable = {
            use std::os::unix::fs::PermissionsExt as _;
            meta.permissions().mode() & 0o111 != 0
        };
        #[cfg(not(unix))]
        let executable = false;
        (may_run(&full, meta.is_dir(), meta.is_file(), executable)
            || (cfg!(target_os = "macos") && meta.is_file() && is_finder_alias(&full)))
        .then_some(Reason::Runs)
    };
    match reason {
        Some(reason) => ask(url, &shown, reason),
        None => Vetted::Open(url),
    }
}

/// Whether the file is an alias of the Finder, told by how its content starts. It opens
/// another file, which its name says nothing about and `canonicalize` does not follow.
fn is_finder_alias(path: &Path) -> bool {
    use std::io::Read as _;

    let mut head = [0; 12];
    std::fs::File::open(path)
        .and_then(|mut file| file.read_exact(&mut head))
        .is_ok_and(|()| head == *b"book\0\0\0\0mark")
}

/// Reads the `file:` address `url` without asking the disk. Its query and fragment are
/// left out, and only no host and `localhost` are this machine.
fn place(url: &str, windows: bool) -> Place {
    let rest = url.split_once(':').map_or("", |(_, rest)| rest);
    let rest = rest.split(['?', '#']).next().unwrap_or_default();
    let path = match rest.strip_prefix("//") {
        Some(after) => {
            let (host, path) = after.split_at(after.find('/').unwrap_or(after.len()));
            if !host.is_empty() && !host.eq_ignore_ascii_case("localhost") {
                return Place::Elsewhere;
            }
            path
        }
        None => rest,
    };
    let Some(path) = decode(path).filter(|path| path.starts_with('/')) else {
        return Place::Unreadable;
    };
    if names_a_server(&path) {
        return Place::Elsewhere;
    }
    if !windows {
        return Place::Here(path);
    }
    let path = &path[1..];
    if names_a_server(path) {
        return Place::Elsewhere;
    }
    match path.as_bytes() {
        // Another `:` names a stream of the file, not the file.
        [drive, b':', b'/' | b'\\', rest @ ..]
            if drive.is_ascii_alphabetic() && !rest.contains(&b':') =>
        {
            Place::Here(path.to_owned())
        }
        _ => Place::Unreadable,
    }
}

/// Decodes the `%XX` of `path`, if they are well formed and give text without a NUL.
fn decode(path: &str) -> Option<String> {
    let mut parts = path.split('%');
    let mut bytes = parts.next()?.as_bytes().to_vec();
    for part in parts {
        let hex = part.get(..2)?;
        if !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        bytes.push(u8::from_str_radix(hex, 16).ok()?);
        bytes.extend_from_slice(&part.as_bytes()[2..]);
    }
    String::from_utf8(bytes).ok().filter(|s| !s.contains('\0'))
}

/// The name of this system, as [`runs`] knows it.
const OS: &str = if cfg!(target_os = "macos") {
    "macos"
} else if cfg!(windows) {
    "windows"
} else {
    "linux"
};

/// Whether opening what is at `path` may run or install something, given what is there.
fn may_run(path: &Path, directory: bool, regular: bool, executable: bool) -> bool {
    let ext = path
        .extension()
        .map(|ext| ext.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    if directory {
        return runs(&ext, OS);
    }
    !regular || runs(&ext, OS) || (executable && !is_document(&ext))
}

/// Whether the system `os` (`macos`, `windows` or another) runs or installs a file with
/// this lowercase extension when it opens it.
fn runs(ext: &str, os: &str) -> bool {
    let list = match os {
        "macos" => {
            "app command tool terminal pkg mpkg dmg jar workflow action prefpane saver \
             mobileconfig configprofile shortcut wflow service term jnlp url webloc inetloc \
             fileloc afploc ftploc vncloc mailloc newsloc iso img sparseimage sparsebundle"
        }
        "windows" => {
            "exe com scr pif bat cmd ps1 vbs vbe js jse wsf wsh hta msi msp msc cpl reg jar \
             lnk url scf appref-ms msix appx appinstaller settingcontent-ms iso img vhd vhdx \
             py pyw pyc pyz pyzw sh application msixbundle appxbundle msu chm diagcab jnlp \
             library-ms search-ms searchconnector-ms website rdp xll theme themepack"
        }
        _ => {
            "desktop appimage run deb rpm flatpak flatpakref flatpakrepo snap jar jnlp exe msi \
              bat lnk"
        }
    };
    list.split_whitespace().any(|known| known == ext)
}

/// Whether the extension is that of a picture, video, sound, document or text, which open in a
/// viewer whatever their permissions: on a disk without them every file looks executable.
fn is_document(ext: &str) -> bool {
    "png jpg jpeg gif webp heic heif bmp tif tiff svg ico avif mp4 mov mkv avi webm m4v \
     mp3 wav flac aac ogg m4a opus pdf txt md csv json log \
     doc docx xls xlsx ppt pptx odt ods odp rtf epub html htm xml yaml yml toml zip"
        .split_whitespace()
        .any(|known| known == ext)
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

    fn url(dest: &str) -> OpenUrl {
        OpenUrl::parse(dest).unwrap()
    }

    #[test]
    fn an_address_is_read_without_the_disk() {
        let here = |path: &str| Place::Here(path.to_owned());
        for (address, path) in [
            ("file:///a%20b.txt", "/a b.txt"),
            ("FILE://LocalHost/x?q=1#f", "/x"),
            ("file:/x#f?q", "/x"),
            ("file:///a%23b", "/a#b"),
        ] {
            assert_eq!(place(address, false), here(path), "{address}");
        }
        for address in [
            "file://server/share/a.png",
            "file://127.0.0.1/x",
            "file:////server/x",
            "file:///%2Fserver/x",
            "file:///%5Cserver/x",
            "file://server",
        ] {
            assert_eq!(place(address, false), Place::Elsewhere, "{address}");
        }
        for address in [
            "file:x",
            "file://",
            "file:///a%00b",
            "file:///a%zz",
            "file:///a%2",
            "file:///%FF",
        ] {
            assert_eq!(place(address, false), Place::Unreadable, "{address}");
        }
        assert_eq!(place("file:///C:/a.txt", true), here("C:/a.txt"));
        assert_eq!(place("file:///%5C%5Cs/x", true), Place::Elsewhere);
        assert_eq!(place("file:////s/x", true), Place::Elsewhere);
        assert_eq!(place("file:///a.txt", true), Place::Unreadable);
        assert_eq!(place("file:///C:/a.txt:b", true), Place::Unreadable);
    }

    #[test]
    fn each_system_runs_its_own_extensions() {
        for (os, ext) in [
            ("macos", "command"),
            ("macos", "app"),
            ("macos", "pkg"),
            ("macos", "service"),
            ("macos", "vncloc"),
            ("linux", "desktop"),
            ("linux", "appimage"),
            ("windows", "exe"),
            ("windows", "ps1"),
            ("windows", "lnk"),
        ] {
            assert!(runs(ext, os), "{os} {ext}");
        }
        for os in ["macos", "linux", "windows"] {
            for ext in ["", "png", "pdf", "txt", "rs", "mp4", "html"] {
                assert!(!runs(ext, os), "{os} {ext}");
            }
        }
        assert!(!runs("command", "linux"));
        assert!(!runs("desktop", "macos"));
    }

    #[cfg(unix)]
    fn made(dir: &Path, name: &str, mode: u32) -> OpenUrl {
        use std::os::unix::fs::PermissionsExt as _;

        let path = dir.join(name);
        std::fs::write(&path, "").unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode)).unwrap();
        links::file_url(&path).unwrap()
    }

    #[test]
    #[cfg(unix)]
    fn a_file_is_judged_by_what_it_is() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path().canonicalize().unwrap();
        let asks = |url: OpenUrl| {
            matches!(
                vet(url),
                Vetted::Ask {
                    reason: Reason::Runs,
                    ..
                }
            )
        };
        for (name, mode) in [("run", 0o755), ("a.sh", 0o700), ("a.PNG", 0o755)] {
            let found = asks(made(&dir, name, mode));
            assert_eq!(found, name != "a.PNG", "{name}");
        }
        for name in ["a.sh", "plain", "b.rs"] {
            let url = made(&dir, name, 0o644);
            assert_eq!(vet(url.clone()), Vetted::Open(url), "{name}");
        }
        std::fs::create_dir(dir.join("folder")).unwrap();
        let folder = links::file_url(&dir.join("folder")).unwrap();
        assert_eq!(vet(folder.clone()), Vetted::Open(folder));
        let socket = dir.join("s");
        let _listener = std::os::unix::net::UnixListener::bind(&socket).unwrap();
        assert!(asks(links::file_url(&socket).unwrap()), "a socket");
        let gone = url(&format!("file://{}/none", dir.display()));
        assert_eq!(vet(gone), Vetted::Gone);
    }

    #[test]
    #[cfg(unix)]
    fn a_link_is_judged_and_opened_by_its_target() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path().canonicalize().unwrap();
        let target = made(&dir, "x.command", 0o755);
        std::os::unix::fs::symlink(dir.join("x.command"), dir.join("photo.png")).unwrap();
        let written = links::file_url(&dir.join("photo.png"));
        // `file_url` of the link itself: what is written, not where it leads.
        let Vetted::Ask { url, path, reason } = vet(written.unwrap()) else {
            panic!("a question");
        };
        assert_eq!(reason, Reason::Runs);
        assert_eq!(path, dir.join("x.command").display().to_string());
        assert_eq!(url, target);
    }

    #[test]
    #[cfg(target_os = "macos")]
    fn an_alias_of_the_finder_is_asked_about() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path().canonicalize().unwrap();
        let alias = dir.join("photo.png");
        std::fs::write(&alias, b"book\0\0\0\0mark\0\0\0\0").unwrap();
        let url = links::file_url(&alias).unwrap();
        let shown = alias.display().to_string();
        assert_eq!(vet(url.clone()), ask(url, &shown, Reason::Runs));
    }

    #[test]
    fn a_web_address_is_not_examined_and_another_machine_is_not_asked() {
        let web = url("https://example.com/a.exe");
        assert_eq!(vet(web.clone()), Vetted::Open(web));
        let far = url("file://server/a.png");
        assert_eq!(
            vet(far.clone()),
            Vetted::Ask {
                url: far.clone(),
                path: far.to_string(),
                reason: Reason::Elsewhere
            }
        );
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
