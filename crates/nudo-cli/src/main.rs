// First, so `fl!` is in scope in every module below.
#[macro_use]
mod i18n;
mod autostart;
mod cli;
mod client;
mod client_settings;
mod cloud;
mod commands;
mod config_file;
mod error;
mod failure;
mod output;
mod tui;
mod width;

use std::io::IsTerminal;
use std::process::ExitCode;

use chrono::Local;
use clap::Parser;
use nudo_core::text::escape_notes;

use cli::{Cli, Command, LsArgs};
use client::Client;
use client_settings::Config;
use commands::Ctx;
use error::Error;
use failure::Result;
use output::Style;

fn main() -> ExitCode {
    let cli = Cli::parse();
    let json = cli.json;
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            if json {
                eprintln!("{}", failure.to_json());
            } else {
                // Errors and hints may quote user text (a title, a name, a path). Hints may
                // span lines, so line breaks stay.
                let message = escape_notes(failure.text());
                eprintln!("{}", fl!("cli-error-line", message = message.as_ref()));
                if let Some(hint) = &failure.hint {
                    let hint = escape_notes(hint);
                    eprintln!("{}", fl!("cli-hint-line", hint = hint.as_ref()));
                }
            }
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<()> {
    let config = Config::load()?;
    // `--json` is for scripts: it never depends on the language.
    if !cli.json {
        i18n::init(config.lang());
    }
    let dir = match cli.dir {
        Some(dir) => dir,
        None => std::env::current_dir().map_err(|e| Error::Io(e.to_string()))?,
    };
    if cli.all && !matches!(cli.command, None | Some(Command::Tui { .. })) {
        return Err(Error::Usage(fl!("cli-usage-all-alone")).into());
    }
    let client = Client::new(&config);
    // Only commands that talk to the server start it, when their first request finds it
    // down; `stop` and `config` never do.
    let autostart_client = Client::new(&config).with_autostart(&config);
    let connect = || Ctx {
        client: &autostart_client,
        json: cli.json,
        dir: dir.clone(),
        today: Local::now().date_naive(),
        style: Style::detect(),
        server_is_local: autostart::is_local(config.server()),
    };

    match cli.command {
        Some(Command::Stop) => commands::stop(&config, &client, cli.json),
        Some(Command::Config { action }) => {
            commands::config::run(action, &config, &client, cli.json)
        }
        // In a terminal, no command opens the TUI; otherwise (pipes, scripts, --json) list.
        None if !cli.json && std::io::stdout().is_terminal() && std::io::stdin().is_terminal() => {
            connect().tui(&config, cli.all, cli.follow)
        }
        Some(Command::Tui { all, follow }) => {
            connect().tui(&config, all || cli.all, follow.or(cli.follow))
        }
        None if cli.all => connect().ls(&LsArgs {
            all: true,
            ..Default::default()
        }),
        None => {
            let ctx = connect();
            match ctx.ls(&LsArgs::default()) {
                Err(f) if f.code == "no_project" => ctx.ls(&LsArgs {
                    all: true,
                    ..Default::default()
                }),
                other => other,
            }
        }
        Some(Command::Init { new }) => connect().init(new),
        Some(Command::Link { project, from }) => connect().link(&project, from),
        Some(Command::Rename { name, project }) => {
            connect().rename(&name.join(" "), project.as_deref())
        }
        Some(Command::Add {
            title,
            due,
            notes,
            parent,
            inbox,
        }) => connect().add(title.join(" "), due, notes, parent, inbox),
        Some(Command::Ls(args)) => connect().ls(&args),
        Some(Command::Show { id }) => connect().show(&id),
        Some(Command::Done { ids, at }) => connect().complete(&ids, at),
        Some(Command::Undo { ids }) => connect().uncomplete(&ids),
        Some(Command::Edit {
            id,
            title,
            due,
            no_due,
            notes,
        }) => connect().edit(&id, title, due, no_due, notes),
        Some(Command::Rm { ids }) => connect().rm(&ids),
        Some(Command::Standup { projects }) => connect().standup(&projects),
        Some(Command::Projects { paths }) => connect().projects(paths),
        Some(Command::Search {
            query,
            here,
            open,
            done,
        }) => connect().search(&query.join(" "), here, open, done),
        Some(Command::Export) => connect().export(),
        Some(Command::Backup { status }) => connect().backup(status),
    }
}
