//! The keys of the settings tab: `↑`/`↓` (`k`/`j`) move between rows, and `←`/`→` (`h`/`l`),
//! `enter` and `space` change the focused one and save it at once. What is shown follows
//! from the reload of the config file, not from the key.

use ratatui::crossterm::event::{KeyCode, KeyEvent};

use crate::tui::app::App;
use crate::tui::shared::effect::Effect;

pub(super) fn key(app: &mut App, key: KeyEvent) -> Option<Effect> {
    match key.code {
        KeyCode::Up | KeyCode::Char('k') => app.move_setting(-1),
        KeyCode::Down | KeyCode::Char('j') => app.move_setting(1),
        KeyCode::Left | KeyCode::Char('h') => return change(app, -1),
        KeyCode::Right | KeyCode::Char('l' | ' ') | KeyCode::Enter => {
            return change(app, 1);
        }
        _ => {}
    }
    None
}

/// Saves the value `step` places from the focused row's, or says why it can't be changed.
fn change(app: &mut App, step: isize) -> Option<Effect> {
    let setting = app.dashboard().setting();
    let snapshot = app.dashboard().settings();
    if !snapshot.editable {
        app.set_status(fl!("tui-settings-no-config"), true);
        return None;
    }
    if !snapshot.is_editable(setting) {
        app.set_status(fl!("tui-settings-fixed-status", var = setting.env()), true);
        return None;
    }
    let value = snapshot.stepped(setting, step)?;
    Some(Effect::SaveSetting {
        key: setting.key(),
        value,
    })
}
