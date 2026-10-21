mod autostart;
mod cli;
mod client;
mod cloud;
mod commands;
mod config;
mod failure;
mod output;
mod settings;
mod tui;

use std::io::IsTerminal;
use std::process::ExitCode;

use chrono::Local;
use clap::Parser;
use serde_json::json;

use cli::{Cli, Command, LsArgs};
use client::Client;
use commands::Ctx;
use config::Config;
use failure::{Failure, Result};
use output::Style;

fn main() -> ExitCode {
    let cli = Cli::parse();
    let json = cli.json;
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            if json {
                let body =
                    json!({ "error": failure.message, "code": failure.code, "hint": failure.hint });
                eprintln!("{body}");
            } else {
                eprintln!("error: {}", failure.message);
                if let Some(hint) = failure.hint {
                    eprintln!("hint: {hint}");
                }
            }
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<()> {
    let config = Config::load().map_err(|e| Failure::new("config", e))?;
    let dir = match cli.dir {
        Some(dir) => dir,
        None => std::env::current_dir().map_err(|e| Failure::new("io", e.to_string()))?,
    };
    if cli.all && !matches!(cli.command, None | Some(Command::Tui { .. })) {
        return Err(Failure::new(
            "usage",
            "--all goes alone or with `tui`; for a listing use `nudo ls --all`",
        ));
    }
    let client = Client::new(&config);
    // Only commands that talk to the server start it; `stop` and `config` never do.
    let connect = || -> Result<Ctx<'_>> {
        autostart::ensure_server(&config, &client).map_err(|e| Failure::new("transport", e))?;
        Ok(Ctx {
            client: &client,
            json: cli.json,
            dir: dir.clone(),
            today: Local::now().date_naive(),
            style: Style::detect(),
            server_is_local: autostart::is_local(config.server()),
        })
    };

    match cli.command {
        Some(Command::Stop) => commands::stop(&config, &client, cli.json),
        Some(Command::Config { action }) => {
            commands::config::run(action, &config, &client, cli.json)
        }
        // In a terminal, no command opens the TUI; otherwise (pipes, scripts, --json) list.
        None if !cli.json && std::io::stdout().is_terminal() && std::io::stdin().is_terminal() => {
            connect()?.tui(&config, cli.all)
        }
        Some(Command::Tui { all }) => connect()?.tui(&config, all || cli.all),
        None if cli.all => connect()?.ls(&LsArgs {
            all: true,
            ..Default::default()
        }),
        None => {
            let ctx = connect()?;
            match ctx.ls(&LsArgs::default()) {
                Err(f) if f.code == "no_project" => ctx.ls(&LsArgs {
                    all: true,
                    ..Default::default()
                }),
                other => other,
            }
        }
        Some(Command::Init) => connect()?.init(),
        Some(Command::Add {
            title,
            due,
            notes,
            parent,
            inbox,
        }) => connect()?.add(title.join(" "), due, notes, parent, inbox),
        Some(Command::Ls(args)) => connect()?.ls(&args),
        Some(Command::Show { id }) => connect()?.show(&id),
        Some(Command::Done { ids, at }) => connect()?.complete(&ids, at),
        Some(Command::Undo { ids }) => connect()?.toggle(&ids, "uncomplete", None),
        Some(Command::Edit {
            id,
            title,
            due,
            no_due,
            notes,
        }) => connect()?.edit(&id, title, due, no_due, notes),
        Some(Command::Rm { ids }) => connect()?.rm(&ids),
        Some(Command::Projects) => connect()?.projects(),
        Some(Command::Search { query }) => connect()?.search(&query.join(" ")),
        Some(Command::Export) => connect()?.export(),
        Some(Command::Backup { status }) => connect()?.backup(status),
    }
}
