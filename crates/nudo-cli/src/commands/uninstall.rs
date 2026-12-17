//! `nudo uninstall`: takes `nudo` and `nudod` away through the channel that installed each,
//! with the skill link, the receipts and the skill's files; `--purge` also deletes the
//! config, data and state folders.
//!
//! Not a `Ctx` method: uninstalling must never auto-start a server first. The command talks
//! to the machine through a [`Host`], so that the order of what it does (ask, unlink, stop,
//! remove, defer) is tested without removing anything.

use std::io::{BufRead, IsTerminal, Write};
use std::path::{Path, PathBuf};

use nudo_core::config;
use serde::Serialize;

use crate::autostart::{self, Shutdown};
use crate::cli::UninstallArgs;
use crate::client::Client;
use crate::client_settings::Config;
use crate::error::{Error, Result};
use crate::install_channel::{self, Os};
use crate::output::{self, JsonLayout, JsonOutput};
use crate::skill;
use crate::uninstall::plan::{self, Deferred, Inputs, Installed, Plan, Purge, Step};
use crate::uninstall::windows;
use crate::upgrade::{plan::find_brew, plan::find_cargo, run};

/// `nudo uninstall --json`: what was (or, with `--dry-run`, would be) done.
#[derive(Serialize, Debug, PartialEq, Eq)]
pub(crate) struct Uninstalled {
    /// How `nudo` goes: `homebrew`, `cargo`, `installer` or `files`.
    pub(crate) channel: &'static str,
    /// What is deleted once this process has ended (Windows only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) deferred: Option<String>,
    pub(crate) dry_run: bool,
    /// The folders with the user's tasks and settings, kept without `--purge`.
    pub(crate) kept: Vec<String>,
    /// What stays for the user to remove: a `backup.dir`, `NUDO_DB`, `NUDO_NUDOD`.
    pub(crate) left: Vec<String>,
    pub(crate) purge: bool,
    /// `stopped`, `not_running`, `remote` or `container`; absent with `--dry-run`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) server: Option<&'static str>,
    /// Whether a local server still answered at the end.
    pub(crate) server_still_running: bool,
    /// The commands, in order.
    pub(crate) steps: Vec<String>,
}

impl JsonOutput for Uninstalled {
    const LAYOUT: JsonLayout = JsonLayout::CompactSorted;
}

/// What happened to the server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Server {
    Stopped,
    NotRunning,
    /// On another machine: not touched.
    Remote,
    /// In a container, which refused to stop.
    Container,
}

impl Server {
    fn name(&self) -> &'static str {
        match self {
            Self::Stopped => "stopped",
            Self::NotRunning => "not_running",
            Self::Remote => "remote",
            Self::Container => "container",
        }
    }
}

/// What `nudo uninstall` needs from the machine.
pub(crate) trait Host {
    fn plan(&self, purge: bool) -> Plan;
    /// The link to the skill in an agent's skills folder, if there is one that points to
    /// this skill.
    fn skill_link(&self) -> Option<PathBuf>;
    /// The folders with the user's tasks and settings that exist.
    fn kept(&self) -> Vec<PathBuf>;
    fn interactive(&self) -> bool;
    fn confirm(&mut self, question: &str) -> Result<bool>;
    fn unlink(&mut self, link: &Path) -> Result<()>;
    fn stop_server(&mut self) -> Result<Server>;
    fn execute(&mut self, steps: &[Step], to_stderr: bool) -> Result<()>;
    fn defer(&mut self, deferred: &Deferred) -> Result<()>;
    fn server_still_running(&self) -> bool;
    /// The address of the server, for the notices.
    fn server(&self) -> String;
}

pub(crate) fn run(
    args: &UninstallArgs,
    config: &Config,
    client: &Client,
    json: bool,
) -> Result<()> {
    let mut host = SystemHost::new(config, client);
    run_with(args, json, &mut host, &mut std::io::stdout().lock())
}

/// The command, against `host`. What a person reads goes to `out`; with `json` only the
/// one JSON answer does.
pub(crate) fn run_with(
    args: &UninstallArgs,
    json: bool,
    host: &mut impl Host,
    out: &mut impl Write,
) -> Result<()> {
    let plan = host.plan(args.purge);
    let link = host.skill_link();
    let kept = if args.purge { Vec::new() } else { host.kept() };
    let mut report = Uninstalled {
        channel: plan.remover.name(),
        deferred: plan.deferred.as_ref().map(describe_deferred),
        dry_run: args.dry_run,
        kept: shown(&kept),
        left: shown(&plan.left),
        purge: args.purge,
        server: None,
        server_still_running: false,
        steps: link
            .iter()
            .map(|link| format!("rm {}", link.display()))
            .chain(plan.steps.iter().map(Step::describe))
            .collect(),
    };
    if args.dry_run {
        return output::emit_to(out, json, &report, || {
            listed(fl!("cli-uninstall-dry-run"), &report)
        });
    }
    // Removing cannot be undone: `--json` alone is no answer, unlike `nudo upgrade`.
    if !args.yes {
        if json || !host.interactive() {
            return Err(Error::Usage(fl!("cli-err-uninstall-needs-yes")));
        }
        let mut question = listed(fl!("cli-uninstall-confirm"), &report);
        if args.purge {
            question.push('\n');
            question.push_str(&fl!("cli-uninstall-confirm-purge"));
        }
        question.push_str(&format!("\n{} ", fl!("cli-uninstall-prompt")));
        if !host.confirm(&question)? {
            say(out, &fl!("cli-uninstall-cancelled"));
            return Ok(());
        }
    }
    if let Some(link) = &link {
        host.unlink(link)?;
    }
    let server = host.stop_server()?;
    host.execute(&plan.steps, json)?;
    if let Some(deferred) = &plan.deferred {
        host.defer(deferred)?;
    }
    report.server_still_running =
        matches!(server, Server::Stopped | Server::NotRunning) && host.server_still_running();
    report.server = Some(server.name());
    output::emit_to(out, json, &report, || done_text(&report, &server, host))
}

/// `title`, then the steps one per line, and what stays.
fn listed(title: String, report: &Uninstalled) -> String {
    let mut text = title;
    for step in &report.steps {
        text.push_str(&format!("\n  {step}"));
    }
    if let Some(deferred) = &report.deferred {
        text.push_str(&format!("\n  {deferred}"));
    }
    push_paths(&mut text, &fl!("cli-uninstall-kept"), &report.kept);
    push_paths(&mut text, &fl!("cli-uninstall-left"), &report.left);
    text
}

fn done_text(report: &Uninstalled, server: &Server, host: &impl Host) -> String {
    let mut lines = vec![fl!("cli-uninstall-done")];
    if let Some(deferred) = &report.deferred {
        lines.push(fl!("cli-uninstall-deferred", command = deferred.as_str()));
    }
    match server {
        Server::Remote => lines.push(fl!("cli-uninstall-remote", server = host.server())),
        Server::Container => lines.push(fl!("cli-uninstall-container")),
        Server::Stopped | Server::NotRunning => {}
    }
    if report.server_still_running {
        lines.push(fl!(
            "cli-uninstall-server-still-running",
            server = host.server()
        ));
    }
    lines.push(fl!("cli-uninstall-skill-elsewhere"));
    let mut text = lines.join("\n");
    push_paths(&mut text, &fl!("cli-uninstall-kept"), &report.kept);
    push_paths(&mut text, &fl!("cli-uninstall-left"), &report.left);
    text
}

fn push_paths(text: &mut String, title: &str, paths: &[String]) {
    if paths.is_empty() {
        return;
    }
    text.push_str(&format!("\n{title}"));
    for path in paths {
        text.push_str(&format!("\n  {path}"));
    }
}

/// What runs after this process ends, as a person would type it.
fn describe_deferred(deferred: &Deferred) -> String {
    match deferred {
        Deferred::Remove(exe) => format!("rm {}", exe.display()),
        Deferred::CargoUninstall(_) => "cargo uninstall nudo".to_string(),
    }
}

fn shown(paths: &[PathBuf]) -> Vec<String> {
    paths
        .iter()
        .map(|path| path.display().to_string())
        .collect()
}

fn say(out: &mut impl Write, text: &str) {
    // A reader that is gone is not worth failing for.
    let _ = writeln!(out, "{text}");
}

/// This machine.
struct SystemHost<'a> {
    config: &'a Config,
    client: &'a Client,
    local: bool,
}

impl<'a> SystemHost<'a> {
    fn new(config: &'a Config, client: &'a Client) -> Self {
        Self {
            config,
            client,
            local: autostart::is_local(config.server()),
        }
    }
}

/// The path with its symlinks followed, or as it is when that fails.
fn resolved(path: &Path) -> PathBuf {
    std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

/// `path` unless it is inside `dir`, which goes as a whole.
fn outside(path: PathBuf, dir: Option<&Path>) -> Option<PathBuf> {
    let inside = dir.is_some_and(|dir| resolved(&path).starts_with(resolved(dir)));
    (path.exists() && !inside).then_some(path)
}

fn env_path(name: &str) -> Option<PathBuf> {
    std::env::var_os(name)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

/// What `--purge` deletes on this machine: only what exists.
fn purge_paths() -> Purge {
    let config_is_default = env_path("NUDO_CONFIG").is_none();
    let config_file = config::path().filter(|file| {
        if config_is_default {
            file.parent().is_some_and(Path::is_dir)
        } else {
            file.is_file()
        }
    });
    Purge {
        config_file,
        config_is_default,
        themes: config::themes_dir().filter(|dir| dir.is_dir()),
        data: config::data_dir().filter(|dir| dir.is_dir()),
        state: config::state_dir().filter(|dir| dir.is_dir()),
    }
}

/// The paths the user chose that hold data: never deleted, only listed.
fn chosen() -> Vec<PathBuf> {
    let data = config::data_dir();
    let backup = env_path("NUDO_BACKUP_DIR").or_else(|| {
        let dir = config::load().ok()?.backup.dir?;
        Some(config::expand_tilde(&dir))
    });
    [backup, env_path("NUDO_DB"), env_path("NUDO_NUDOD")]
        .into_iter()
        .flatten()
        .filter_map(|path| outside(path, data.as_deref()))
        .collect()
}

impl Host for SystemHost<'_> {
    fn plan(&self, purge: bool) -> Plan {
        let home = config::home();
        let exe = install_channel::stable_exe().unwrap_or_else(|| PathBuf::from("nudo"));
        let cargo_env = env_path("CARGO_HOME");
        let cargo_home = cargo_env
            .clone()
            .or_else(|| Some(home.clone()?.join(".cargo")));
        let crates2 = cargo_home
            .as_ref()
            .and_then(|dir| std::fs::read_to_string(dir.join(".crates2.json")).ok());
        let receipt = |app: &str| install_channel::receipt_file(app).filter(|file| file.is_file());
        let installed = |path: PathBuf, app: &str| Installed {
            resolved: resolved(&path),
            path,
            receipt: receipt(app).is_some(),
            cargo_tracked: crates2
                .as_deref()
                .is_some_and(|text| install_channel::cargo_tracked(text, app)),
        };
        let nudod = exe.with_file_name(if cfg!(windows) { "nudod.exe" } else { "nudod" });
        let is_file = |path: &Path| path.is_file();
        let inputs = Inputs {
            os: Os::current(),
            nudod: nudod.is_file().then(|| installed(nudod.clone(), "nudod")),
            nudo: installed(exe.clone(), "nudo"),
            cargo_bin: cargo_home.map(|dir| resolved(&dir.join("bin"))),
            brew: find_brew(&exe, &is_file),
            cargo: find_cargo(&exe, cargo_env, home.clone(), &is_file),
            receipts: ["nudo", "nudod"].into_iter().filter_map(receipt).collect(),
            skill: skill::dir().filter(|dir| dir.is_dir()),
            purge: purge.then(purge_paths),
            chosen: chosen(),
            home,
        };
        plan::plan(&inputs)
    }

    fn skill_link(&self) -> Option<PathBuf> {
        let link = config::home()?.join(".claude").join("skills").join("nudo");
        let is_link = std::fs::symlink_metadata(&link)
            .ok()?
            .file_type()
            .is_symlink();
        let target = std::fs::canonicalize(skill::dir()?).ok()?;
        (is_link && std::fs::canonicalize(&link).ok()? == target).then_some(link)
    }

    fn kept(&self) -> Vec<PathBuf> {
        let config_dir = config::path().and_then(|file| Some(file.parent()?.to_path_buf()));
        let mut dirs: Vec<PathBuf> = [config_dir, config::data_dir(), config::state_dir()]
            .into_iter()
            .flatten()
            .filter(|dir| dir.is_dir())
            .collect();
        dirs.dedup();
        dirs
    }

    fn interactive(&self) -> bool {
        std::io::stdin().is_terminal()
    }

    fn confirm(&mut self, question: &str) -> Result<bool> {
        let mut stdout = std::io::stdout().lock();
        let _ = write!(stdout, "{question}");
        let _ = stdout.flush();
        let mut answer = String::new();
        std::io::stdin()
            .lock()
            .read_line(&mut answer)
            .map_err(|e| Error::Io(e.to_string()))?;
        Ok(matches!(answer.trim().to_lowercase().as_str(), "y" | "yes"))
    }

    fn unlink(&mut self, link: &Path) -> Result<()> {
        // A symlink to a folder is a file on Unix and a folder (or a junction) on Windows.
        std::fs::remove_file(link)
            .or_else(|_| std::fs::remove_dir(link))
            .map_err(|e| removal_error(link, &e))
    }

    fn stop_server(&mut self) -> Result<Server> {
        if !self.local {
            return Ok(Server::Remote);
        }
        Ok(match autostart::stop_local(self.config, self.client)? {
            Shutdown::Stopped => Server::Stopped,
            Shutdown::NotRunning => Server::NotRunning,
            Shutdown::Refused(_) => Server::Container,
        })
    }

    fn execute(&mut self, steps: &[Step], to_stderr: bool) -> Result<()> {
        steps
            .iter()
            .try_for_each(|step| execute_step(step, to_stderr))
    }

    fn defer(&mut self, deferred: &Deferred) -> Result<()> {
        windows::spawn(deferred).map_err(|e| {
            Error::Io(fl!(
                "cli-err-uninstall-defer",
                command = describe_deferred(deferred),
                reason = e.to_string()
            ))
        })
    }

    fn server_still_running(&self) -> bool {
        self.local && self.client.probe_health().is_ok()
    }

    fn server(&self) -> String {
        self.config.server().to_string()
    }
}

/// Runs one step; what is already gone is not an error.
fn execute_step(step: &Step, to_stderr: bool) -> Result<()> {
    let gone = |result: std::io::Result<()>, path: &Path| match result {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(removal_error(path, &e)),
        _ => Ok(()),
    };
    match step {
        // The upgrade's message says nudod was left alone, which is not so here.
        Step::Run(run) => {
            run::run_steps(std::slice::from_ref(run), to_stderr).map_err(|err| match err {
                Error::Child { exit, .. } => Error::Child {
                    exit,
                    message: fl!(
                        "cli-err-uninstall-step-failed",
                        command = run.describe(),
                        code = i32::from(exit)
                    ),
                },
                other => other,
            })
        }
        Step::RemoveFile(path) => gone(std::fs::remove_file(path), path),
        Step::RemoveDir(path) => gone(std::fs::remove_dir_all(path), path),
        Step::RemoveDirIfEmpty(path) => {
            let _ = std::fs::remove_dir(path);
            Ok(())
        }
    }
}

fn removal_error(path: &Path, e: &std::io::Error) -> Error {
    Error::Io(fl!(
        "cli-err-uninstall-remove",
        path = path.display().to_string(),
        reason = e.to_string()
    ))
}

#[cfg(test)]
mod tests;
