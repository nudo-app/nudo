//! What `nudo upgrade` runs (ADR 0167), as a pure function of how `nudo` was installed, the
//! system and what is installed: nothing here touches the disk, the network or a process.
//! Finding `brew` and `cargo` takes the one question it needs about the disk as an argument.

use std::path::{Path, PathBuf};

use crate::install_channel::{Channel, Os, Receipt, cellar_prefix};

/// Where the installers of the latest release are.
pub const DOWNLOAD_BASE: &str = "https://github.com/nudo-app/nudo/releases/latest/download";

/// The two programs of nudo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum App {
    Nudo,
    Nudod,
}

impl App {
    /// The name of the app, the crate and the installer.
    pub fn name(self) -> &'static str {
        match self {
            Self::Nudo => "nudo",
            Self::Nudod => "nudod",
        }
    }

    /// The installer reads its settings from variables named after the app.
    fn var(self, name: &str) -> String {
        format!("{}_{name}", self.name().to_uppercase())
    }
}

/// The interpreter of an installer script.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shell {
    Sh,
    PowerShell,
}

/// One thing `nudo upgrade` runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    /// A program with arguments: `brew` or `cargo`.
    Run { program: PathBuf, args: Vec<String> },
    /// The installer of a release, downloaded from `url` and run with `shell` and `env`.
    Installer {
        app: App,
        url: String,
        shell: Shell,
        env: Vec<(String, String)>,
    },
}

impl Step {
    /// The command as a person would type it, for what is asked and what `--check` says.
    pub fn describe(&self) -> String {
        match self {
            Self::Run { program, args } => {
                let name = program
                    .file_stem()
                    .map_or_else(|| program.to_string_lossy(), |name| name.to_string_lossy());
                std::iter::once(name.into_owned())
                    .chain(args.iter().cloned())
                    .collect::<Vec<_>>()
                    .join(" ")
            }
            Self::Installer {
                url,
                shell: Shell::Sh,
                ..
            } => format!("sh {url}"),
            Self::Installer {
                url,
                shell: Shell::PowerShell,
                ..
            } => format!("powershell -NoProfile -ExecutionPolicy Bypass -File {url}"),
        }
    }
}

/// What the plan depends on.
#[derive(Clone, Debug)]
pub struct Inputs<'a> {
    pub channel: Channel,
    pub os: Os,
    /// Whether a `nudod` is installed beside this `nudo`.
    pub nudod: bool,
    /// The `brew` to run, from [`find_brew`].
    pub brew: PathBuf,
    /// The `cargo` to run, from [`find_cargo`].
    pub cargo: PathBuf,
    /// Where the installers are: [`DOWNLOAD_BASE`], without a trailing slash.
    pub download_base: &'a str,
    /// The receipts the installers left: where each app was installed.
    pub nudo_receipt: Option<Receipt>,
    pub nudod_receipt: Option<Receipt>,
}

/// The steps that update `nudo`, and `nudod` if it is installed, through the channel of
/// `inputs`; `None` when the channel is not known, since nothing says how.
pub fn plan(inputs: &Inputs) -> Option<Vec<Step>> {
    let apps: &[App] = if inputs.nudod {
        &[App::Nudo, App::Nudod]
    } else {
        &[App::Nudo]
    };
    let names = || apps.iter().map(|app| app.name().to_string());
    match inputs.channel {
        Channel::Homebrew => Some(vec![Step::Run {
            program: inputs.brew.clone(),
            args: ["upgrade".to_string()].into_iter().chain(names()).collect(),
        }]),
        Channel::Crates => Some(vec![Step::Run {
            program: inputs.cargo.clone(),
            args: ["install".to_string()]
                .into_iter()
                .chain(names())
                .chain(["--locked".to_string()])
                .collect(),
        }]),
        Channel::DistInstaller => Some(apps.iter().map(|app| installer(inputs, *app)).collect()),
        Channel::Unknown => None,
    }
}

/// The step that runs the installer of `app`, told to install where the app is now.
fn installer(inputs: &Inputs, app: App) -> Step {
    let (shell, extension) = match inputs.os {
        Os::Windows => (Shell::PowerShell, "ps1"),
        Os::Unix => (Shell::Sh, "sh"),
    };
    // Both apps are installed by the same installer, so one's receipt stands for the other.
    let receipt = match app {
        App::Nudo => inputs.nudo_receipt.as_ref(),
        App::Nudod => inputs
            .nudod_receipt
            .as_ref()
            .or(inputs.nudo_receipt.as_ref()),
    };
    Step::Installer {
        app,
        url: format!(
            "{}/{}-installer.{extension}",
            inputs.download_base,
            app.name()
        ),
        shell,
        env: installer_env(app, receipt),
    }
}

/// The environment that makes the installer of `app` write where `receipt` says it did,
/// and leave the shell profiles alone, which the first install already changed.
///
/// `<APP>_INSTALL_DIR` is the directory that has `bin` inside, which is what a receipt
/// records, except for the `flat` layout, whose prefix is `bin` itself: that one is
/// `<APP>_UNMANAGED_INSTALL`, which also turns the profile edit off (ADR 0167).
fn installer_env(app: App, receipt: Option<&Receipt>) -> Vec<(String, String)> {
    let mut env = vec![(app.var("NO_MODIFY_PATH"), "1".to_string())];
    if let Some(receipt) = receipt {
        let name = if receipt.install_layout == "flat" {
            "UNMANAGED_INSTALL"
        } else {
            "INSTALL_DIR"
        };
        env.push((app.var(name), receipt.install_prefix.display().to_string()));
    }
    env
}

/// The `brew` of the prefix `exe` lives in (a keg or the `bin` Homebrew links into); the
/// one in the `PATH` when there is none there. `is_file` says whether a path is a file.
pub fn find_brew(exe: &Path, is_file: &dyn Fn(&Path) -> bool) -> PathBuf {
    let linked = cellar_prefix(exe).map(|prefix| prefix.join("bin").join("brew"));
    let beside = exe.parent().map(|dir| dir.join("brew"));
    linked
        .into_iter()
        .chain(beside)
        .find(|path| is_file(path))
        .unwrap_or_else(|| PathBuf::from("brew"))
}

/// The `cargo` next to `exe`, else the one in `$CARGO_HOME/bin` (`~/.cargo/bin` when it is
/// not set), else the one in the `PATH`.
pub fn find_cargo(
    exe: &Path,
    cargo_home: Option<PathBuf>,
    home: Option<PathBuf>,
    is_file: &dyn Fn(&Path) -> bool,
) -> PathBuf {
    let name = if cfg!(windows) { "cargo.exe" } else { "cargo" };
    let beside = exe.parent().map(|dir| dir.join(name));
    let in_home = cargo_home
        .or_else(|| home.map(|home| home.join(".cargo")))
        .map(|dir| dir.join("bin").join(name));
    beside
        .into_iter()
        .chain(in_home)
        .find(|path| is_file(path))
        .unwrap_or_else(|| PathBuf::from("cargo"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn receipt(prefix: &str, layout: &str) -> Receipt {
        Receipt {
            install_prefix: PathBuf::from(prefix),
            install_layout: layout.to_string(),
        }
    }

    fn inputs(channel: Channel, os: Os, nudod: bool) -> Inputs<'static> {
        Inputs {
            channel,
            os,
            nudod,
            brew: PathBuf::from("/opt/homebrew/bin/brew"),
            cargo: PathBuf::from("/home/a/.cargo/bin/cargo"),
            download_base: "https://dl.example/latest/download",
            nudo_receipt: None,
            nudod_receipt: None,
        }
    }

    fn lines(inputs: &Inputs) -> Vec<String> {
        plan(inputs).unwrap().iter().map(Step::describe).collect()
    }

    #[test]
    fn the_plan_of_every_channel_system_and_nudod() {
        let sh = "sh https://dl.example/latest/download";
        let ps = "powershell -NoProfile -ExecutionPolicy Bypass -File https://dl.example/latest/download";
        let table = [
            (
                Channel::Homebrew,
                Os::Unix,
                false,
                vec!["brew upgrade nudo".to_string()],
            ),
            (
                Channel::Homebrew,
                Os::Unix,
                true,
                vec!["brew upgrade nudo nudod".to_string()],
            ),
            (
                Channel::Crates,
                Os::Unix,
                false,
                vec!["cargo install nudo --locked".to_string()],
            ),
            (
                Channel::Crates,
                Os::Windows,
                true,
                vec!["cargo install nudo nudod --locked".to_string()],
            ),
            (
                Channel::DistInstaller,
                Os::Unix,
                false,
                vec![format!("{sh}/nudo-installer.sh")],
            ),
            (
                Channel::DistInstaller,
                Os::Unix,
                true,
                vec![
                    format!("{sh}/nudo-installer.sh"),
                    format!("{sh}/nudod-installer.sh"),
                ],
            ),
            (
                Channel::DistInstaller,
                Os::Windows,
                false,
                vec![format!("{ps}/nudo-installer.ps1")],
            ),
            (
                Channel::DistInstaller,
                Os::Windows,
                true,
                vec![
                    format!("{ps}/nudo-installer.ps1"),
                    format!("{ps}/nudod-installer.ps1"),
                ],
            ),
        ];
        for (channel, os, nudod, expected) in table {
            assert_eq!(
                lines(&inputs(channel, os, nudod)),
                expected,
                "{channel:?} {os:?} nudod={nudod}"
            );
        }
    }

    #[test]
    fn an_unknown_channel_has_no_plan() {
        assert_eq!(plan(&inputs(Channel::Unknown, Os::Unix, true)), None);
    }

    #[test]
    fn homebrew_and_cargo_run_the_programs_that_were_found() {
        let steps = plan(&inputs(Channel::Homebrew, Os::Unix, false)).unwrap();
        assert!(matches!(
            &steps[..],
            [Step::Run { program, .. }] if program == Path::new("/opt/homebrew/bin/brew")
        ));
        let steps = plan(&inputs(Channel::Crates, Os::Unix, false)).unwrap();
        assert!(matches!(
            &steps[..],
            [Step::Run { program, .. }] if program == Path::new("/home/a/.cargo/bin/cargo")
        ));
    }

    #[test]
    fn an_installer_installs_where_the_receipt_says_and_leaves_the_profile_alone() {
        let mut with = inputs(Channel::DistInstaller, Os::Unix, true);
        with.nudo_receipt = Some(receipt("/home/a/.cargo", "cargo-home"));
        with.nudod_receipt = Some(receipt("/opt/nudo", "hierarchical"));
        let steps = plan(&with).unwrap();
        let envs: Vec<_> = steps
            .iter()
            .map(|step| match step {
                Step::Installer { env, .. } => env.clone(),
                Step::Run { .. } => unreachable!(),
            })
            .collect();
        assert_eq!(
            envs[0],
            [
                ("NUDO_NO_MODIFY_PATH".to_string(), "1".to_string()),
                ("NUDO_INSTALL_DIR".to_string(), "/home/a/.cargo".to_string()),
            ]
        );
        assert_eq!(
            envs[1],
            [
                ("NUDOD_NO_MODIFY_PATH".to_string(), "1".to_string()),
                ("NUDOD_INSTALL_DIR".to_string(), "/opt/nudo".to_string()),
            ]
        );
    }

    #[test]
    fn a_flat_receipt_is_the_unmanaged_install_and_nudod_follows_nudo_without_its_own() {
        let mut with = inputs(Channel::DistInstaller, Os::Unix, true);
        with.nudo_receipt = Some(receipt("/home/a/bin", "flat"));
        let steps = plan(&with).unwrap();
        let Step::Installer { env, .. } = &steps[1] else {
            panic!("an installer");
        };
        assert!(env.contains(&(
            "NUDOD_UNMANAGED_INSTALL".to_string(),
            "/home/a/bin".to_string()
        )));
        assert!(env.iter().all(|(name, _)| name != "NUDOD_INSTALL_DIR"));
    }

    #[test]
    fn without_a_receipt_the_installer_is_left_to_its_default() {
        let steps = plan(&inputs(Channel::DistInstaller, Os::Unix, false)).unwrap();
        let Step::Installer { env, .. } = &steps[0] else {
            panic!("an installer");
        };
        assert_eq!(env, &[("NUDO_NO_MODIFY_PATH".to_string(), "1".to_string())]);
    }

    fn files(present: &'static [&'static str]) -> impl Fn(&Path) -> bool {
        move |path| present.iter().any(|file| path == Path::new(file))
    }

    #[test]
    fn brew_is_found_in_the_prefix_of_the_keg_or_beside_the_link() {
        let keg = Path::new("/opt/homebrew/Cellar/nudo/0.2.0/bin/nudo");
        assert_eq!(
            find_brew(keg, &files(&["/opt/homebrew/bin/brew"])),
            Path::new("/opt/homebrew/bin/brew")
        );
        let link = Path::new("/home/linuxbrew/.linuxbrew/bin/nudo");
        assert_eq!(
            find_brew(link, &files(&["/home/linuxbrew/.linuxbrew/bin/brew"])),
            Path::new("/home/linuxbrew/.linuxbrew/bin/brew")
        );
        assert_eq!(find_brew(link, &files(&[])), Path::new("brew"));
    }

    #[test]
    fn cargo_is_found_beside_nudo_then_in_cargo_home_then_in_the_path() {
        let exe = Path::new("/home/a/.cargo/bin/nudo");
        let name = if cfg!(windows) { "cargo.exe" } else { "cargo" };
        let beside = Path::new("/home/a/.cargo/bin").join(name);
        let in_home = Path::new("/opt/cargo/bin").join(name);
        let default_home = Path::new("/home/a/.cargo/bin").join(name);
        let is = |wanted: PathBuf| move |path: &Path| path == wanted;
        let cargo_home = Some(PathBuf::from("/opt/cargo"));
        let home = Some(PathBuf::from("/home/a"));
        assert_eq!(
            find_cargo(exe, cargo_home.clone(), home.clone(), &is(beside.clone())),
            beside
        );
        let elsewhere = Path::new("/usr/local/bin/nudo");
        assert_eq!(
            find_cargo(
                elsewhere,
                cargo_home.clone(),
                home.clone(),
                &is(in_home.clone())
            ),
            in_home
        );
        assert_eq!(
            find_cargo(elsewhere, None, home.clone(), &is(default_home.clone())),
            default_home
        );
        assert_eq!(
            find_cargo(elsewhere, cargo_home, home, &|_| false),
            Path::new("cargo")
        );
    }
}
