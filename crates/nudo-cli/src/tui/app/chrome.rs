//! Everything on screen around the tasks: the colors and icons, the server in the header
//! and its connection, whether the sidebar shows, the footer message, and the clocks of
//! what moves (the spinner, the slow-write notice and the sidebar logo).

use std::time::{Duration, Instant};

use nudo_core::config::Density;
use nudo_core::model::Task;

use uuid::Uuid;

use super::{App, Focus, Modal, Row};
use crate::theme::Loaded;
use crate::tui::shared::anim::{self, BlinkPhase};
use crate::tui::shared::live::Offline;
use crate::tui::shared::theme::Theme;
use crate::tui::shared::versions::ServerInfo;

/// How long a footer message stays before the key hints come back; errors stay longer.
const MESSAGE_TIME: Duration = Duration::from_secs(3);
const ERROR_TIME: Duration = Duration::from_secs(6);
/// How long a write can take before the footer explains why keys wait.
const SLOW_WRITE: Duration = Duration::from_secs(1);

/// Message for the footer, until it expires.
pub struct Status {
    pub text: String,
    pub error: bool,
    pub since: Instant,
}

impl Status {
    pub fn expired(&self, now: Instant) -> bool {
        let time = if self.error { ERROR_TIME } else { MESSAGE_TIME };
        now.saturating_duration_since(self.since) >= time
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Live {
    Connecting,
    Connected,
    Offline(Offline),
}

/// The server, as the header shows it.
struct Server {
    label: String,
    /// Whether it runs on this machine, for its icon.
    is_local: bool,
    /// Its API level, while the live connection is up.
    api: Option<u32>,
    /// Its version, while the live connection is up.
    version: Option<String>,
    /// The user of this session, while the live connection is up.
    user: Option<Uuid>,
    live: Live,
}

/// Whether the sidebar shows.
struct Sidebar {
    /// Show it when the terminal is wide enough for it.
    wanted: bool,
    /// Whether the terminal is wide enough for it.
    fits: bool,
    /// Whether it was on screen at the last tick: the logo draws itself whenever it comes
    /// into view, on start included.
    on_screen: bool,
}

/// What moves on its own, and since when.
struct Clocks {
    /// Since when something is on its way to the server.
    pending_since: Option<Instant>,
    /// Since when a write has not ended.
    writing_since: Option<Instant>,
    /// The spinner frame to draw, if any.
    spinner: Option<usize>,
    /// A write is taking long enough to say so.
    slow_write: bool,
    /// Since when the sidebar logo is being drawn, stroke by stroke.
    logo_since: Option<Instant>,
    /// Whether the logo was still being drawn at the last tick.
    animating: bool,
    /// When the blink started: every task symbol changes phase from it, in sync.
    blink_origin: Instant,
    /// The look of a blinking symbol at the last tick.
    blink: BlinkPhase,
}

impl Default for Clocks {
    fn default() -> Self {
        Self {
            pending_since: None,
            writing_since: None,
            spinner: None,
            slow_write: false,
            logo_since: None,
            animating: false,
            blink_origin: Instant::now(),
            blink: BlinkPhase::Steady,
        }
    }
}

#[allow(
    clippy::struct_excessive_bools,
    reason = "independent display settings, not a state machine"
)]
pub struct Chrome {
    /// Colors for the terminal's background and what it can show.
    theme: Theme,
    /// The theme the picker of themes has under its selection, drawn instead of the one in
    /// the config until the picker closes.
    preview: Option<Loaded>,
    /// The theme has to be made again: the preview changed.
    retheme: bool,
    /// Show Nerd Font icons (the `tui.icons` setting).
    icons: bool,
    /// Show the keys of the main view in the footer (the `tui.key_hints` setting).
    key_hints: bool,
    /// Leave an empty row at the top of the screen (the `tui.top_margin` setting).
    top_margin: bool,
    /// Room between the rows of the list (the `tui.density` setting).
    density: Density,
    /// The `lang` setting the text was last translated for.
    lang: Option<String>,
    /// The name new comments are written under, resolved by `tui::run` (ADR 0040).
    author: String,
    status: Option<Status>,
    server: Server,
    sidebar: Sidebar,
    /// The panel that takes the whole screen, asked for with `z`, the list or the open
    /// task, while it has the focus.
    maximized: Option<Focus>,
    clocks: Clocks,
    /// Whether the TUI runs over SSH, where the system's opener is on the wrong machine.
    over_ssh: bool,
    /// Whether the tasks show their short id.
    ids: bool,
}

impl Chrome {
    pub(super) fn new(server_label: String) -> Self {
        Self {
            theme: Theme::default(),
            preview: None,
            retheme: false,
            icons: false,
            key_hints: true,
            top_margin: false,
            density: Density::default(),
            lang: None,
            author: String::new(),
            status: None,
            server: Server {
                label: server_label,
                is_local: false,
                api: None,
                version: None,
                user: None,
                live: Live::Connecting,
            },
            sidebar: Sidebar {
                wanted: true,
                fits: true,
                on_screen: false,
            },
            maximized: None,
            clocks: Clocks::default(),
            over_ssh: false,
            ids: false,
        }
    }

    pub fn theme(&self) -> Theme {
        self.theme
    }

    pub fn icons(&self) -> bool {
        self.icons
    }

    /// Whether the footer shows the keys that do something now.
    pub fn key_hints(&self) -> bool {
        self.key_hints
    }

    /// Whether an empty row is left at the top of the screen.
    pub fn top_margin(&self) -> bool {
        self.top_margin
    }

    /// The look of a blinking task symbol in this frame.
    pub fn blink_phase(&self) -> BlinkPhase {
        self.clocks.blink
    }

    /// Until the blink changes phase, from `now`.
    pub(super) fn blink_wait(&self, now: Instant) -> Duration {
        anim::blink_wait(self.clocks.blink_origin, now)
    }

    pub fn density(&self) -> Density {
        self.density
    }

    pub fn author(&self) -> &str {
        &self.author
    }

    /// The footer message, until it expires.
    pub fn status(&self) -> Option<&Status> {
        self.status.as_ref()
    }

    pub fn server_label(&self) -> &str {
        &self.server.label
    }

    pub fn server_is_local(&self) -> bool {
        self.server.is_local
    }

    /// Whether the TUI runs over SSH.
    pub fn over_ssh(&self) -> bool {
        self.over_ssh
    }

    /// The server API level, while the live connection is up.
    pub fn server_api(&self) -> Option<u32> {
        self.server.api
    }

    /// What the server said of itself, while the live connection is up.
    pub fn server_info(&self) -> Option<ServerInfo> {
        Some(ServerInfo {
            api: self.server.api?,
            version: self.server.version.clone()?,
            user: self.server.user,
        })
    }

    pub fn live(&self) -> &Live {
        &self.server.live
    }

    /// Whether the sidebar is wanted, when the terminal is wide enough for it.
    pub fn sidebar(&self) -> bool {
        self.sidebar.wanted
    }

    /// Whether the terminal is wide enough for the sidebar's column.
    pub fn sidebar_fits(&self) -> bool {
        self.sidebar.fits
    }

    /// Whether the tasks show their short id.
    pub fn ids(&self) -> bool {
        self.ids
    }

    /// The spinner frame to draw, if any.
    pub fn spinner(&self) -> Option<usize> {
        self.clocks.spinner
    }

    /// Whether a write is taking long enough to say so.
    pub fn slow_write(&self) -> bool {
        self.clocks.slow_write
    }

    /// Since when the sidebar logo is being drawn.
    pub fn logo_since(&self) -> Option<Instant> {
        self.clocks.logo_since
    }

    /// Whether the logo was still being drawn at the last tick.
    pub(super) fn animating(&self) -> bool {
        self.clocks.animating
    }

    pub(super) fn set_theme(&mut self, theme: Theme) {
        self.theme = theme;
    }

    /// The theme being previewed, if any.
    pub fn preview(&self) -> Option<&Loaded> {
        self.preview.as_ref()
    }

    /// Previews `theme`, or goes back to the one in the config with `None`.
    pub(super) fn set_preview(&mut self, theme: Option<Loaded>) {
        if self.preview != theme {
            self.preview = theme;
            self.retheme = true;
        }
    }

    /// Whether the preview changed since the theme was last made, once.
    pub(super) fn take_retheme(&mut self) -> bool {
        std::mem::take(&mut self.retheme)
    }

    pub(super) fn set_icons(&mut self, icons: bool) {
        self.icons = icons;
    }

    pub(super) fn set_top_margin(&mut self, top_margin: bool) {
        self.top_margin = top_margin;
    }

    pub(super) fn set_key_hints(&mut self, key_hints: bool) {
        self.key_hints = key_hints;
    }

    /// Notes the `lang` setting; whether it is another one than before.
    pub(super) fn set_lang(&mut self, lang: Option<String>) -> bool {
        if self.lang == lang {
            return false;
        }
        self.lang = lang;
        true
    }

    /// The blink phase for the frame, from `now`. Returns whether it changed.
    pub(super) fn tick_blink(&mut self, now: Instant) -> bool {
        let phase = if anim::blink_on(self.clocks.blink_origin, now) {
            BlinkPhase::On
        } else {
            BlinkPhase::Off
        };
        let changed = phase != self.clocks.blink;
        self.clocks.blink = phase;
        changed
    }

    pub(super) fn set_density(&mut self, density: Density) {
        self.density = density;
    }

    pub(super) fn set_author(&mut self, author: String) {
        self.author = author;
    }

    pub(super) fn set_server_is_local(&mut self, local: bool) {
        self.server.is_local = local;
    }

    pub(super) fn set_over_ssh(&mut self, over_ssh: bool) {
        self.over_ssh = over_ssh;
    }

    /// The panel asked to take the whole screen, whether it has the focus or not.
    pub(super) fn maximized(&self) -> Option<Focus> {
        self.maximized
    }

    pub(super) fn set_maximized(&mut self, panel: Option<Focus>) {
        self.maximized = panel;
    }

    pub(super) fn set_sidebar(&mut self, wanted: bool) {
        self.sidebar.wanted = wanted;
    }

    pub(super) fn set_sidebar_fits(&mut self, fits: bool) {
        self.sidebar.fits = fits;
    }

    pub(super) fn set_ids(&mut self, ids: bool) {
        self.ids = ids;
    }

    /// The live connection changed. Going offline forgets the server API level: it may
    /// be another server when it comes back.
    pub(super) fn connection_changed(&mut self, live: Live) {
        let offline = matches!(live, Live::Offline(_));
        self.server.live = live;
        if offline {
            self.server.api = None;
            self.server.version = None;
        }
    }

    /// The server told its API level and version. Too late for a connection that is gone.
    pub(super) fn server_answered(&mut self, info: Option<ServerInfo>) {
        if self.server.live == Live::Connected {
            self.server.api = info.as_ref().map(|info| info.api);
            self.server.user = info.as_ref().and_then(|info| info.user);
            self.server.version = info.map(|info| info.version);
        }
    }

    /// Shows a message in the footer, its time starting now even if it is already shown.
    pub(super) fn set_status(&mut self, text: String, error: bool) {
        self.status = Some(Status {
            text,
            error,
            since: Instant::now(),
        });
    }

    pub(super) fn clear_status(&mut self) {
        self.status = None;
    }

    /// What the worker is doing, from `now`.
    pub(super) fn set_work(&mut self, pending: bool, writing: bool, now: Instant) {
        let clocks = &mut self.clocks;
        clocks.pending_since = pending.then(|| clocks.pending_since.unwrap_or(now));
        clocks.writing_since = writing.then(|| clocks.writing_since.unwrap_or(now));
    }

    /// Moves the clocks to `now`: starts the logo when the sidebar comes into view, lets
    /// the footer message expire, and turns the spinner and the slow-write notice on or
    /// off. Returns whether the screen changed.
    pub(super) fn tick(&mut self, now: Instant, sidebar_visible: bool) -> bool {
        let clocks = &mut self.clocks;
        if sidebar_visible && !self.sidebar.on_screen {
            clocks.logo_since = Some(now);
        }
        self.sidebar.on_screen = sidebar_visible;
        // One more frame after the last one leaves the logo at rest.
        let was_animating = clocks.animating;
        clocks.animating = anim::logo_animating(clocks.logo_since, now);
        let mut redraw = clocks.animating || was_animating;
        if self.status.as_ref().is_some_and(|s| s.expired(now)) {
            self.status = None;
            redraw = true;
        }
        let waited = |since: Option<Instant>| since.map(|at| now.saturating_duration_since(at));
        let spinner = waited(clocks.pending_since).and_then(anim::spinner_frame);
        let slow_write = waited(clocks.writing_since).is_some_and(|time| time >= SLOW_WRITE);
        redraw |= spinner != clocks.spinner || slow_write != clocks.slow_write;
        clocks.spinner = spinner;
        clocks.slow_write = slow_write;
        redraw
    }

    /// The connection, unguarded: for the tests to draw any state.
    #[cfg(test)]
    pub(super) fn set_live(&mut self, live: Live) {
        self.server.live = live;
    }

    /// The server API level, unguarded: for the tests to draw any state.
    #[cfg(test)]
    pub(super) fn set_server_api(&mut self, api: Option<u32>) {
        self.server.api = api;
    }

    /// The server's version, unguarded: for the tests to draw any state.
    #[cfg(test)]
    pub(super) fn set_server_version(&mut self, version: Option<String>) {
        self.server.version = version;
    }

    /// The blink phase, without the clock that leads to it.
    #[cfg(test)]
    pub(super) fn set_blink_phase(&mut self, phase: BlinkPhase) {
        self.clocks.blink = phase;
    }

    /// The slow-write notice, without the clocks that lead to it.
    #[cfg(test)]
    pub(super) fn set_slow_write(&mut self, slow: bool) {
        self.clocks.slow_write = slow;
    }
}

impl App {
    /// The `lang` setting. When it is another one than before, selects the language again
    /// ([`crate::i18n::init`]) and rebuilds what is stored already translated, the titles of
    /// the list's sections; the rest is translated as each frame is drawn.
    pub fn set_lang(&mut self, lang: Option<&str>) {
        if !self.chrome.set_lang(lang.map(str::to_owned)) {
            return;
        }
        crate::i18n::init(lang);
        let rows = self.list.retranslate(&self.data);
        self.rows_changed(rows);
    }

    /// The `tui.key_hints` setting.
    pub fn set_key_hints(&mut self, key_hints: bool) {
        self.chrome.set_key_hints(key_hints);
    }

    /// Moves the blink to `now`; whether the frame changes, which it does only if something
    /// that blinks is shown.
    pub(in crate::tui) fn blink_tick(&mut self, now: Instant) -> bool {
        self.chrome.tick_blink(now) && self.has_blinking()
    }

    /// Whether something shown blinks: a task's stage, or the button of the new-task draft
    /// that has the focus.
    fn has_blinking(&self) -> bool {
        self.has_blinking_task()
            || matches!(self.modal(), Modal::Input(input) if input.chip_focus().is_some())
    }

    /// Whether an open task of the list or of a panel, subtasks included, is in a stage whose
    /// symbol blinks in its project; or the dashboard's Factory tab shows such a stage.
    fn has_blinking_task(&self) -> bool {
        let theme = self.chrome.theme();
        let factory = self.dashboard().scope().is_some()
            && self.dashboard().tab() == super::DashboardTab::Factory
            && self
                .factory_stages()
                .is_some_and(|f| f.stages.iter().any(|def| theme.stage(Some(def)).1));
        if factory {
            return true;
        }
        let blinks = |t: &Task| {
            !t.is_completed()
                && t.stage
                    .and_then(|s| self.data().stage_def(t.project_id, s))
                    .is_some_and(|def| theme.stage(Some(def)).1)
        };
        let listed = self.rows().iter().any(|row| match row {
            Row::Task { id, .. } => self.task(*id).is_some_and(blinks),
            Row::Section { .. } => false,
        });
        listed
            || (self.detail().path())
                .filter_map(|id| self.task(id))
                .any(|open| {
                    let rows = self.detail_tree(open.id).rows;
                    blinks(open) || rows.iter().any(|row| blinks(row.task))
                })
    }

    /// Until the next phase of the blink, when something shown blinks.
    pub fn blink_wait(&self, now: Instant) -> Option<Duration> {
        self.has_blinking().then(|| self.chrome.blink_wait(now))
    }

    /// What `i` does: shows or hides the short id of the tasks.
    pub(in crate::tui) fn toggle_ids(&mut self) {
        let ids = !self.chrome.ids();
        self.chrome.set_ids(ids);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tui::shared::live::Offline;

    fn chrome() -> Chrome {
        Chrome::new("host:7878".into())
    }

    #[test]
    fn the_logo_starts_whenever_the_sidebar_comes_into_view() {
        let mut chrome = chrome();
        let now = Instant::now();
        assert!(chrome.tick(now, true), "the logo moves");
        assert_eq!(chrome.logo_since(), Some(now));
        assert!(chrome.animating());
        let later = now + Duration::from_secs(1);
        chrome.tick(later, true);
        assert_eq!(chrome.logo_since(), Some(now), "still in view");
        chrome.tick(later, false);
        chrome.tick(later, true);
        assert_eq!(chrome.logo_since(), Some(later), "back in view");
    }

    #[test]
    fn the_blink_reports_each_phase_change() {
        let mut chrome = chrome();
        let origin = chrome.clocks.blink_origin;
        let half = anim::BLINK_HALF;
        assert_eq!(
            chrome.blink_phase(),
            BlinkPhase::Steady,
            "until the first tick"
        );
        assert!(chrome.tick_blink(origin), "the first tick starts it on");
        assert_eq!(chrome.blink_phase(), BlinkPhase::On);
        assert!(!chrome.tick_blink(origin + half / 2));
        assert!(chrome.tick_blink(origin + half));
        assert_eq!(chrome.blink_phase(), BlinkPhase::Off);
        assert!(chrome.tick_blink(origin + half * 2));
        assert_eq!(chrome.blink_phase(), BlinkPhase::On);
        assert_eq!(chrome.blink_wait(origin + half * 2), half);
    }

    #[test]
    fn the_spinner_and_the_slow_write_notice_wait_their_time() {
        let mut chrome = chrome();
        let now = Instant::now();
        chrome.set_work(true, true, now);
        chrome.tick(now, false);
        assert!(!chrome.slow_write());
        chrome.set_work(true, true, now + SLOW_WRITE);
        assert!(chrome.tick(now + SLOW_WRITE, false));
        assert!(chrome.slow_write(), "counted from the start of the write");
        assert!(chrome.spinner().is_some());
        chrome.set_work(false, false, now + SLOW_WRITE);
        assert!(chrome.tick(now + SLOW_WRITE, false));
        assert_eq!((chrome.spinner(), chrome.slow_write()), (None, false));
    }

    #[test]
    fn an_error_stays_longer_than_a_message() {
        let mut chrome = chrome();
        chrome.set_status("saved".into(), false);
        let since = chrome.status().unwrap().since;
        assert!(!chrome.tick(since, false));
        assert!(chrome.tick(since + MESSAGE_TIME, false));
        assert!(chrome.status().is_none());

        chrome.set_status("failed".into(), true);
        let since = chrome.status().unwrap().since;
        assert!(!chrome.tick(since + MESSAGE_TIME, false));
        assert!(chrome.tick(since + ERROR_TIME, false));
        assert!(chrome.status().is_none());
    }

    #[test]
    fn setting_the_same_status_again_restarts_its_timer() {
        let mut chrome = chrome();
        chrome.set_status("x".into(), false);
        // Shown two seconds ago, then set again.
        let status = chrome.status.as_mut().unwrap();
        status.since = status.since.checked_sub(Duration::from_secs(2)).unwrap();
        let first = status.since;
        chrome.set_status("x".into(), false);
        // Past the first one's time, not the second one's.
        chrome.tick(first + Duration::from_secs(4), false);
        assert_eq!(chrome.status().map(|s| s.text.as_str()), Some("x"));
    }

    #[test]
    fn the_api_level_is_kept_only_while_connected() {
        let mut chrome = chrome();
        let info = ServerInfo {
            api: 1,
            version: "0.2.0".into(),
            user: None,
        };
        chrome.server_answered(Some(info.clone()));
        assert_eq!(chrome.server_api(), None, "not connected yet");
        chrome.connection_changed(Live::Connected);
        chrome.server_answered(Some(info.clone()));
        assert_eq!(chrome.server_api(), Some(1));
        assert_eq!(chrome.server_info(), Some(info));
        chrome.connection_changed(Live::Offline(Offline::Unreachable));
        assert_eq!(chrome.server_api(), None);
        assert_eq!(chrome.server_info(), None);
        assert_eq!(chrome.live().clone(), Live::Offline(Offline::Unreachable));
    }
}
