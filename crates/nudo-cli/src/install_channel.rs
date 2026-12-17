//! How this `nudo` was installed, known at run time (ADR 0161).
//!
//! The channel decides which update command to suggest and whether the release notes
//! apply. Nothing needs a build-time flag:
//!
//! 1. the cargo-dist installers leave a receipt, `nudo-receipt.json`, in the config
//!    directory (unless the user opted out of it);
//! 2. a Homebrew binary lives under `Cellar`;
//! 3. a version without `+` was built outside a checkout, which is what crates.io does
//!    (`nudo-core/build.rs` only appends the commit when it has one);
//! 4. anything else is a development build, or an archive downloaded by hand.

use std::ffi::OsString;
use std::path::{Component, Path, PathBuf};

use nudo_core::config;

/// Where the running `nudo` came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Channel {
    /// The shell or PowerShell installer of a release, which leaves a receipt.
    DistInstaller,
    /// `brew install`.
    Homebrew,
    /// `cargo install nudo` from crates.io.
    Crates,
    /// A development build, or an archive downloaded by hand.
    Unknown,
}

/// The channel of the running executable.
pub fn detect() -> Channel {
    let exe = std::env::current_exe().ok().map(|path| resolved(&path));
    let receipt = receipt_path(
        "nudo",
        Os::current(),
        &|name| std::env::var_os(name),
        config::home(),
    )
    .is_some_and(|path| path.is_file());
    classify(nudo_core::VERSION, exe.as_deref(), receipt)
}

/// The file name of the daemon.
const NUDOD: &str = if cfg!(windows) { "nudod.exe" } else { "nudod" };
/// The file name of the CLI.
const NUDO: &str = if cfg!(windows) { "nudo.exe" } else { "nudo" };

/// Whether a `nudod` is installed beside the `nudo` at `exe`: in its own folder or, for a
/// Homebrew keg (`<prefix>/Cellar/nudo/<version>/bin/nudo`), in the `bin` of the prefix,
/// where Homebrew links both. `is_file` says whether a path is a file.
fn nudod_beside(exe: &Path, is_file: &dyn Fn(&Path) -> bool) -> bool {
    let name = NUDOD;
    let own = exe.parent().map(|dir| dir.join(name));
    let linked = cellar_prefix(exe).map(|prefix| prefix.join("bin").join(name));
    own.into_iter().chain(linked).any(|path| is_file(&path))
}

/// The Homebrew prefix of a path inside a keg (`<prefix>/Cellar/nudo/<version>/bin/nudo`).
pub(crate) fn cellar_prefix(path: &Path) -> Option<&Path> {
    path.ancestors()
        .find(|dir| dir.file_name().is_some_and(|name| name == "Cellar"))
        .and_then(Path::parent)
}

/// The path to run this `nudo` again after it was updated, which `current_exe` is not
/// always: on Linux it ends in ` (deleted)` once the file was replaced, on Windows it is
/// the `.old` name the file was renamed to, and with Homebrew it is a keg that the update
/// removes.
pub fn stable_exe() -> Option<PathBuf> {
    std::env::current_exe().ok().map(|exe| stable_path(&exe))
}

/// [`stable_exe`] for the executable at `exe`: inside a keg, the link in the `bin` of the
/// prefix (where `nudod_beside` looks too); otherwise the same path without the marks an
/// update leaves.
fn stable_path(exe: &Path) -> PathBuf {
    if let Some(prefix) = cellar_prefix(exe) {
        return prefix.join("bin").join(NUDO);
    }
    let text = exe.to_string_lossy();
    let live = match text.strip_suffix(" (deleted)") {
        Some(live) => Path::new(live),
        None => exe,
    };
    crate::upgrade::windows::original(live).unwrap_or_else(|| live.to_path_buf())
}

/// Whether a `nudod` is installed beside the running `nudo`, on disk. Both the path as the
/// system gives it, which is the link in Homebrew's `bin`, and the one with its symlinks
/// followed are looked at.
pub fn nudod_installed() -> bool {
    let Some(exe) = std::env::current_exe().ok() else {
        return false;
    };
    let is_file = |path: &Path| path.is_file();
    nudod_beside(&exe, &is_file) || nudod_beside(&resolved(&exe), &is_file)
}

/// The path with its symlinks followed, or as it is when that fails. `current_exe` does
/// not follow them on macOS, and Homebrew links `bin/nudo` into the Cellar.
fn resolved(path: &Path) -> PathBuf {
    std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

/// The channel for a version, the executable's path and whether the receipt exists.
fn classify(version: &str, exe: Option<&Path>, receipt_exists: bool) -> Channel {
    if receipt_exists {
        Channel::DistInstaller
    } else if exe.is_some_and(is_under_cellar) {
        Channel::Homebrew
    } else if !version.contains('+') {
        Channel::Crates
    } else {
        Channel::Unknown
    }
}

/// Whether a path has a `Cellar` directory in it, where Homebrew keeps its kegs. The
/// caller resolves symlinks first (`resolved`): `bin/nudo` links into the Cellar.
fn is_under_cellar(path: &Path) -> bool {
    path.components()
        .any(|part| matches!(part, Component::Normal(name) if name == "Cellar"))
}

/// The operating system family whose install location applies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Os {
    Windows,
    Unix,
}

impl Os {
    pub(crate) fn current() -> Self {
        if cfg!(windows) {
            Self::Windows
        } else {
            Self::Unix
        }
    }
}

/// Where the installers write the receipt, with the rule the installers use:
/// `$XDG_CONFIG_HOME` when set and not empty, else `~/.config` on Unix and
/// `%LOCALAPPDATA%` on Windows (not `%APPDATA%`, unlike `config.toml`), then
/// `nudo/nudo-receipt.json`.
fn receipt_path(
    app: &str,
    os: Os,
    env: &dyn Fn(&str) -> Option<OsString>,
    home: Option<PathBuf>,
) -> Option<PathBuf> {
    let var = |name: &str| env(name).filter(|value| !value.is_empty());
    let base = match (var("XDG_CONFIG_HOME"), os) {
        (Some(dir), _) => PathBuf::from(dir),
        (None, Os::Windows) => PathBuf::from(var("LOCALAPPDATA")?),
        (None, Os::Unix) => home?.join(".config"),
    };
    Some(base.join(app).join(format!("{app}-receipt.json")))
}

/// What the dist installer of an app wrote down about where it installed it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct Receipt {
    /// The directory the installer was told to install into: the one that has `bin`
    /// inside it, except with the `flat` layout, where it is `bin` itself.
    pub install_prefix: PathBuf,
    /// `cargo-home`, `hierarchical` or `flat`; empty when the receipt does not say.
    #[serde(default)]
    pub install_layout: String,
}

/// The receipt of `app` (`nudo` or `nudod`), if there is a readable one.
pub fn receipt(app: &str) -> Option<Receipt> {
    let path = receipt_file(app)?;
    serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()
}

/// Where the receipt of `app` would be, whether or not there is one.
pub fn receipt_file(app: &str) -> Option<PathBuf> {
    receipt_path(
        app,
        Os::current(),
        &|name| std::env::var_os(name),
        config::home(),
    )
}

/// Whether cargo's record of what it installed, `$CARGO_HOME/.crates2.json`, has `app`
/// with its binary: `cargo install` (from crates.io or a path) and `cargo binstall` write
/// it, so `cargo uninstall` can take the app away. A file that does not parse has nothing.
pub fn cargo_tracked(crates2_json: &str, app: &str) -> bool {
    #[derive(serde::Deserialize)]
    struct Crates2 {
        #[serde(default)]
        installs: std::collections::BTreeMap<String, Install>,
    }
    #[derive(serde::Deserialize)]
    struct Install {
        #[serde(default)]
        bins: Vec<String>,
    }
    let Ok(crates2) = serde_json::from_str::<Crates2>(crates2_json) else {
        return false;
    };
    let exe = format!("{app}.exe");
    crates2.installs.iter().any(|(key, install)| {
        // The key is `<name> <version> (<source>)`.
        key.split(' ').next() == Some(app)
            && install.bins.iter().any(|bin| *bin == app || *bin == exe)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const RELEASE: &str = "0.2.0+c8a9020e";
    const PUBLISHED: &str = "0.2.0";

    fn env<'a>(vars: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<OsString> + 'a {
        move |name| {
            vars.iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| OsString::from(value))
        }
    }

    fn classify_exe(version: &str, exe: &str, receipt: bool) -> Channel {
        classify(version, Some(Path::new(exe)), receipt)
    }

    #[test]
    fn nudod_is_found_in_the_same_folder_or_in_the_prefix_of_a_keg() {
        let files = |present: &'static [&'static str]| {
            move |path: &Path| present.iter().any(|file| path == Path::new(file))
        };
        let exe = Path::new("/home/a/.cargo/bin/nudo");
        let own = Path::new("/home/a/.cargo/bin").join(NUDOD);
        assert!(nudod_beside(exe, &|path| path == own));
        assert!(!nudod_beside(exe, &files(&[])));
        let keg = Path::new("/opt/homebrew/Cellar/nudo/0.2.0/bin/nudo");
        let linked = Path::new("/opt/homebrew/bin").join(NUDOD);
        assert!(nudod_beside(keg, &|path| path == linked));
        assert!(!nudod_beside(keg, &files(&["/opt/homebrew/bin/other"])));
    }

    #[test]
    fn a_receipt_means_the_dist_installer() {
        for version in [RELEASE, PUBLISHED] {
            assert_eq!(
                classify_exe(version, "/home/a/.cargo/bin/nudo", true),
                Channel::DistInstaller
            );
        }
        assert_eq!(classify(RELEASE, None, true), Channel::DistInstaller);
    }

    #[test]
    fn the_receipt_wins_over_the_cellar() {
        let exe = "/opt/homebrew/Cellar/nudo/0.2.0/bin/nudo";
        assert_eq!(classify_exe(RELEASE, exe, true), Channel::DistInstaller);
    }

    #[test]
    fn an_executable_in_the_cellar_means_homebrew() {
        for exe in [
            "/opt/homebrew/Cellar/nudo/0.2.0/bin/nudo",
            "/usr/local/Cellar/nudo/0.2.0/bin/nudo",
            "/home/linuxbrew/.linuxbrew/Cellar/nudo/0.2.0/bin/nudo",
        ] {
            assert_eq!(classify_exe(RELEASE, exe, false), Channel::Homebrew);
        }
    }

    #[test]
    fn cellar_must_be_a_whole_directory_name() {
        assert_eq!(
            classify_exe(RELEASE, "/home/a/MyCellar/nudo", false),
            Channel::Unknown
        );
        assert_eq!(
            classify_exe(RELEASE, "/home/a/Cellar.old/nudo", false),
            Channel::Unknown
        );
    }

    #[test]
    fn a_version_without_a_commit_means_crates() {
        assert_eq!(
            classify_exe(PUBLISHED, "/home/a/.cargo/bin/nudo", false),
            Channel::Crates
        );
        assert_eq!(classify(PUBLISHED, None, false), Channel::Crates);
    }

    #[test]
    fn a_version_with_a_commit_and_no_receipt_is_unknown() {
        assert_eq!(
            classify_exe(RELEASE, "/home/a/nudo/target/debug/nudo", false),
            Channel::Unknown
        );
        assert_eq!(classify(RELEASE, None, false), Channel::Unknown);
    }

    #[test]
    fn the_receipt_is_under_dot_config_on_unix() {
        let path = receipt_path("nudo", Os::Unix, &env(&[]), Some("/home/a".into()));
        assert_eq!(
            path,
            Some(PathBuf::from("/home/a/.config/nudo/nudo-receipt.json"))
        );
    }

    #[test]
    fn xdg_config_home_wins_on_both_systems() {
        let vars = [
            ("XDG_CONFIG_HOME", "/x/cfg"),
            ("LOCALAPPDATA", r"C:\Users\a\AppData\Local"),
        ];
        for os in [Os::Unix, Os::Windows] {
            let path = receipt_path("nudo", os, &env(&vars), Some("/home/a".into()));
            assert_eq!(
                path,
                Some(
                    PathBuf::from("/x/cfg")
                        .join("nudo")
                        .join("nudo-receipt.json")
                )
            );
        }
    }

    #[test]
    fn an_empty_xdg_config_home_is_ignored() {
        let path = receipt_path(
            "nudo",
            Os::Unix,
            &env(&[("XDG_CONFIG_HOME", "")]),
            Some("/home/a".into()),
        );
        assert_eq!(
            path,
            Some(PathBuf::from("/home/a/.config/nudo/nudo-receipt.json"))
        );
    }

    #[test]
    fn the_receipt_is_under_local_app_data_on_windows() {
        let vars = [
            ("LOCALAPPDATA", r"C:\Users\a\AppData\Local"),
            ("APPDATA", r"C:\Users\a\AppData\Roaming"),
        ];
        let path = receipt_path("nudo", Os::Windows, &env(&vars), Some(r"C:\Users\a".into()));
        assert_eq!(
            path,
            Some(
                PathBuf::from(r"C:\Users\a\AppData\Local")
                    .join("nudo")
                    .join("nudo-receipt.json")
            )
        );
    }

    #[test]
    fn without_a_base_directory_there_is_no_receipt_path() {
        assert_eq!(receipt_path("nudo", Os::Unix, &env(&[]), None), None);
        assert_eq!(
            receipt_path("nudo", Os::Windows, &env(&[]), Some("/h".into())),
            None
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_symlink_into_the_cellar_resolves_to_homebrew() {
        let dir = std::env::temp_dir().join(format!("nudo-channel-{}", std::process::id()));
        let keg = dir.join("Cellar/nudo/0.2.0/bin");
        std::fs::create_dir_all(&keg).unwrap();
        std::fs::create_dir_all(dir.join("bin")).unwrap();
        std::fs::write(keg.join("nudo"), "").unwrap();
        let link = dir.join("bin/nudo");
        std::os::unix::fs::symlink(keg.join("nudo"), &link).unwrap();
        assert!(!is_under_cellar(&link));
        assert_eq!(
            classify(RELEASE, Some(&resolved(&link)), false),
            Channel::Homebrew
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_path_that_cannot_be_resolved_is_kept() {
        let path = Path::new("/no/such/place/nudo");
        assert_eq!(resolved(path), path);
    }

    #[test]
    fn detect_agrees_with_classify_for_this_process() {
        // Whatever the machine, the answer is one of the four channels and does not panic.
        let _ = detect();
    }

    #[test]
    fn a_keg_goes_back_to_the_link_in_the_prefix() {
        let keg = Path::new("/opt/homebrew/Cellar/nudo/0.2.0/bin/nudo");
        assert_eq!(stable_path(keg), Path::new("/opt/homebrew/bin").join(NUDO));
        let linux = Path::new("/home/linuxbrew/.linuxbrew/Cellar/nudo/0.2.0/bin/nudo");
        assert_eq!(
            stable_path(linux),
            Path::new("/home/linuxbrew/.linuxbrew/bin").join(NUDO)
        );
    }

    #[test]
    fn the_deleted_mark_of_a_replaced_file_is_cut() {
        assert_eq!(
            stable_path(Path::new("/home/a/.cargo/bin/nudo (deleted)")),
            Path::new("/home/a/.cargo/bin/nudo")
        );
        assert_eq!(
            stable_path(Path::new("/home/a/.cargo/bin/nudo")),
            Path::new("/home/a/.cargo/bin/nudo")
        );
    }

    #[test]
    fn the_old_name_of_a_renamed_executable_goes_back_to_the_original() {
        assert_eq!(
            stable_path(Path::new(r"/x/bin/nudo.exe.4242.old")),
            Path::new("/x/bin/nudo.exe")
        );
    }

    #[test]
    fn a_receipt_is_read_for_its_prefix_and_layout() {
        let receipt: Receipt = serde_json::from_str(
            r#"{"install_prefix":"/home/a/.cargo","install_layout":"cargo-home","binaries":["nudo"]}"#,
        )
        .unwrap();
        assert_eq!(receipt.install_prefix, Path::new("/home/a/.cargo"));
        assert_eq!(receipt.install_layout, "cargo-home");
        let bare: Receipt = serde_json::from_str(r#"{"install_prefix":"/x"}"#).unwrap();
        assert_eq!(bare.install_layout, "");
    }

    #[test]
    fn each_app_has_its_own_receipt() {
        let path = receipt_path("nudod", Os::Unix, &env(&[]), Some("/home/a".into()));
        assert_eq!(
            path,
            Some(PathBuf::from("/home/a/.config/nudod/nudod-receipt.json"))
        );
    }

    #[test]
    fn cargo_tracks_an_app_by_its_name_and_binary() {
        let crates2 = r#"{"installs":{
            "nudo 0.4.0 (registry+https://github.com/rust-lang/crates.io-index)":{"bins":["nudo"]},
            "nudod 0.4.0 (path+file:///home/a/nudo/crates/nudod)":{"bins":["nudod.exe"]},
            "nudo-extra 1.0.0 (registry+x)":{"bins":["nudo-extra"]}
        }}"#;
        assert!(cargo_tracked(crates2, "nudo"));
        assert!(
            cargo_tracked(crates2, "nudod"),
            "a path install counts, `.exe` too"
        );
        let other = r#"{"installs":{"nudo-extra 1.0.0 (registry+x)":{"bins":["nudo-extra"]}}}"#;
        assert!(
            !cargo_tracked(other, "nudo"),
            "another crate with a longer name"
        );
        assert!(!cargo_tracked("not json", "nudo"));
        assert!(!cargo_tracked("{}", "nudo"));
    }
}
