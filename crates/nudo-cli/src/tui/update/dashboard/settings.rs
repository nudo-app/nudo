//! The keys of the settings tab: `↑`/`↓` (`k`/`j`) move between rows, and `←`/`→` (`h`/`l`),
//! `enter` and `space` change the focused one and save it at once. A row that is typed, the
//! server URL, the backups directory, the author and the backup numbers, opens an input on
//! `enter` instead. What is shown follows from the reload of the config file, not from the key.

use ratatui::crossterm::event::{KeyCode, KeyEvent};

use crate::tui::app::{App, Input, InputKind, Modal};
use crate::tui::shared::effect::Effect;
use crate::tui::shared::settings::Setting;

pub(super) fn key(app: &mut App, key: KeyEvent) -> Option<Effect> {
    match key.code {
        KeyCode::Up | KeyCode::Char('k') => app.move_setting(-1),
        KeyCode::Down | KeyCode::Char('j') => app.move_setting(1),
        KeyCode::Left | KeyCode::Char('h') => return change(app, -1),
        KeyCode::Enter if app.dashboard().setting().is_text() => return type_in(app),
        KeyCode::Right | KeyCode::Char('l' | ' ') | KeyCode::Enter => {
            return change(app, 1);
        }
        _ => {}
    }
    None
}

/// Opens the input of the focused row, with its value, or says why it can't be changed.
fn type_in(app: &mut App) -> Option<Effect> {
    if let Some(why) = blocked(app) {
        app.set_status(why, true);
        return None;
    }
    let value = app
        .dashboard()
        .settings()
        .entry(app.dashboard().setting())
        .value
        .clone();
    let kind = match app.dashboard().setting() {
        Setting::BackupDir => InputKind::BackupDir,
        Setting::Author => InputKind::Author,
        setting if setting.is_number() => InputKind::BackupNumber(setting),
        _ => InputKind::ServerUrl,
    };
    app.open(Modal::Input(Input::new(kind, &value)));
    None
}

/// Why the focused row can't be changed, if it can't.
fn blocked(app: &App) -> Option<String> {
    let setting = app.dashboard().setting();
    let snapshot = app.dashboard().settings();
    if !snapshot.editable {
        Some(fl!("tui-settings-no-config"))
    } else if setting.is_server() && !app.chrome().server_is_local() {
        Some(fl!("tui-settings-backup-remote"))
    } else if !snapshot.is_editable(setting) {
        Some(fl!("tui-settings-fixed-status", var = setting.env()))
    } else {
        None
    }
}

/// Saves the value `step` places from the focused row's, or says why it can't be changed.
fn change(app: &mut App, step: isize) -> Option<Effect> {
    if let Some(why) = blocked(app) {
        app.set_status(why, true);
        return None;
    }
    let setting = app.dashboard().setting();
    if setting.is_text() {
        return None;
    }
    let value = app.dashboard().settings().stepped(setting, step)?;
    Some(Effect::SaveSetting {
        key: setting.key(),
        value,
    })
}
