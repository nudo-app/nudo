// First, so `fl!` is in scope in every module below.
#[macro_use]
mod i18n;
mod author;
mod autostart;
mod cli;
mod client;
mod client_settings;
mod cloud;
mod commands;
mod config_file;
mod error;
mod events;
mod install_channel;
#[cfg(test)]
mod json_compat;
mod latest_release;
mod marks;
mod output;
mod qr;
mod report;
mod skill;
mod terminal_colours;
mod terminal_font;
mod theme;
mod tui;
mod uninstall;
mod upgrade;
mod width;

use std::io::{self, IsTerminal, Write};
use std::process::ExitCode;

use chrono::Local;
use clap::Parser;

use cli::{Cli, Command, LsArgs, TuiArgs};
use client::Client;
use client_settings::Config;
use commands::Ctx;
use error::{Error, Result};
use output::Style;
use report::Report;

fn main() -> ExitCode {
    // Leaves this build's skill on disk for the agents; it never reports a failure.
    let _ = skill::ensure_installed();
    // Windows leaves the executable an upgrade renamed; nothing else does.
    upgrade::windows::cleanup_at_startup();
    let cli = Cli::parse();
    let json = cli.json;
    match run(&cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            // The report consumes the error, so read the code first.
            let code = err.exit_code();
            // A report that cannot be written must not change the exit code.
            // The config may be what failed, so the style takes its theme only if it loads.
            let config = if json { None } else { Config::load().ok() };
            let style = Style::detect_stderr(config.as_ref(), json);
            let text = Report::from(err).render(json, &style);
            let _ = writeln!(io::stderr().lock(), "{text}");
            ExitCode::from(code)
        }
    }
}

fn run(cli: &Cli) -> Result<()> {
    // `--json` is for scripts: it never depends on the language. Until the file's `lang`
    // is known, errors in loading it use the environment's.
    if !cli.json {
        i18n::init(None);
    }
    let config = match Config::load() {
        Ok(config) => config,
        // `nudo config` is how a setting that does not load gets fixed.
        Err(err) => match &cli.command {
            Some(Command::Config(args)) => {
                return commands::config::run_unloaded(args, err, cli.json);
            }
            _ => return Err(err),
        },
    };
    if !cli.json && config.lang().is_some() {
        i18n::init(config.lang());
    }
    let dir = match &cli.dir {
        Some(dir) => dir.clone(),
        None => current_dir()?,
    };
    if cli.all && !matches!(cli.command, None | Some(Command::Tui(_))) {
        return Err(Error::Usage(fl!("cli-usage-all-alone")));
    }
    let client = Client::new(&config);
    // Only commands that talk to the server start it, when their first request finds it
    // down; `stop`, `config` and `theme` never do.
    let autostart_client = Client::new(&config).with_autostart(&config);
    let ctx = Ctx {
        client: &autostart_client,
        json: cli.json,
        dir,
        today: Local::now().date_naive(),
        style: if matches!(cli.command, None | Some(Command::Tui(_))) {
            Style::detect_without_asking(&config, cli.json)
        } else {
            Style::detect(&config, cli.json)
        },
        server_is_local: autostart::is_local(config.server()),
    };
    dispatch(cli, &config, &client, &ctx)
}

/// The directory the command runs in. A directory deleted under the shell is the usual
/// way to fail, so it gets its own text.
fn current_dir() -> Result<std::path::PathBuf> {
    std::env::current_dir().map_err(|e| {
        Error::Io(if e.kind() == io::ErrorKind::NotFound {
            fl!("cli-err-current-dir-gone")
        } else {
            fl!("cli-err-current-dir", reason = e.to_string())
        })
    })
}

/// Runs the command `cli` names, or the one nudo runs without any. `stop` and `config`
/// get `client`, which never starts a server, and `theme` and `skill` need none; `login` builds its
/// own, without a token; the others go through `ctx`.
fn dispatch(cli: &Cli, config: &Config, client: &Client, ctx: &Ctx) -> Result<()> {
    // `nudo -a` and `nudo --follow FILE` are for the TUI too.
    let tui = |args: &TuiArgs| {
        let all = args.all || cli.all;
        let follow = args.follow.clone().or_else(|| cli.follow.clone());
        ctx.tui(config, &TuiArgs { all, follow })
    };
    let every_project = LsArgs {
        all: true,
        ..Default::default()
    };
    match &cli.command {
        Some(Command::Stop) => commands::stop(config, client, cli.json, &ctx.style),
        Some(Command::Config(args)) => commands::config::run(args, config, client, cli.json),
        Some(Command::Theme(args)) => commands::theme::run(args, config, cli.json),
        Some(Command::Skill(args)) => commands::skill::run(args, cli.json),
        Some(Command::Upgrade(args)) => {
            commands::upgrade::run(args, config, client, cli.json, &ctx.style)
        }
        Some(Command::Uninstall(args)) => commands::uninstall::run(args, config, client, cli.json),
        Some(Command::Login(args)) => commands::login::run(args, config, cli.json, &ctx.style),
        // In a terminal, no command opens the TUI; otherwise (pipes, scripts, --json) list.
        None if !cli.json && std::io::stdout().is_terminal() && std::io::stdin().is_terminal() => {
            tui(&TuiArgs::default())
        }
        Some(Command::Tui(args)) => tui(args),
        None if cli.all => ctx.ls(&every_project),
        None => match ctx.ls(&LsArgs::default()) {
            Err(err) if err.code() == "no_project" => ctx.ls(&every_project),
            other => other,
        },
        Some(Command::Init(args)) => ctx.init(args),
        Some(Command::Link(args)) => ctx.link(args),
        Some(Command::Rename(args)) => ctx.rename(args),
        Some(Command::Add(args)) => ctx.add(args),
        Some(Command::Ls(args)) => ctx.ls(args),
        Some(Command::Show(args)) => ctx.show(args),
        Some(Command::Done(args)) => ctx.complete(args),
        Some(Command::Undo(args)) => ctx.uncomplete(args),
        Some(Command::Edit(args)) => ctx.edit(args, config.author()),
        Some(Command::Reorder(args)) => ctx.reorder(args),
        Some(Command::Rm(args)) => ctx.rm(args),
        Some(Command::Standup(args)) => ctx.standup(args),
        Some(Command::Projects(args)) => ctx.projects(args),
        Some(Command::Labels(args)) => ctx.labels(args),
        Some(Command::Stage(args)) => ctx.stage(args),
        Some(Command::Search(args)) => ctx.search(args),
        Some(Command::Export) => ctx.export(),
        Some(Command::Backup(args)) => ctx.backup(args),
        Some(Command::Comment(args)) => ctx.comment(args, config),
        Some(Command::Notes(args)) => ctx.notes(args, config),
        Some(Command::Remote(args)) => ctx.remote(args),
        Some(Command::Dep(args)) => ctx.dep(args),
        Some(Command::Device(args)) => ctx.device(args),
        Some(Command::User(args)) => ctx.user(args),
        Some(Command::Project(args)) => ctx.project(args),
        Some(Command::Watch(args)) => ctx.watch(args, config),
    }
}
