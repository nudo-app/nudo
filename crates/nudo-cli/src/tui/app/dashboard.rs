//! The project dashboard: a screen over the whole width that covers every panel, with a tab
//! per concern. It is a layer of [`App`] below the modals, not a [`super::Modal`], so that a
//! tab can open an input or a question over it (ADR 0084).

use std::time::{Duration, Instant};

use nudo_core::model::{ProjectId, StageId};
use ratatui::crossterm::event::{KeyCode, KeyEvent};

use super::App;
use crate::tui::shared::settings::{BackupValues, Setting, Snapshot};

pub mod factory;
pub use factory::FactoryStages;
mod stats;
pub use stats::{Stats, StatsState, heat, heat_cuts};

/// The tabs of the dashboard, in the order they show.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DashboardTab {
    #[default]
    Settings,
    Stats,
    Labels,
    Factory,
    About,
}

impl DashboardTab {
    /// Every tab, in order.
    pub const ALL: [Self; 5] = [
        Self::Settings,
        Self::Stats,
        Self::Labels,
        Self::Factory,
        Self::About,
    ];

    /// The name shown on the tab.
    pub fn title(self) -> String {
        match self {
            Self::Labels => fl!("tui-dashboard-tab-labels"),
            Self::Stats => fl!("tui-dashboard-tab-stats"),
            Self::Factory => fl!("tui-dashboard-tab-factory"),
            Self::Settings => fl!("tui-dashboard-tab-settings"),
            Self::About => fl!("tui-dashboard-tab-about"),
        }
    }

    /// Its place in [`Self::ALL`].
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|tab| *tab == self).unwrap_or(0)
    }

    /// The tab after this one, the first after the last.
    pub fn next(self) -> Self {
        Self::ALL[(self.index() + 1) % Self::ALL.len()]
    }

    /// The tab before this one, the last before the first.
    pub fn prev(self) -> Self {
        Self::ALL[(self.index() + Self::ALL.len() - 1) % Self::ALL.len()]
    }

    /// The tab at the 1-based place `n`, as typed on the keyboard.
    pub fn nth(n: usize) -> Option<Self> {
        n.checked_sub(1).and_then(|i| Self::ALL.get(i).copied())
    }

    /// Whether the key, with this tab shown, may write: on the Factory tab, those that send
    /// the stages (the template, blink, moving a stage). The others only open an input, a
    /// question or a popup, whose own keys write.
    pub fn key_may_write(self, key: KeyEvent) -> bool {
        self == Self::Factory && matches!(key.code, KeyCode::Char('i' | 'b' | 'J' | 'K'))
    }
}

/// The backup settings of a server that is not on this machine, which only it can change.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum ServerBackup {
    /// Not asked yet, or the server did not answer.
    #[default]
    Unknown,
    /// What `GET /backup` says.
    Known(BackupValues),
}

/// How long after the last save of a server setting the local nudod restarts, so that
/// several saves in a row restart it once (ADR 0093).
pub const SERVER_RESTART_DELAY: Duration = Duration::from_secs(1);

/// Whether the dashboard is open, on which project, and the tab it shows, which it keeps
/// while it is closed for the next time.
#[derive(Debug, Clone, Default)]
pub struct Dashboard {
    /// The project it was opened on; `None` while it is closed.
    open: Option<ProjectId>,
    tab: DashboardTab,
    /// What the settings tab shows, as the config says it now.
    settings: Snapshot,
    /// The row of the settings tab with the focus, in [`Setting::ALL`].
    setting: usize,
    /// What the stats tab shows.
    stats: StatsState,
    /// The stage of the Factory tab with the selection; the first row when it is none or the
    /// project has no such stage.
    stage: Option<StageId>,
    /// The backups folder of a remote server, for the settings tab.
    server_backup: ServerBackup,
    /// When the local nudod restarts to read the server settings saved since.
    restart_at: Option<Instant>,
}

impl Dashboard {
    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    /// The project it shows, while it is open.
    pub fn project(&self) -> Option<ProjectId> {
        self.open
    }

    pub fn tab(&self) -> DashboardTab {
        self.tab
    }

    /// What the settings tab shows.
    pub fn settings(&self) -> &Snapshot {
        &self.settings
    }

    /// What the stats tab shows.
    pub fn stats(&self) -> &StatsState {
        &self.stats
    }

    /// The backups folder of a remote server, as it last answered.
    pub fn server_backup(&self) -> &ServerBackup {
        &self.server_backup
    }

    /// The row of the settings tab with the focus.
    pub fn setting(&self) -> Setting {
        Setting::ALL[self.setting.min(Setting::ALL.len() - 1)]
    }
}

impl App {
    /// The project dashboard.
    pub fn dashboard(&self) -> &Dashboard {
        &self.dashboard
    }

    /// Opens the dashboard on the project the view targets, or the inbox when it targets
    /// none. Nothing else changes: closing it leaves everything as it was.
    pub(in crate::tui) fn open_dashboard(&mut self) {
        self.dashboard.open = self.dashboard_target();
    }

    /// The project the dashboard opens on from the current view: the view's project, else the
    /// home project, else the inbox. `None` when there is none, and then the header has no gear.
    pub(in crate::tui) fn dashboard_target(&self) -> Option<ProjectId> {
        self.target_project().or_else(|| self.inbox())
    }

    pub(in crate::tui) fn close_dashboard(&mut self) {
        self.dashboard.open = None;
    }

    pub(in crate::tui) fn set_dashboard_tab(&mut self, tab: DashboardTab) {
        self.dashboard.tab = tab;
    }

    /// Takes in what the config says now, which the settings tab shows.
    pub(in crate::tui) fn set_settings(&mut self, settings: Snapshot) {
        self.dashboard.settings = settings;
    }

    /// Takes in what the server answered for the stats tab.
    pub(in crate::tui) fn set_stats(&mut self, stats: StatsState) {
        self.dashboard.stats = stats;
    }

    /// The project whose stats the reload must bring: the one the dashboard shows, while it
    /// is open on the Stats tab.
    pub(in crate::tui) fn stats_project(&self) -> Option<ProjectId> {
        let open = self.dashboard.open?;
        (self.dashboard.tab == DashboardTab::Stats).then_some(open)
    }

    /// Whether the Stats tab is shown with nothing to show yet, so that a reload has to
    /// bring it: it was never loaded, or it is of another project.
    pub(in crate::tui) fn dashboard_needs_stats(&self) -> bool {
        let Some(project) = self.stats_project() else {
            return false;
        };
        match &self.dashboard.stats {
            StatsState::Loading => true,
            StatsState::Unsupported => false,
            StatsState::Ready(stats) => stats.project() != project,
        }
    }

    /// Takes in the backups folder a remote server answered for the settings tab.
    pub(in crate::tui) fn set_server_backup(&mut self, dir: ServerBackup) {
        self.dashboard.server_backup = dir;
    }

    /// Whether the reload must ask a remote server for its backups folder: the settings tab
    /// is shown and the server is not on this machine.
    pub(in crate::tui) fn wants_server_backup(&self) -> bool {
        self.dashboard.is_open()
            && self.dashboard.tab == DashboardTab::Settings
            && !self.chrome.server_is_local()
    }

    /// Whether that folder is wanted and never arrived, so a reload has to bring it.
    pub(in crate::tui) fn dashboard_needs_server_backup(&self) -> bool {
        self.wants_server_backup() && self.dashboard.server_backup == ServerBackup::Unknown
    }

    /// Whether the tab the dashboard shows needs a reload: for its stats, or for the
    /// backups folder of a remote server.
    pub(in crate::tui) fn dashboard_needs_reload(&self) -> bool {
        self.dashboard_needs_stats() || self.dashboard_needs_server_backup()
    }

    /// A server setting was saved: the local nudod restarts [`SERVER_RESTART_DELAY`] after the
    /// last of them.
    pub(in crate::tui) fn arm_server_restart(&mut self, now: Instant) {
        self.dashboard.restart_at = Some(now + SERVER_RESTART_DELAY);
    }

    /// How long until the restart is due, if one is waiting.
    pub(in crate::tui) fn server_restart_wait(&self, now: Instant) -> Option<Duration> {
        Some(self.dashboard.restart_at?.saturating_duration_since(now))
    }

    /// Whether to restart now; if so, the restart counts as asked for.
    pub(in crate::tui) fn server_restart_due(&mut self, now: Instant) -> bool {
        let due = self
            .server_restart_wait(now)
            .is_some_and(|left| left.is_zero());
        if due {
            self.dashboard.restart_at = None;
        }
        due
    }

    /// Moves the focus of the settings tab `by` rows, stopping at the first and the last.
    pub(in crate::tui) fn move_setting(&mut self, by: isize) {
        let last = Setting::ALL.len() - 1;
        self.dashboard.setting = self.dashboard.setting.saturating_add_signed(by).min(last);
    }

    /// Closes the dashboard when its project was deleted, here or from another client.
    pub(super) fn close_dashboard_if_gone(&mut self) {
        if self
            .dashboard
            .open
            .is_some_and(|id| !self.data.has_project(id))
        {
            self.close_dashboard();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::DashboardTab;

    #[test]
    fn tabs_cycle_and_wrap() {
        assert_eq!(DashboardTab::Settings.next(), DashboardTab::Stats);
        assert_eq!(DashboardTab::About.next(), DashboardTab::Settings);
        assert_eq!(DashboardTab::Settings.prev(), DashboardTab::About);
        assert_eq!(DashboardTab::Labels.prev(), DashboardTab::Stats);
    }

    #[test]
    fn tabs_are_numbered_from_one() {
        assert_eq!(DashboardTab::nth(1), Some(DashboardTab::Settings));
        assert_eq!(DashboardTab::nth(3), Some(DashboardTab::Labels));
        assert_eq!(DashboardTab::nth(5), Some(DashboardTab::About));
        assert_eq!(DashboardTab::nth(0), None);
        assert_eq!(DashboardTab::nth(6), None);
    }
}
