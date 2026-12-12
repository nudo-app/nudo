//! The keys of the settings tab: `↑`/`↓` move between rows, and `←`/`→`,
//! `enter` and `space` change the focused one and save it at once. A row that is typed, the
//! server URL, the backups directory, the author and the backup numbers, opens an input on
//! `enter` instead. What is shown follows from the reload of the config file, not from the key.

use ratatui::crossterm::event::{KeyCode, KeyEvent};

use crate::tui::app::{App, Input, InputKind, Modal};
use crate::tui::components::confirm::Confirm;
use crate::tui::components::picker::{Destination, Picker, Purpose};
use crate::tui::shared::effect::Effect;
use crate::tui::shared::settings::Setting;

pub(super) fn key(app: &mut App, key: KeyEvent) -> Option<Effect> {
    match key.code {
        KeyCode::Up => app.move_setting(-1),
        KeyCode::Down => app.move_setting(1),
        KeyCode::Left => return change(app, -1),
        KeyCode::Char('d') | KeyCode::Delete | KeyCode::Backspace
            if app.dashboard().setting() == Setting::Server =>
        {
            return remove_server(app);
        }
        KeyCode::Enter if app.dashboard().setting().is_text() => return type_in(app),
        KeyCode::Enter if app.dashboard().setting() == Setting::Theme => return pick_theme(app),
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

/// Opens the list of themes on the one in use, which previews each as the selection moves
/// (ADR 0134), or says why the theme can't be changed.
fn pick_theme(app: &mut App) -> Option<Effect> {
    if let Some(why) = blocked(app) {
        app.set_status(why, true);
        return None;
    }
    let snapshot = app.dashboard().settings();
    let targets = (snapshot.themes.iter().enumerate())
        .map(|(at, theme)| (Destination::Theme(at), theme.label()))
        .collect();
    let current = (snapshot.themes.iter())
        .position(|theme| theme.name == snapshot.theme.value)
        .map(Destination::Theme);
    let mut picker = Picker::new(Purpose::Theme, targets).with_note(fl!("tui-picker-theme-note"));
    if let Some(current) = current {
        picker.select(current);
    }
    app.open(Modal::Pick(picker));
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
        return switch_server(app, step);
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

/// Goes to the Local server or to the remote one `step` places from the cursor of the row,
/// wrapping around (ADR 0124). The cursor moves at once, and stays on a remote that is
/// refused, so that the next arrow skips it or `d` removes it.
fn switch_server(app: &mut App, step: isize) -> Option<Effect> {
    let snapshot = app.dashboard().settings();
    if snapshot.remotes.is_empty() {
        app.set_status(fl!("tui-settings-server-no-remote"), true);
        return None;
    }
    let places = isize::try_from(snapshot.remotes.len() + 1).ok()?;
    let at = isize::try_from(app.dashboard().server_place()).ok()?;
    let target = usize::try_from((at + step).rem_euclid(places)).ok()?;
    let Some(remote) = target.checked_sub(1).map(|i| &snapshot.remotes[i]) else {
        app.set_server_cursor(None);
        return Some(Effect::UseLocalServer);
    };
    let url = remote.url.clone();
    app.set_server_cursor(Some(url.clone()));
    Some(Effect::SwitchServer { url })
}

/// Asks before removing the remote server under the cursor of the row from this device, or
/// says that Local cannot be removed.
fn remove_server(app: &mut App) -> Option<Effect> {
    if let Some(why) = blocked(app) {
        app.set_status(why, true);
        return None;
    }
    let Some(remote) = app.dashboard().server_under_cursor() else {
        app.set_status(fl!("tui-settings-server-local-not-removable"), true);
        return None;
    };
    let url = remote.url.clone();
    let gone = Effect::RemoveRemote { url: url.clone() };
    let question = Confirm::new(
        url,
        |url| fl!("tui-settings-server-remove-question", url = url),
        gone,
    );
    app.open(Modal::Confirm(question));
    None
}
