//! What `nudo uninstall` removes, as a pure function of what is installed where: nothing
//! here touches the disk or a process. The caller looks at the disk and passes only the
//! paths that exist.

use std::path::{Path, PathBuf};

use crate::install_channel::{Os, cellar_prefix};
use crate::upgrade::plan::{App, Step as RunStep};

/// One thing `nudo uninstall` does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    /// `brew uninstall` or `cargo uninstall`.
    Run(RunStep),
    RemoveFile(PathBuf),
    /// A folder and everything in it.
    RemoveDir(PathBuf),
    /// A folder, only if nothing is left in it.
    RemoveDirIfEmpty(PathBuf),
}

impl Step {
    /// The command as a person would type it, for what is asked and what `--dry-run` says.
    pub fn describe(&self) -> String {
        match self {
            Self::Run(step) => step.describe(),
            Self::RemoveFile(path) => format!("rm {}", path.display()),
            Self::RemoveDir(path) => format!("rm -r {}", path.display()),
            Self::RemoveDirIfEmpty(path) => format!("rmdir {}", path.display()),
        }
    }
}

/// Who takes an app away.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Remover {
    Brew,
    Cargo,
    /// The installer script left a receipt; its files are deleted.
    Installer,
    /// Nothing says how it got there (an archive, a copy, a development build): its file
    /// is deleted.
    Files,
}

impl Remover {
    /// The name in `--json` and in the text.
    pub fn name(self) -> &'static str {
        match self {
            Self::Brew => "homebrew",
            Self::Cargo => "cargo",
            Self::Installer => "installer",
            Self::Files => "files",
        }
    }
}

/// One installed app: where it is and what is known about how it got there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Installed {
    /// The path it is run as (for Homebrew, the link in the prefix's `bin`).
    pub path: PathBuf,
    /// The same path with its symlinks followed.
    pub resolved: PathBuf,
    /// Whether its installer receipt exists.
    pub receipt: bool,
    /// Whether `.crates2.json` lists it.
    pub cargo_tracked: bool,
}

/// What `--purge` deletes besides the program.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Purge {
    /// `config.toml`, and whether it is where nudo puts it by default (not `NUDO_CONFIG`):
    /// then its whole folder goes, else only the file and the themes beside it.
    pub config_file: Option<PathBuf>,
    pub config_is_default: bool,
    pub themes: Option<PathBuf>,
    /// The data folder (the database, the backups by default, the skill) and the state
    /// folder (the log, the TUI's state); one and the same on Windows.
    pub data: Option<PathBuf>,
    pub state: Option<PathBuf>,
}

/// What the plan depends on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Inputs {
    pub os: Os,
    pub nudo: Installed,
    pub nudod: Option<Installed>,
    /// `$CARGO_HOME/bin`, with its symlinks followed.
    pub cargo_bin: Option<PathBuf>,
    pub brew: PathBuf,
    pub cargo: PathBuf,
    /// The receipt files that exist.
    pub receipts: Vec<PathBuf>,
    /// The skill's folder, if it exists.
    pub skill: Option<PathBuf>,
    pub purge: Option<Purge>,
    /// Paths the user chose that hold data and are never deleted: a `backup.dir`,
    /// `NUDO_DB`, `NUDO_NUDOD`. They are listed for the user to remove.
    pub chosen: Vec<PathBuf>,
    /// The home folder, which is never deleted.
    pub home: Option<PathBuf>,
}

/// How the running `nudo.exe` goes on Windows, after this process ends.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Deferred {
    Remove(PathBuf),
    CargoUninstall(PathBuf),
}

/// What `nudo uninstall` does, in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    /// How `nudo` itself goes.
    pub remover: Remover,
    pub steps: Vec<Step>,
    pub deferred: Option<Deferred>,
    /// What stays for the user to remove.
    pub left: Vec<PathBuf>,
}

/// The plan: `nudod` before `nudo`, then the receipts, the skill and, with `--purge`, the
/// config, data and state folders. On Windows the running `nudo.exe` cannot be deleted,
/// so it goes in [`Plan::deferred`] instead of a step.
pub fn plan(inputs: &Inputs) -> Plan {
    let nudo = remover(inputs, &inputs.nudo);
    let apps: Vec<(App, &Installed, Remover)> = inputs
        .nudod
        .iter()
        .map(|nudod| (App::Nudod, nudod, remover(inputs, nudod)))
        .chain([(App::Nudo, &inputs.nudo, nudo)])
        .collect();
    let windows = inputs.os == Os::Windows;
    let deferred = windows.then(|| match nudo {
        Remover::Cargo => Deferred::CargoUninstall(inputs.cargo.clone()),
        _ => Deferred::Remove(inputs.nudo.path.clone()),
    });
    let now = |app: App| !(windows && app == App::Nudo);
    let mut steps = Vec::new();
    for (remover, program, verb) in [
        (Remover::Brew, &inputs.brew, "uninstall"),
        (Remover::Cargo, &inputs.cargo, "uninstall"),
    ] {
        let names: Vec<String> = apps
            .iter()
            .filter(|(app, _, by)| *by == remover && now(*app))
            .map(|(app, _, _)| app.name().to_string())
            .collect();
        if !names.is_empty() {
            steps.push(Step::Run(RunStep::Run {
                program: program.clone(),
                args: std::iter::once(verb.to_string()).chain(names).collect(),
            }));
        }
    }
    steps.extend(
        apps.iter()
            .filter(|(app, _, by)| matches!(by, Remover::Installer | Remover::Files) && now(*app))
            .map(|(_, installed, _)| Step::RemoveFile(installed.path.clone())),
    );
    steps.extend(inputs.receipts.iter().cloned().map(Step::RemoveFile));
    steps.extend(
        inputs
            .receipts
            .iter()
            .filter_map(|receipt| receipt.parent())
            .map(|dir| Step::RemoveDirIfEmpty(dir.to_path_buf())),
    );
    if let Some(skill) = &inputs.skill {
        steps.push(Step::RemoveDir(skill.clone()));
        if let Some(parent) = skill.parent() {
            steps.push(Step::RemoveDirIfEmpty(parent.to_path_buf()));
        }
    }
    let mut left = Vec::new();
    if let Some(purge) = &inputs.purge {
        purge_steps(purge, &mut steps);
        left.extend(inputs.chosen.iter().cloned());
    }
    // Belt and braces: a folder that is not nudo's own is never deleted, only listed.
    steps.retain(|step| match step {
        Step::RemoveDir(dir) if !owned(dir, inputs.home.as_deref()) => {
            left.push(dir.clone());
            false
        }
        _ => true,
    });
    Plan {
        remover: nudo,
        steps,
        deferred,
        left,
    }
}

fn purge_steps(purge: &Purge, steps: &mut Vec<Step>) {
    match (&purge.config_file, purge.config_is_default) {
        (Some(file), true) => {
            if let Some(dir) = file.parent() {
                steps.push(Step::RemoveDir(dir.to_path_buf()));
            }
        }
        (Some(file), false) => {
            steps.push(Step::RemoveFile(file.clone()));
            steps.extend(purge.themes.iter().cloned().map(Step::RemoveDir));
        }
        (None, _) => steps.extend(purge.themes.iter().cloned().map(Step::RemoveDir)),
    }
    let mut dirs: Vec<&PathBuf> = purge.data.iter().chain(&purge.state).collect();
    dirs.dedup();
    steps.extend(dirs.into_iter().cloned().map(Step::RemoveDir));
}

/// How `installed` goes: its receipt first, then Homebrew's Cellar, then cargo's record
/// (only if this copy is the one in cargo's `bin`), else as a file.
fn remover(inputs: &Inputs, installed: &Installed) -> Remover {
    let in_cargo_bin = || {
        inputs
            .cargo_bin
            .as_deref()
            .is_some_and(|bin| installed.resolved.parent() == Some(bin))
    };
    if installed.receipt {
        Remover::Installer
    } else if cellar_prefix(&installed.resolved).is_some() {
        Remover::Brew
    } else if installed.cargo_tracked && in_cargo_bin() {
        Remover::Cargo
    } else {
        Remover::Files
    }
}

/// Whether `dir` is a folder nudo made: named `nudo`, `nudod`, `skill` or `themes`, and
/// neither the root nor the home folder.
fn owned(dir: &Path, home: Option<&Path>) -> bool {
    let named = dir
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| matches!(name, "nudo" | "nudod" | "skill" | "themes"));
    named && dir.parent().is_some() && Some(dir) != home
}

#[cfg(test)]
mod tests;
