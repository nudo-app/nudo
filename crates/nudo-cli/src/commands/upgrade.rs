//! `nudo upgrade` (ADR 0167): updates `nudo` and `nudod` through the channel that installed
//! them and leaves the new `nudod` running.
//!
//! Not a `Ctx` method: updating must never auto-start a server first. The command talks to
//! the machine through a [`Host`], so that the order of what it does (ask, run, restart)
//! is tested without installing anything.

use std::io::{BufRead, IsTerminal, Write};
use std::path::PathBuf;

use serde::Serialize;

use crate::autostart;
use crate::cli::UpgradeArgs;
use crate::client::Client;
use crate::client_settings::Config;
use crate::error::{Error, Result};
use crate::install_channel::{self, Channel, Os};
use crate::latest_release::{self, clean, is_newer, shown};
use crate::output::{self, JsonLayout, JsonOutput, Style};
use crate::upgrade::plan::{self, Inputs, Step};
use crate::upgrade::run::{self, Restart};
use crate::upgrade::windows;

/// How a run ended, for the exit code: `--check` says with 1 that there is something to
/// update.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Done {
    Finished,
    UpdateAvailable,
}

/// `nudo upgrade --check --json`: what is installed, what is out and what would run.
#[derive(Serialize, Debug, PartialEq, Eq)]
pub(crate) struct Checked {
    pub(crate) channel: &'static str,
    pub(crate) current: String,
    pub(crate) latest: String,
    /// The commands that would run, in order; empty when the channel is not known.
    pub(crate) steps: Vec<String>,
    pub(crate) update_available: bool,
}

impl JsonOutput for Checked {
    const LAYOUT: JsonLayout = JsonLayout::CompactSorted;
}

/// `nudo upgrade --json`: what was done.
#[derive(Serialize, Debug, PartialEq, Eq)]
pub(crate) struct Outcome {
    pub(crate) channel: &'static str,
    pub(crate) from: String,
    /// What happened to the server: `restarted`, `not_running`, `restart_yourself` or
    /// `remote`; absent when there was nothing to update.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) server: Option<&'static str>,
    /// The version of the server that was started again.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) server_version: Option<String>,
    pub(crate) to: String,
    pub(crate) upgraded: bool,
}

impl JsonOutput for Outcome {
    const LAYOUT: JsonLayout = JsonLayout::CompactSorted;
}

/// What `nudo upgrade` needs from the machine.
pub(crate) trait Host {
    fn channel(&self) -> Channel;
    /// The latest release, `X.Y.Z`; `None` when it could not be found out.
    fn latest(&self) -> Option<String>;
    /// The steps that update this installation; `None` when its channel is not known.
    fn plan(&self) -> Option<Vec<Step>>;
    /// Whether there is a person to answer a question.
    fn interactive(&self) -> bool;
    fn confirm(&mut self, question: &str) -> Result<bool>;
    /// What has to be done before the first step (on Windows, making room for the new
    /// executable).
    fn prepare(&mut self) -> Result<()>;
    fn execute(&mut self, steps: &[Step], to_stderr: bool) -> Result<()>;
    /// Undoes [`Host::prepare`] after a step failed.
    fn rollback(&mut self);
    fn restart(&mut self) -> Result<Restart>;
    /// The address of the server, for the notice that it runs elsewhere.
    fn server(&self) -> String;
}

pub(crate) fn run(
    args: &UpgradeArgs,
    config: &Config,
    client: &Client,
    json: bool,
    style: &Style,
) -> Result<()> {
    let mut host = SystemHost::new(config, client);
    let done = run_with(args, json, style, &mut host, &mut std::io::stdout().lock())?;
    if done == Done::UpdateAvailable {
        // Not an error: there is nothing to report, only a code for a script to test.
        std::process::exit(1);
    }
    Ok(())
}

/// The command, against `host`. What a person reads goes to `out`; with `json` only the
/// one JSON answer does.
pub(crate) fn run_with(
    args: &UpgradeArgs,
    json: bool,
    style: &Style,
    host: &mut impl Host,
    out: &mut impl Write,
) -> Result<Done> {
    let current = nudo_core::VERSION;
    let latest = host
        .latest()
        .ok_or_else(|| Error::Transport(fl!("cli-err-upgrade-no-latest")))?;
    let newer = is_newer(&latest, current);
    let channel = channel_name(host.channel());
    let steps = host.plan();
    if args.check {
        return check(
            newer,
            channel,
            &latest,
            steps.as_deref(),
            (json, style),
            out,
        );
    }
    if !newer {
        let text = style.confirm(&fl!("cli-upgrade-up-to-date", current = shown(current)));
        let upgraded = Outcome::unchanged(channel, current, &latest);
        output::emit_to(out, json, &upgraded, || text)?;
        return Ok(Done::Finished);
    }
    let steps = steps.ok_or_else(|| Error::Refused {
        code: "upgrade_unsupported",
        message: fl!("cli-err-upgrade-unknown-channel"),
    })?;
    if !(args.yes || json || agreed(host, current, &latest, channel, &steps)?) {
        say(out, &fl!("cli-upgrade-cancelled"));
        return Ok(Done::Finished);
    }
    update(host, &steps, json)?;
    let restart = host.restart()?;
    let summary = Outcome::new(channel, current, &latest, &restart);
    output::emit_to(out, json, &summary, || {
        style.confirm(&summary_text(&latest, &restart, host))
    })?;
    Ok(Done::Finished)
}

/// `--check`: installs nothing, and says with the result whether there is news.
fn check(
    newer: bool,
    channel: &'static str,
    latest: &str,
    steps: Option<&[Step]>,
    (json, style): (bool, &Style),
    out: &mut impl Write,
) -> Result<Done> {
    let checked = Checked {
        channel,
        current: shown(nudo_core::VERSION),
        latest: shown(latest),
        steps: steps
            .unwrap_or_default()
            .iter()
            .map(Step::describe)
            .collect(),
        update_available: newer,
    };
    output::emit_to(out, json, &checked, || check_text(&checked, style))?;
    Ok(if newer {
        Done::UpdateAvailable
    } else {
        Done::Finished
    })
}

fn check_text(checked: &Checked, style: &Style) -> String {
    if !checked.update_available {
        let text = fl!("cli-upgrade-up-to-date", current = checked.current.as_str());
        return style.confirm(&text);
    }
    let mut text = fl!(
        "cli-upgrade-check-available",
        current = checked.current.as_str(),
        latest = checked.latest.as_str(),
        channel = checked.channel
    );
    text = style.update_available(&text);
    if checked.steps.is_empty() {
        text.push('\n');
        text.push_str(&fl!("cli-err-upgrade-unknown-channel"));
    }
    for step in &checked.steps {
        text.push_str(&format!("\n  {step}"));
    }
    text
}

/// Asks before installing, in a terminal. Without one there is nobody to answer, and
/// installing on a guess is worse than asking for `-y`.
fn agreed(
    host: &mut impl Host,
    current: &str,
    latest: &str,
    channel: &'static str,
    steps: &[Step],
) -> Result<bool> {
    if !host.interactive() {
        return Err(Error::Usage(fl!("cli-err-upgrade-needs-yes")));
    }
    let mut question = fl!(
        "cli-upgrade-confirm",
        current = shown(current),
        latest = shown(latest),
        channel = channel
    );
    for step in steps {
        question.push_str(&format!("\n  {}", step.describe()));
    }
    question.push_str(&format!("\n{} ", fl!("cli-upgrade-prompt")));
    host.confirm(&question)
}

/// Makes room, runs the steps and, if one fails, puts things back.
fn update(host: &mut impl Host, steps: &[Step], json: bool) -> Result<()> {
    host.prepare()?;
    let result = host.execute(steps, json);
    if result.is_err() {
        host.rollback();
    }
    result
}

fn summary_text(latest: &str, restart: &Restart, host: &impl Host) -> String {
    let nudo = shown(latest);
    match restart {
        Restart::Restarted { version } if clean(version) == clean(latest) => {
            fl!("cli-upgrade-done", nudo = nudo, nudod = shown(version))
        }
        Restart::Restarted { version } => fl!(
            "cli-upgrade-done-stale-server",
            nudo = nudo,
            nudod = shown(version)
        ),
        Restart::NotRunning => fl!("cli-upgrade-done-not-running", nudo = nudo),
        Restart::Manual => fl!("cli-upgrade-done-restart-yourself", nudo = nudo),
        Restart::Remote => fl!(
            "cli-upgrade-done-remote",
            nudo = nudo,
            server = host.server()
        ),
    }
}

impl Outcome {
    fn unchanged(channel: &'static str, current: &str, latest: &str) -> Self {
        Self {
            channel,
            from: shown(current),
            server: None,
            server_version: None,
            to: shown(latest),
            upgraded: false,
        }
    }

    fn new(channel: &'static str, current: &str, latest: &str, restart: &Restart) -> Self {
        let (server, server_version) = match restart {
            Restart::Remote => ("remote", None),
            Restart::NotRunning => ("not_running", None),
            Restart::Manual => ("restart_yourself", None),
            Restart::Restarted { version } => ("restarted", Some(shown(version))),
        };
        Self {
            server: Some(server),
            server_version,
            upgraded: true,
            ..Self::unchanged(channel, current, latest)
        }
    }
}

fn say(out: &mut impl Write, text: &str) {
    // A reader that is gone is not worth failing for.
    let _ = writeln!(out, "{text}");
}

/// The name of a channel, in `--json` and in the text.
fn channel_name(channel: Channel) -> &'static str {
    match channel {
        Channel::Homebrew => "homebrew",
        Channel::Crates => "crates",
        Channel::DistInstaller => "installer",
        Channel::Unknown => "unknown",
    }
}

/// This machine.
struct SystemHost<'a> {
    config: &'a Config,
    client: &'a Client,
    local: bool,
    exe: PathBuf,
    /// The executable that was renamed out of the way, and what it was called.
    retired: Option<(PathBuf, PathBuf)>,
    /// Whether the server was stopped to make room, so it has to be started again.
    stopped: bool,
}

impl<'a> SystemHost<'a> {
    fn new(config: &'a Config, client: &'a Client) -> Self {
        Self {
            config,
            client,
            local: autostart::is_local(config.server()),
            exe: install_channel::stable_exe().unwrap_or_else(|| PathBuf::from("nudo")),
            retired: None,
            stopped: false,
        }
    }
}

impl Host for SystemHost<'_> {
    fn channel(&self) -> Channel {
        install_channel::detect()
    }

    fn latest(&self) -> Option<String> {
        latest_release::fetch_latest()
    }

    fn plan(&self) -> Option<Vec<Step>> {
        let is_file = |path: &std::path::Path| path.is_file();
        let inputs = Inputs {
            channel: self.channel(),
            os: Os::current(),
            nudod: install_channel::nudod_installed(),
            brew: plan::find_brew(&self.exe, &is_file),
            cargo: plan::find_cargo(
                &self.exe,
                std::env::var_os("CARGO_HOME").map(PathBuf::from),
                nudo_core::config::home(),
                &is_file,
            ),
            download_base: plan::DOWNLOAD_BASE,
            nudo_receipt: install_channel::receipt("nudo"),
            nudod_receipt: install_channel::receipt("nudod"),
        };
        plan::plan(&inputs)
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

    /// Windows cannot replace a running executable, nor one that `nudod` has open: the
    /// server stops, and `nudo.exe` is renamed so the installer finds the name free.
    fn prepare(&mut self) -> Result<()> {
        if !cfg!(windows) {
            return Ok(());
        }
        if self.local {
            self.stopped = autostart::stop_server(self.config, self.client)?;
        }
        let old = windows::retire(&self.exe, std::process::id()).map_err(|e| {
            Error::Io(fl!(
                "cli-err-upgrade-rename",
                path = self.exe.display().to_string(),
                reason = e.to_string()
            ))
        })?;
        self.retired = Some((self.exe.clone(), old));
        Ok(())
    }

    fn execute(&mut self, steps: &[Step], to_stderr: bool) -> Result<()> {
        run::run_steps(steps, to_stderr)
    }

    fn rollback(&mut self) {
        if let Some((exe, old)) = self.retired.take() {
            windows::restore(&exe, &old);
        }
        if self.stopped {
            // Best effort: whatever is installed starts again.
            let _ = autostart::ensure_server(self.config, self.client);
        }
    }

    fn restart(&mut self) -> Result<Restart> {
        if !self.local {
            return Ok(Restart::Remote);
        }
        let applied = if self.stopped {
            autostart::start_stopped(self.config, self.client)?
        } else {
            autostart::restart_local(self.config, self.client)?
        };
        run::restarted(applied, || self.client.health())
    }

    fn server(&self) -> String {
        self.config.server().to_string()
    }
}

#[cfg(test)]
mod tests;
