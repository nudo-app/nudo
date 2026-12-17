//! Keys while the project dashboard is open: the shell's (close, switch tab) and, for
//! anything else, those of the tab shown. The mouse reaches it only through `mouse::dashboard`: its close button, its tabs and, in the Factory tab, a click or a double click on a row.

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::tui::app::{App, DashboardTab};
use crate::tui::shared::effect::Effect;

pub(super) mod factory;
pub(super) mod labels;
mod settings;
mod stats;

/// A key for the dashboard. `esc`, `p` and `q` close it, `tab`, `⇧tab` and `1`-`4` switch
/// among its tabs, and any other goes to the tab shown. Showing the Stats tab with nothing to
/// show yet reloads.
pub(super) fn key(app: &mut App, key: KeyEvent) -> Option<Effect> {
    app.dismiss();
    let tab = app.dashboard().tab();
    match key.code {
        // `ctrl+p` opens the help elsewhere; it is not `p`, which closes the dashboard.
        KeyCode::Char('p') if key.modifiers.contains(KeyModifiers::CONTROL) => {}
        KeyCode::Esc | KeyCode::Char('p' | 'q') => {
            app.close_dashboard();
            return None;
        }
        KeyCode::Tab => app.set_dashboard_tab(tab.next(app.dashboard().tabs())),
        KeyCode::BackTab => app.set_dashboard_tab(tab.prev(app.dashboard().tabs())),
        KeyCode::Char(c @ '1'..='4') => {
            let place = usize::from(c as u8 - b'0');
            if let Some(tab) = DashboardTab::nth(app.dashboard().tabs(), place) {
                app.set_dashboard_tab(tab);
            }
        }
        _ => return in_tab(app, tab, key),
    }
    app.dashboard_needs_reload().then_some(Effect::Reload)
}

fn in_tab(app: &mut App, tab: DashboardTab, key: KeyEvent) -> Option<Effect> {
    match tab {
        DashboardTab::Labels => labels::key(app, key),
        DashboardTab::Stats => stats::key(app, key),
        DashboardTab::Factory => factory::key(app, key),
        DashboardTab::Settings => settings::key(app, key),
    }
}
