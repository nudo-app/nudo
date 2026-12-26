//! The dashboard: a screen over the whole width that covers every panel, with a tab per
//! concern, of a project or of every project at once. It is a layer of [`App`] below the modals, not a [`super::Modal`], so that a
//! tab can open an input or a question over it.

use std::time::{Duration, Instant};

use nudo_core::model::{LabelId, LabelSummary, ProjectId, StageId, short_id};
use ratatui::crossterm::event::{KeyCode, KeyEvent};

use super::{App, Modal, View, tree};
use crate::tui::components::picker::Destination;
use crate::tui::shared::settings::{RemoteRow, Setting, Snapshot, ThemeChoice};

pub mod factory;
pub use factory::FactoryStages;
mod labels;
pub use labels::LabelsState;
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
}

impl DashboardTab {
    /// Every tab, in order: those of a project's dashboard.
    pub const ALL: [Self; 4] = [Self::Settings, Self::Stats, Self::Labels, Self::Factory];

    /// The tabs of the dashboard of every project: those that are not of one project.
    pub const GLOBAL: [Self; 2] = [Self::Settings, Self::Stats];

    /// The tabs a dashboard of `scope` shows, in order.
    pub fn of(scope: DashboardScope) -> &'static [Self] {
        match scope {
            DashboardScope::Project(_) => &Self::ALL,
            DashboardScope::All => &Self::GLOBAL,
        }
    }

    /// The name shown on the tab.
    pub fn title(self) -> String {
        match self {
            Self::Labels => fl!("tui-dashboard-tab-labels"),
            Self::Stats => fl!("tui-dashboard-tab-stats"),
            Self::Factory => fl!("tui-dashboard-tab-factory"),
            Self::Settings => fl!("tui-dashboard-tab-settings"),
        }
    }

    /// Its place in `tabs`, the first when it is not among them.
    pub fn index(self, tabs: &[Self]) -> usize {
        tabs.iter().position(|tab| *tab == self).unwrap_or(0)
    }

    /// The tab after this one in `tabs`, the first after the last.
    pub fn next(self, tabs: &[Self]) -> Self {
        tabs[(self.index(tabs) + 1) % tabs.len()]
    }

    /// The tab before this one in `tabs`, the last before the first.
    pub fn prev(self, tabs: &[Self]) -> Self {
        tabs[(self.index(tabs) + tabs.len() - 1) % tabs.len()]
    }

    /// The tab at the 1-based place `n` of `tabs`, as typed on the keyboard.
    pub fn nth(tabs: &[Self], n: usize) -> Option<Self> {
        n.checked_sub(1).and_then(|i| tabs.get(i).copied())
    }

    /// Whether the key, with this tab shown, may write: on the Factory tab, those that send
    /// the stages (the template, blink, moving a stage); on the Settings tab, those that
    /// change a row (`←`, `→`, `space`, `enter`). The others only open an input, a question
    /// or a popup, whose own keys write.
    pub fn key_may_write(self, key: KeyEvent) -> bool {
        match self {
            Self::Factory => matches!(key.code, KeyCode::Char('i' | 'b' | 'j' | 'k')),
            Self::Settings => matches!(
                key.code,
                KeyCode::Left | KeyCode::Right | KeyCode::Char(' ') | KeyCode::Enter
            ),
            _ => false,
        }
    }
}

/// How long after the last save of a server setting the local nudod restarts, so that
/// several saves in a row restart it once.
pub const SERVER_RESTART_DELAY: Duration = Duration::from_secs(1);

/// What a dashboard is of: a project, from its view, or every project, from Today, Upcoming
/// and All.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DashboardScope {
    Project(ProjectId),
    All,
}

/// Whether the dashboard is open, on what, and the tab it shows, which it keeps while it is
/// closed for the next time.
#[derive(Debug, Clone, Default)]
pub struct Dashboard {
    /// What it was opened on; `None` while it is closed.
    open: Option<DashboardScope>,
    tab: DashboardTab,
    /// What the settings tab shows, as the config says it now.
    settings: Snapshot,
    /// The row of the settings tab with the focus, in [`Dashboard::setting_rows`].
    setting: usize,
    /// What the stats tab shows.
    stats: StatsState,
    /// The remote server under the cursor of the Server row, when it is not the one in use:
    /// a remote that failed its check stays under it so that it can be skipped or removed.
    /// `None` follows the server in use.
    server_cursor: Option<String>,
    /// The stage of the Factory tab with the selection; the first row when it is none or the
    /// project has no such stage.
    stage: Option<StageId>,
    /// What the labels tab shows.
    labels: LabelsState,
    /// The label of the Labels tab with the selection; the first row when it is none or the
    /// project has no such label.
    label: Option<LabelId>,
    /// When the local nudod restarts to read the server settings saved since.
    restart_at: Option<Instant>,
}

impl Dashboard {
    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    /// What it shows, while it is open.
    pub fn scope(&self) -> Option<DashboardScope> {
        self.open
    }

    /// The project it shows, while it is open on one.
    pub fn project(&self) -> Option<ProjectId> {
        match self.open? {
            DashboardScope::Project(id) => Some(id),
            DashboardScope::All => None,
        }
    }

    /// The tabs it shows, in order: those of its scope, all of them while it is closed.
    pub fn tabs(&self) -> &'static [DashboardTab] {
        self.open.map_or(&DashboardTab::ALL, DashboardTab::of)
    }

    /// The tab it shows: the one chosen last, or the first of its tabs when its scope has
    /// not that one.
    pub fn tab(&self) -> DashboardTab {
        let tabs = self.tabs();
        if tabs.contains(&self.tab) {
            self.tab
        } else {
            tabs[0]
        }
    }

    /// What the settings tab shows.
    pub fn settings(&self) -> &Snapshot {
        &self.settings
    }

    /// The place of the Server row's cursor among Local (0) and each remote server (`1..`).
    pub fn server_place(&self) -> usize {
        let pinned = self.server_cursor.as_ref().and_then(|url| {
            let at = self.settings.remotes.iter().position(|r| r.url == *url);
            at.map(|i| i + 1)
        });
        pinned.unwrap_or_else(|| self.settings.active_server_place())
    }

    /// The remote server under the cursor of the Server row; `None` on Local.
    pub fn server_under_cursor(&self) -> Option<&RemoteRow> {
        self.settings
            .remotes
            .get(self.server_place().checked_sub(1)?)
    }

    /// What the stats tab shows.
    pub fn stats(&self) -> &StatsState {
        &self.stats
    }

    /// The labels of the project the dashboard is open on, once the Labels tab has them.
    pub fn labels(&self) -> Option<&[LabelSummary]> {
        self.labels.of(self.project()?)
    }

    /// The row of the Labels tab with the selection.
    pub fn label_row(&self) -> usize {
        self.project()
            .map_or(0, |project| self.labels.place(project, self.label))
    }

    /// The label of the Labels tab with the selection, if the project has any.
    pub fn label(&self) -> Option<&LabelSummary> {
        self.labels()?.get(self.label_row())
    }

    /// The row of the settings tab with the focus.
    pub fn setting(&self) -> Setting {
        let rows = self.setting_rows();
        rows[self.setting.min(rows.len() - 1)]
    }

    /// The rows of the settings tab, which depend on whether the server is local.
    pub fn setting_rows(&self) -> Vec<Setting> {
        Setting::shown(self.settings.server_local)
    }
}

impl App {
    /// The project dashboard.
    pub fn dashboard(&self) -> &Dashboard {
        &self.dashboard
    }

    /// Opens the dashboard on what the view shows: its project, or every project from Today,
    /// Upcoming and All. Nothing else changes: closing it leaves everything as it was.
    pub(in crate::tui) fn open_dashboard(&mut self) {
        self.dashboard.open = Some(match self.list.view() {
            View::Project(id) => DashboardScope::Project(id),
            View::Today | View::Upcoming | View::All => DashboardScope::All,
        });
    }

    /// Opens the dashboard of `project` on its Factory tab, whatever the view shows.
    pub(in crate::tui) fn open_factory(&mut self, project: ProjectId) {
        self.dashboard.open = Some(DashboardScope::Project(project));
        self.dashboard.tab = DashboardTab::Factory;
    }

    pub(in crate::tui) fn close_dashboard(&mut self) {
        self.dashboard.open = None;
    }

    pub(in crate::tui) fn set_dashboard_tab(&mut self, tab: DashboardTab) {
        self.dashboard.tab = tab;
    }

    /// Names the targets of the picker that is open again, as the data says now, so that a
    /// project or a task renamed or deleted shows as it is. The themes are named by the
    /// settings, not by the data.
    pub(super) fn rename_picker(&mut self) {
        if let Modal::Pick(picker) = &mut self.modal
            && !picker.previews()
        {
            picker.rename(|target| match target {
                Destination::Project(id) => self.data.project_name(id).into_owned(),
                Destination::Parent(id) => self
                    .data
                    .task(id)
                    .map_or_else(|| short_id(&id), |task| tree::path_label(&self.data, task)),
                Destination::Task(id) => self
                    .data
                    .task(id)
                    .map_or_else(|| short_id(&id), |t| t.title.clone()),
                Destination::TopLevel => fl!("tui-picker-no-parent"),
                Destination::Stage(stage) => {
                    factory::stage_name(&self.data, self.dashboard.project(), stage)
                }
                Destination::Theme(_) => String::new(),
                Destination::FactoryLayout(layout) => layout.label(),
            });
        }
    }

    /// Draws with the theme at `place` among the themes of the Settings tab instead of the
    /// one in the config, or with the config's again for `None`.
    pub fn preview_theme(&mut self, place: Option<usize>) {
        let loaded = place
            .and_then(|at| self.dashboard.settings().themes.get(at))
            .and_then(|choice| choice.loaded.clone());
        self.chrome.set_preview(loaded);
    }

    /// Whether the theme has to be made again because the preview changed, once.
    pub fn take_retheme(&mut self) -> bool {
        self.chrome.take_retheme()
    }

    /// Takes in what the config says now, which the settings tab shows.
    /// The cursor of the Server row goes back to the server in use, unless it is on a remote
    /// that is still kept and is not in use: one that failed its check.
    pub(in crate::tui) fn set_settings(&mut self, settings: Snapshot) {
        self.dashboard.settings = settings;
        // The themes may have changed under the picker, which names them as they are now and
        // previews the one it has selected; once closed, the file has the last word.
        let themes = &self.dashboard.settings.themes;
        let selected = match &mut self.modal {
            Modal::Pick(picker) if picker.previews() => {
                picker.rename(|target| match target {
                    Destination::Theme(at) => {
                        themes.get(at).map(ThemeChoice::label).unwrap_or_default()
                    }
                    _ => String::new(),
                });
                Some(match picker.selected() {
                    Some(Destination::Theme(at)) => Some(at),
                    _ => None,
                })
            }
            _ => None,
        };
        match selected {
            Some(place) => self.preview_theme(place),
            None => self.chrome.set_preview(None),
        }
        let dashboard = &mut self.dashboard;
        let keep = dashboard.server_cursor.as_ref().is_some_and(|url| {
            let kept = dashboard
                .settings
                .remotes
                .iter()
                .position(|r| r.url == *url);
            kept.is_some_and(|i| i + 1 != dashboard.settings.active_server_place())
        });
        if !keep {
            dashboard.server_cursor = None;
        }
    }

    /// Puts the cursor of the Server row on the remote server `url`, or on Local with `None`.
    pub(in crate::tui) fn set_server_cursor(&mut self, url: Option<String>) {
        self.dashboard.server_cursor = url;
    }

    /// Takes in what the server answered for the stats tab.
    pub(in crate::tui) fn set_stats(&mut self, stats: StatsState) {
        self.dashboard.stats = stats;
    }

    /// Takes in what the server answered for the Labels tab.
    pub(in crate::tui) fn set_labels(&mut self, project: ProjectId, labels: Vec<LabelSummary>) {
        self.dashboard.labels = LabelsState::Ready(project, labels);
    }

    /// Moves the selection of the Labels tab `by` rows, stopping at the first and the last.
    pub(in crate::tui) fn move_label(&mut self, by: isize) {
        let dashboard = &mut self.dashboard;
        let Some(labels) = dashboard.labels() else {
            return;
        };
        let last = labels.len().saturating_sub(1);
        let row = dashboard.label_row().saturating_add_signed(by).min(last);
        dashboard.label = labels.get(row).map(|l| l.label.id);
    }

    /// The project whose labels the reload must bring: the one the dashboard is open on,
    /// while it shows the Labels tab.
    pub(in crate::tui) fn labels_project(&self) -> Option<ProjectId> {
        (self.dashboard.tab() == DashboardTab::Labels)
            .then(|| self.dashboard.project())
            .flatten()
    }

    /// Whether the Labels tab is shown with nothing to show yet, so that a reload has to
    /// bring it.
    pub(in crate::tui) fn dashboard_needs_labels(&self) -> bool {
        self.labels_project()
            .is_some_and(|project| self.dashboard.labels.of(project).is_none())
    }

    /// Overdue tasks of every project together, for the Stats tab of All (ADR 0123).
    pub fn overdue_total(&self) -> u64 {
        self.data.overdue_total()
    }

    /// What the stats the reload must bring are of: what the dashboard shows, while it is
    /// open on the Stats tab.
    pub(in crate::tui) fn stats_scope(&self) -> Option<DashboardScope> {
        let open = self.dashboard.scope()?;
        (self.dashboard.tab() == DashboardTab::Stats).then_some(open)
    }

    /// Whether the Stats tab is shown with nothing to show yet, so that a reload has to
    /// bring it: it was never loaded, or it is of another scope.
    pub(in crate::tui) fn dashboard_needs_stats(&self) -> bool {
        let Some(scope) = self.stats_scope() else {
            return false;
        };
        match &self.dashboard.stats {
            StatsState::Loading => true,
            StatsState::Unsupported(of) => *of != scope,
            StatsState::Ready(stats) => stats.scope() != scope,
        }
    }

    /// Whether the tab the dashboard shows needs a reload, for its stats.
    pub(in crate::tui) fn dashboard_needs_reload(&self) -> bool {
        self.dashboard_needs_stats() || self.dashboard_needs_labels()
    }

    /// A server setting was saved: the local nudod restarts [`SERVER_RESTART_DELAY`] after the
    /// last of them. Not while the TUI still talks to a remote server, as after switching to
    /// Local before a restart: that server would refuse to stop, and the local
    /// nudod reads the setting when nudo starts it.
    pub(in crate::tui) fn arm_server_restart(&mut self, now: Instant) {
        if !self.chrome.server_is_local() {
            return;
        }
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
        let last = self.dashboard.setting_rows().len() - 1;
        self.dashboard.setting = self.dashboard.setting.saturating_add_signed(by).min(last);
    }

    /// Closes the dashboard when its project was deleted, here or from another client.
    pub(super) fn close_dashboard_if_gone(&mut self) {
        if self
            .dashboard
            .project()
            .is_some_and(|id| !self.data.has_project(id))
        {
            self.close_dashboard();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::DashboardTab;

    const ALL: &[DashboardTab] = &DashboardTab::ALL;
    const GLOBAL: &[DashboardTab] = &DashboardTab::GLOBAL;

    #[test]
    fn tabs_cycle_and_wrap() {
        assert_eq!(DashboardTab::Settings.next(ALL), DashboardTab::Stats);
        assert_eq!(DashboardTab::Factory.next(ALL), DashboardTab::Settings);
        assert_eq!(DashboardTab::Settings.prev(ALL), DashboardTab::Factory);
        assert_eq!(DashboardTab::Labels.prev(ALL), DashboardTab::Stats);
        // Every project's dashboard skips the tabs of a project.
        assert_eq!(DashboardTab::Settings.next(GLOBAL), DashboardTab::Stats);
        assert_eq!(DashboardTab::Stats.next(GLOBAL), DashboardTab::Settings);
        assert_eq!(DashboardTab::Settings.prev(GLOBAL), DashboardTab::Stats);
    }

    #[test]
    fn tabs_are_numbered_from_one() {
        assert_eq!(DashboardTab::nth(ALL, 1), Some(DashboardTab::Settings));
        assert_eq!(DashboardTab::nth(ALL, 3), Some(DashboardTab::Labels));
        assert_eq!(DashboardTab::nth(ALL, 4), Some(DashboardTab::Factory));
        assert_eq!(DashboardTab::nth(ALL, 0), None);
        assert_eq!(DashboardTab::nth(ALL, 5), None);
        assert_eq!(DashboardTab::nth(GLOBAL, 2), Some(DashboardTab::Stats));
        assert_eq!(DashboardTab::nth(GLOBAL, 3), None);
    }
}
