//! Keys while the project dashboard is open: the shell's (close, switch tab) and, for
//! anything else, those of the tab shown. The mouse does not reach it (see `update::on_mouse`).

use ratatui::crossterm::event::{KeyCode, KeyEvent};

use crate::tui::app::{App, DashboardTab};
use crate::tui::shared::effect::Effect;

mod about;
mod factory;
mod labels;
mod settings;
mod stats;

/// A key for the dashboard. `esc`, `p` and `q` close it, `tab`, `⇧tab` and `1`-`5` switch
/// tabs, and any other goes to the tab shown. Showing the Stats tab with nothing to show yet,
/// or the Settings tab of a remote server whose backups folder is not known, reloads.
pub(super) fn key(app: &mut App, key: KeyEvent) -> Option<Effect> {
    app.dismiss();
    let tab = app.dashboard().tab();
    match key.code {
        KeyCode::Esc | KeyCode::Char('p' | 'q') => {
            app.close_dashboard();
            return None;
        }
        KeyCode::Tab => app.set_dashboard_tab(tab.next()),
        KeyCode::BackTab => app.set_dashboard_tab(tab.prev()),
        KeyCode::Char(c @ '1'..='5') => {
            let place = usize::from(c as u8 - b'0');
            if let Some(tab) = DashboardTab::nth(place) {
                app.set_dashboard_tab(tab);
            }
        }
        _ => return in_tab(app, tab, key),
    }
    (app.dashboard_needs_stats() || app.dashboard_needs_server_backup_dir())
        .then_some(Effect::Reload)
}

fn in_tab(app: &mut App, tab: DashboardTab, key: KeyEvent) -> Option<Effect> {
    match tab {
        DashboardTab::Labels => labels::key(app, key),
        DashboardTab::Stats => stats::key(app, key),
        DashboardTab::Factory => factory::key(app, key),
        DashboardTab::Settings => settings::key(app, key),
        DashboardTab::About => about::key(app, key),
    }
}
