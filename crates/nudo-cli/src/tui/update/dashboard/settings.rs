//! The keys of the settings tab: `↑`/`↓` move between rows, and `←`/`→`,
//! `enter` and `space` change the focused one and save it at once. A row that is typed, the
//! server URL, the backups directory, the author and the backup numbers, opens an input on
//! `enter` instead. What is shown follows from the reload of the config file, not from the key.

use ratatui::crossterm::event::{KeyCode, KeyEvent};

use crate::tui::app::{App, Input, InputKind, Modal};
use crate::tui::shared::effect::Effect;
use crate::tui::shared::settings::Setting;

pub(super) fn key(app: &mut App, key: KeyEvent) -> Option<Effect> {
    match key.code {
        KeyCode::Up => app.move_setting(-1),
        KeyCode::Down => app.move_setting(1),
        KeyCode::Left => return change(app, -1),
        KeyCode::Enter if app.dashboard().setting().is_text() => return type_in(app),
        KeyCode::Right | KeyCode::Char(' ') | KeyCode::Enter => {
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
    if setting == Setting::Server {
        return switch_server(app);
    }
    if setting.is_text() {
        return None;
    }
    let value = app.dashboard().settings().stepped(setting, step)?;
    Some(Effect::SaveSetting {
        key: setting.key(),
        value,
    })
}

/// Goes from a local server to the remote one kept, or from a remote one to a local nudod,
/// keeping the remote one to come back to (ADR 0122).
fn switch_server(app: &mut App) -> Option<Effect> {
    let snapshot = app.dashboard().settings();
    if !snapshot.server_local {
        let remote = snapshot.server.value.clone();
        return Some(Effect::UseLocalServer { remote });
    }
    if snapshot.remote_server.is_empty() {
        app.set_status(fl!("tui-settings-server-no-remote"), true);
        return None;
    }
    let url = snapshot.remote_server.clone();
    Some(Effect::SaveServer { url })
}
