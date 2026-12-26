//! The loop that runs the TUI: draws a frame, reads the keys that came, takes in what the
//! threads in the background sent, and waits for whatever comes next.
//!
//! What it decides is in pure functions of the app and the time ([`Timers`], [`Reloads`],
//! [`on_live`], and [`msg::read`] for what each terminal event is); what it reads from or
//! does to the terminal goes through [`Io`], so that tests can drive it without one. Keys
//! are read on this thread, never on one of their own, which would take them from
//! `$EDITOR`. So the one wait is for keys, as long as [`Timers::wait`] says; the worker's
//! answers, the live events, the places followed and the settings that reload come through
//! one channel ([`Background`]), which the loop drains each time it wakes up, in the
//! order they came.

use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

use chrono::NaiveDate;
use nudo_core::model::TaskId;
use ratatui::crossterm::event::Event;

use super::exe_watch::{self, ExeWatch};
use super::input_queue::{InputQueue, Restart};
use super::late_reply::LateReply;
use super::live::LiveEvent;
use super::msg::{Background, BgMsg};
use super::state::State;
use super::update_check::UpdateCheck;
use super::worker::Worker;
use super::write;
use crate::error::{Error, Result};
use crate::theme::Loaded;
use crate::tui::app::frame_map::FrameMap;
use crate::tui::app::{App, Focus, Live, Modal};
use crate::tui::shared::anim;
use crate::tui::shared::effect::{Effect, InEditor};
use crate::tui::shared::layout::SIDEBAR_MIN_WIDTH;
use crate::tui::shared::links::OpenUrl;
use crate::tui::shared::msg::{self, Read};
use crate::tui::shared::resume::Resume;
use crate::tui::shared::theme::{TerminalAnswer, Theme};
use nudo_core::config::Background as Ground;

/// How long live notices have to stop before they reload, so that a burst reloads once.
pub(in crate::tui) const RELOAD_DEBOUNCE: Duration = Duration::from_millis(300);
/// Longest wait for that reload after the first notice it is for, so that a client that
/// writes without pause cannot keep the screen stale.
pub(in crate::tui) const RELOAD_CAP: Duration = Duration::from_secs(1);
/// Longest stretch of key handling between two frames.
pub(in crate::tui) const FRAME_BUDGET: Duration = Duration::from_millis(50);
/// Longest wait for keys while work is on its way, so that it shows when it arrives.
pub(in crate::tui) const BUSY_POLL: Duration = Duration::from_millis(30);
/// Longest wait for keys otherwise, for the new day, the spinner and the footer to expire.
pub(in crate::tui) const IDLE_WAIT: Duration = Duration::from_millis(200);
/// How often the terminal is asked for its colours again, for a switch between light and
/// dark made while the TUI was not focused (a focus report alone misses one made from
/// another pane of a multiplexer); only once no input has come for as long, since the loop
/// waits for the answer, a round trip over SSH, and a key typed meanwhile could be lost.
/// Each late answer doubles it, up to [`COLOUR_CHECK_MAX`], and the first good one brings it
/// back.
pub(in crate::tui) const COLOUR_CHECK: Duration = Duration::from_secs(2);
/// The longest [`COLOUR_CHECK`] gets while the terminal answers late.
pub(in crate::tui) const COLOUR_CHECK_MAX: Duration = Duration::from_secs(64);
/// How long input must have stopped after the focus came back before the terminal is asked
/// for its colours: the click that focused it may still be sending mouse reports, which
/// would come between the question and its answer.
const FOCUS_SETTLE: Duration = Duration::from_millis(200);

/// Everything the loop reads from or does to the world outside the app: the terminal, the
/// clipboard, the editor, the system's opener for links, the file of what is remembered
/// between runs, and the date.
pub(in crate::tui) trait Io {
    /// Columns of the terminal.
    fn width(&mut self) -> Result<u16>;
    /// Draws a frame of `app` and returns what it drew, for [`App::drawn`].
    fn draw(&mut self, app: &App) -> Result<FrameMap>;
    /// Whether an event is waiting, after waiting up to `wait` for one.
    fn poll(&mut self, wait: Duration) -> Result<bool>;
    fn read(&mut self) -> Result<Event>;
    /// Turns mouse reporting on or off.
    fn set_mouse(&mut self, on: bool);
    /// Puts the text on the system clipboard.
    fn copy(&mut self, text: String);
    /// Opens a web, mail or file address with the system's opener, without waiting for
    /// it; fails only when the opener cannot start.
    fn open_url(&mut self, url: &OpenUrl) -> Result<()>;
    /// Opens the notes of a task or a comment in the editor; returns the text if it changed.
    fn edit_in_editor(&mut self, app: &App, what: InEditor) -> Result<Option<String>>;
    /// Updates nudo and nudod, and starts nudo again in place of this one, opening at `at`.
    /// It returns only when it did not: the update failed, or the new nudo could not start.
    fn upgrade(&mut self, at: &Resume) -> Result<()>;
    /// Starts nudo again in place of this one, opening at `at`, without updating: the binary
    /// on disk is already the new one. It returns only when it did not start.
    fn relaunch(&mut self, at: &Resume) -> Result<()>;
    /// Remembers what the UI keeps between runs: the sidebar, the short ids, the
    /// factory view and the folded tasks.
    fn save_state(&mut self, state: &State);
    /// The local date.
    fn today(&self) -> NaiveDate;
    /// What the terminal answers when asked again how it shows colours (its mode and
    /// background); `None` when it is not asked. `idle` for the periodic check, which is
    /// skipped where a question is slow.
    fn terminal_theme(&mut self, idle: bool) -> Option<TerminalAnswer>;
}

/// How long to leave between two questions for the colours, after `answer` to one asked
/// when it was `every`.
pub(in crate::tui) fn colour_check_after(every: Duration, answer: TerminalAnswer) -> Duration {
    match answer {
        TerminalAnswer::Colours(_) => COLOUR_CHECK,
        TerminalAnswer::Late => (every * 2).min(COLOUR_CHECK_MAX),
        TerminalAnswer::Silent | TerminalAnswer::Garbled => every,
    }
}

/// What the loop wakes up for while it waits for keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::tui) struct Timers {
    /// The logo is being drawn, a step every [`anim::LOGO_STEP`].
    pub animating: bool,
    /// Until the next highlight fades.
    pub highlight: Option<Duration>,
    /// Work is on its way: [`BUSY_POLL`].
    pub busy: bool,
    /// Until typing has stopped for long enough to search.
    pub search: Option<Duration>,
    /// Until `J`/`K` have stopped for long enough to save the new order.
    pub reorder: Option<Duration>,
    /// Until the live notices that came are due to reload.
    pub reload: Option<Duration>,
    /// Until the local nudod restarts for the server settings saved.
    pub restart: Option<Duration>,
    /// Until the symbols of the blinking tasks change phase.
    pub blink: Option<Duration>,
}

impl Timers {
    pub(in crate::tui) fn of(app: &App, worker: &Worker, reloads: &Reloads, now: Instant) -> Self {
        Self {
            animating: app.animating(),
            highlight: app.next_expiry(now),
            busy: worker.pending(),
            search: worker.search_wait(app, now),
            reorder: worker.reorder_wait(app, now),
            reload: reloads.wait(now),
            restart: app.server_restart_wait(now),
            blink: app.blink_wait(now),
        }
    }

    /// How long to wait for keys: until the first timer is up, and never longer than
    /// [`IDLE_WAIT`].
    pub(in crate::tui) fn wait(&self) -> Duration {
        let most = if self.animating {
            anim::LOGO_STEP
        } else {
            IDLE_WAIT
        };
        let busy = self.busy.then_some(BUSY_POLL);
        [
            self.highlight,
            busy,
            self.search,
            self.reorder,
            self.reload,
            self.restart,
            self.blink,
        ]
        .into_iter()
        .flatten()
        .fold(most, Duration::min)
    }
}

/// The reload that live notices ask for: once they have stopped for [`RELOAD_DEBOUNCE`],
/// and no later than [`RELOAD_CAP`] after the first of them, so that a burst reloads once
/// (ADR 0026). Reloads for other reasons, after a write or on a new day, go on their own.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(in crate::tui) struct Reloads {
    /// The notices that no reload has been asked for yet.
    waiting: Option<Notices>,
}

/// When the first and the last of the waiting notices came.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Notices {
    first: Instant,
    last: Instant,
}

impl Reloads {
    /// The server announced a change.
    pub(in crate::tui) fn changed(&mut self, now: Instant) {
        match &mut self.waiting {
            Some(notices) => notices.last = now,
            None => {
                self.waiting = Some(Notices {
                    first: now,
                    last: now,
                });
            }
        }
    }

    /// How long until the reload for the waiting notices is due, if any are waiting.
    pub(in crate::tui) fn wait(&self, now: Instant) -> Option<Duration> {
        let Notices { first, last } = self.waiting?;
        let due = (last + RELOAD_DEBOUNCE).min(first + RELOAD_CAP);
        Some(due.saturating_duration_since(now))
    }

    /// Whether to reload now for the waiting notices; if so, they count as asked for.
    pub(in crate::tui) fn due(&mut self, now: Instant) -> bool {
        let due = self.wait(now).is_some_and(|left| left.is_zero());
        if due {
            self.waiting = None;
        }
        due
    }
}

/// What a live event asks of the loop once the app has taken it in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::tui) enum LiveAction {
    Nothing,
    /// Ask the server for its version.
    Health,
    /// Reload, once [`Reloads`] says it is due.
    Reload,
}

/// Takes a live event into the app. The live stream leaves out this session's own events,
/// so every change it brings is someone else's; it is highlighted once the reload of
/// generation `shown_by` has landed ([`Worker::next_generation`]).
pub(in crate::tui) fn on_live(app: &mut App, event: LiveEvent, shown_by: u64) -> LiveAction {
    match event {
        LiveEvent::Connected => {
            app.connection_changed(Live::Connected);
            // On every connection: it may be a new server after a deploy.
            LiveAction::Health
        }
        LiveEvent::Disconnected(why) => {
            app.connection_changed(Live::Offline(why));
            LiveAction::Nothing
        }
        LiveEvent::Changed => LiveAction::Reload,
        LiveEvent::Task(change) => {
            app.queue_change(change, shown_by);
            LiveAction::Reload
        }
    }
}

/// Whether mouse reporting is on. Captured, clicks reach the panels and the wheel arrives
/// as mouse events, which scroll the panel under the pointer. It is on with nothing open
/// over the panels, with an input in the footer, whose text a click puts the cursor in and
/// whose new-task buttons can be clicked, with a
/// popup, which a click outside closes, and with the search, typed in the header or at the top
/// of the sidebar, which a click elsewhere leaves. The screens before the data
/// leave it off.
pub(in crate::tui) fn wants_mouse(app: &App) -> bool {
    let modal = app.modal();
    (*modal == Modal::None || modal.is_footer_input() || modal.typed_in_place() || modal.is_popup())
        && app.session().is_ready()
}

/// Whether the sidebar is on screen: in its column, or over the whole width while it has
/// the focus; while the list or the open task takes the whole screen, only as a drawer with the focus.
pub(in crate::tui) fn sidebar_visible(app: &App) -> bool {
    if app.any_maximized() {
        app.focus() == Focus::Sidebar
    } else if app.chrome().sidebar_fits() {
        app.sidebar_wanted()
    } else {
        app.focus() == Focus::Sidebar
    }
}

/// What the terminal said of itself at start, and the background the TUI is asked to be drawn
/// on, which the theme is made for again whenever either changes.
#[derive(Clone, Copy, Debug)]
pub(in crate::tui) struct Terminal {
    pub detected: Theme,
    pub ground: Ground,
}

/// What the loop starts with. `background` is the channel that `worker`'s thread,
/// `--follow`'s if any, and the settings' thread send through; `start_live` opens the
/// stream of live events, which sends through it too.
pub(in crate::tui) struct Startup<F> {
    pub background: Background,
    pub start_live: F,
    pub theme: Loaded,
    pub terminal: Terminal,
    /// The binary being watched for an update made by someone else, if it can be.
    pub exe_watch: Option<ExeWatch>,
    /// How to ask for the latest release, when a check may be due; `None` asks nothing.
    pub update_check: Option<UpdateCheck>,
}

/// Runs the TUI until the user leaves.
pub(in crate::tui) fn event_loop<F: FnOnce(Sender<BgMsg>)>(
    io: &mut impl Io,
    app: &mut App,
    worker: &mut Worker,
    startup: Startup<F>,
) -> Result<()> {
    let Startup {
        background,
        start_live,
        theme,
        terminal,
        exe_watch,
        update_check,
    } = startup;
    // Sooner than the first wait for keys.
    worker.send_due(app);
    let mut state = LoopState {
        start_live: Some(start_live),
        background,
        reloads: Reloads::default(),
        redraw: true,
        saved: remembered(app),
        queue: InputQueue::default(),
        theme,
        terminal,
        coloured: Instant::now(),
        input: Instant::now(),
        refocused: false,
        colour_check: COLOUR_CHECK,
        late: LateReply::default(),
        exe_watch,
        update_check,
        focused: false,
    };
    while !app.session().quitting() {
        state.save_state(io, app);
        state.start_frame(io, app, worker)?;
        state.read_input(io, app, worker)?;
        state.start_live(worker);
        state.receive_all(app, worker);
        state.after_background(io, app, worker);
    }
    // A fold made in the turn that quits has not been saved yet.
    state.save_state(io, app);
    // Keys wait for the writes before them, so none is on its way by now.
    match state.queue.parting_failure(app) {
        Some(failure) => Err(Error::Terminal(failure)),
        None => Ok(()),
    }
}

/// What the UI remembers between runs, as it is now.
fn remembered(app: &App) -> State {
    let mut folded: Vec<TaskId> = app.list().folded().iter().copied().collect();
    folded.sort_unstable();
    State {
        sidebar: app.chrome().sidebar(),
        ids: app.chrome().ids(),
        factory: app.list().factory_wanted(),
        factory_layout: app.list().factory_layout(),
        folded,
        last_news_seen: app.news_seen().to_owned(),
        last_update_check: app.update().checked_at(),
        latest_version: app.update().latest().to_owned(),
    }
}

/// Whether `saved` is what [`remembered`] would give now, without building it: this runs on
/// every turn of the loop.
fn unchanged(saved: &State, app: &App) -> bool {
    let folded = app.list().folded();
    saved.sidebar == app.chrome().sidebar()
        && saved.ids == app.chrome().ids()
        && saved.factory == app.list().factory_wanted()
        && saved.factory_layout == app.list().factory_layout()
        && saved.last_news_seen == app.news_seen()
        && saved.last_update_check == app.update().checked_at()
        && saved.latest_version == app.update().latest()
        && saved.folded.len() == folded.len()
        && saved.folded.iter().all(|id| folded.contains(id))
}

/// What the loop keeps from one turn to the next.
struct LoopState<F> {
    /// Opens the live stream, until it has.
    start_live: Option<F>,
    background: Background,
    reloads: Reloads,
    /// Drawing builds every row, so it only happens when something changed.
    redraw: bool,
    /// What the UI remembers between runs, as last saved.
    saved: State,
    queue: InputQueue,
    /// The theme file as last loaded, to restyle for the terminal's mode when it changes.
    theme: Loaded,
    /// What the terminal last said of itself, and the background setting.
    terminal: Terminal,
    /// When the terminal was last asked for its colours.
    coloured: Instant,
    /// When the last terminal event came.
    input: Instant,
    /// The focus came back and the terminal has not been asked for its colours since.
    refocused: bool,
    /// How long without input before the terminal is asked again: [`COLOUR_CHECK`] unless
    /// it answers late.
    colour_check: Duration,
    /// Holds what may be the start of a late answer of the terminal to its colours.
    late: LateReply,
    /// The binary this nudo runs from, watched for being replaced.
    exe_watch: Option<ExeWatch>,
    /// How to ask for the latest release.
    update_check: Option<UpdateCheck>,
    /// The focus came back and the binary has not been looked at since.
    focused: bool,
}

impl<F: FnOnce(Sender<BgMsg>)> LoopState<F> {
    /// Saved as soon as it changes, so that it survives the UI being killed.
    fn save_state(&mut self, io: &mut impl Io, app: &App) {
        if !unchanged(&self.saved, app) {
            let now = remembered(app);
            io.save_state(&now);
            self.saved = now;
        }
    }

    /// Brings the app up to date with the terminal, the worker and the clock, and draws it
    /// if anything changed.
    fn start_frame(&mut self, io: &mut impl Io, app: &mut App, worker: &mut Worker) -> Result<()> {
        app.set_sidebar_fits(io.width()? >= SIDEBAR_MIN_WIDTH);
        app.set_work(worker.pending(), worker.saving(), Instant::now());
        let day = app.today();
        let sidebar_visible = sidebar_visible(app);
        self.redraw |= app.tick(Instant::now(), io.today(), sidebar_visible);
        if app.today() != day {
            // The overdue counts of the sidebar come from the server for the new day.
            worker.reload();
            self.redraw = true;
        }
        io.set_mouse(wants_mouse(app));
        if std::mem::take(&mut self.redraw) {
            // The offsets the frame settled and where it put each panel, for the keys and
            // the clicks that come before the next one.
            let map = io.draw(app)?;
            app.drawn(map);
        }
        Ok(())
    }

    /// Every pending event before the next frame: a mouse wheel with inertia sends arrow
    /// keys faster than a frame per key could keep up with. Batches still end every
    /// [`FRAME_BUDGET`], so the list keeps moving while the keys come.
    fn read_input(&mut self, io: &mut impl Io, app: &mut App, worker: &mut Worker) -> Result<()> {
        let now = Instant::now();
        let mut wait = Timers::of(app, worker, &self.reloads, now).wait();
        if let Some(held) = self.late.wait(now) {
            wait = wait.min(held);
        }
        let mut batch = None;
        while !app.session().quitting()
            && batch.is_none_or(|start: Instant| start.elapsed() < FRAME_BUDGET)
            && io.poll(wait)?
        {
            wait = Duration::ZERO;
            batch.get_or_insert_with(Instant::now);
            self.input = Instant::now();
            for event in self.late.push(io.read()?, Instant::now()) {
                self.handle(event, io, app, worker);
            }
        }
        // What was held for a late answer that never ended is keys after all.
        for event in self.late.expire(Instant::now()) {
            self.handle(event, io, app, worker);
        }
        Ok(())
    }

    /// Takes in one event of the terminal.
    fn handle(&mut self, event: Event, io: &mut impl Io, app: &mut App, worker: &mut Worker) {
        match msg::read(event, Instant::now(), app.pointer_held()) {
            Read::Ignore => {}
            Read::Redraw => self.redraw = true,
            Read::Focused => {
                self.refocused = true;
                self.focused = true;
            }
            Read::Msg(msg) => {
                self.redraw = true;
                self.queue.push(msg, worker, app);
                self.drain(io, app, worker);
            }
        }
    }

    /// Asks the terminal how it shows colours again, as it may have switched between light
    /// and dark, and redraws if anything changed: once input settles after a focus report,
    /// and every [`COLOUR_CHECK`] without input.
    fn recolour(&mut self, io: &mut impl Io, app: &mut App, idle: bool) {
        self.coloured = Instant::now();
        self.refocused = false;
        let Some(answer) = io.terminal_theme(idle) else {
            return;
        };
        self.colour_check = colour_check_after(self.colour_check, answer);
        let TerminalAnswer::Colours(detected) = answer else {
            return;
        };
        self.terminal.detected = detected;
        self.retheme(app);
    }

    /// Makes the theme again, from the one being previewed if there is one, and redraws if
    /// it changed.
    fn retheme(&mut self, app: &mut App) {
        let loaded = app.chrome().preview().unwrap_or(&self.theme);
        let theme = Theme::for_terminal(self.terminal.detected, loaded, self.terminal.ground);
        if theme != app.chrome().theme() {
            app.set_theme(theme);
            self.redraw = true;
        }
    }

    /// Opens the live stream once the first request has had its chance to start a local
    /// server, or the stream would find nobody there and wait for its next retry.
    fn start_live(&mut self, worker: &Worker) {
        if worker.server_had_its_chance()
            && let Some(start) = self.start_live.take()
        {
            start(self.background.sender());
        }
    }

    /// Takes in everything the threads in the background sent since the last time, in the
    /// order it came.
    fn receive_all(&mut self, app: &mut App, worker: &mut Worker) {
        while let Some(msg) = self.background.try_recv() {
            self.receive(msg, app, worker);
        }
    }

    fn receive(&mut self, msg: BgMsg, app: &mut App, worker: &mut Worker) {
        match msg {
            BgMsg::Worker(response) => self.redraw |= worker.receive(response, app),
            BgMsg::Live(event) => {
                self.redraw = true;
                match on_live(app, event, worker.next_generation()) {
                    LiveAction::Nothing => {}
                    LiveAction::Health => worker.health(),
                    LiveAction::Reload => self.reloads.changed(Instant::now()),
                }
            }
            // Opened by `after_background`, once nothing holds it back.
            BgMsg::Follow(identity) => app.follow(identity),
            BgMsg::Update(checked) => {
                self.redraw = true;
                app.record_update(checked.latest, checked.at);
            }
            BgMsg::Installed(version) => {
                self.redraw = true;
                app.set_installed(version);
            }
            BgMsg::Settings(settings) => {
                self.redraw = true;
                match settings {
                    Ok(settings) => {
                        app.set_density(settings.density);
                        app.set_icons(settings.icons);
                        app.set_key_hints(settings.key_hints);
                        app.set_top_margin(settings.top_margin);
                        app.set_lang(settings.lang.as_deref());
                        app.set_author(settings.author);
                        app.set_settings(*settings.tab);
                        self.theme = *settings.theme;
                        self.terminal.ground = settings.background;
                        self.retheme(app);
                    }
                    Err(error) => {
                        app.set_status(fl!("tui-settings-reload-failed", error = error), true);
                    }
                }
            }
        }
    }

    /// Reloads for the live events, sends the worker what is due, opens the place
    /// followed, lets through the input that waited, copies what is to be copied and opens
    /// the link to open.
    fn after_background(&mut self, io: &mut impl Io, app: &mut App, worker: &mut Worker) {
        if self.reloads.due(Instant::now()) {
            worker.reload();
        }
        Self::restart_server(app, worker);
        if app.take_retheme() {
            self.retheme(app);
        }
        let quiet = self.input.elapsed();
        let refocused = self.refocused && quiet >= FOCUS_SETTLE;
        let idle = self.coloured.elapsed() >= self.colour_check && quiet >= COLOUR_CHECK;
        // Never with input waiting: it would come before the answer.
        if (refocused || idle) && !io.poll(Duration::ZERO).unwrap_or(true) {
            self.recolour(io, app, !refocused);
        }
        self.watch_exe();
        self.check_for_update(app);
        self.redraw |= worker.send_due(app);
        let (changed, reload) = app.open_resumed();
        self.redraw |= changed;
        if reload.is_some() {
            worker.reload();
        }
        let (changed, reload) = app.open_followed();
        self.redraw |= changed;
        if reload.is_some() {
            worker.reload();
        }
        if worker.resolves_places()
            && let Some(identity) = app.place_to_ask()
        {
            worker.place(identity);
        }
        if worker.take_failed() {
            self.queue.write_failed(app);
        }
        self.redraw |= self.drain(io, app, worker);
        if let Some(restart) = self.queue.upgrade_ready(worker, app) {
            self.upgrade(io, app, restart);
        }
        if let Some(text) = app.take_clipboard() {
            io.copy(text);
        }
        if let Some(url) = app.take_link_to_open()
            && let Err(e) = io.open_url(&url)
        {
            app.set_status(fl!("tui-link-open-failed", error = e.to_string()), true);
            self.redraw = true;
        }
    }

    /// Looks at the binary when the focus came back and every minute, and asks it for its
    /// version if it was replaced.
    fn watch_exe(&mut self) {
        let focused = std::mem::take(&mut self.focused);
        if let Some(watch) = &mut self.exe_watch
            && let Some(exe) = watch.poll(Instant::now(), focused)
        {
            exe_watch::spawn(
                exe.to_path_buf(),
                nudo_core::VERSION,
                self.background.sender(),
            );
        }
    }

    /// Starts the check for a newer version when one is due and none is on its way: on the
    /// first turn, and again every two hours while the TUI stays open (ADR 2026-12-18).
    fn check_for_update(&mut self, app: &mut App) {
        if let Some(check) = &self.update_check
            && app.start_update_check(check.now())
        {
            check.start(self.background.sender());
        }
    }

    /// Sends the restart of the local nudod once the server settings saved are a second old, if the worker is free.
    fn restart_server(app: &mut App, worker: &mut Worker) {
        if worker.busy() || !app.server_restart_due(Instant::now()) {
            return;
        }
        let effect = Effect::RestartLocalServer;
        let pending = write::begin(app, &effect);
        worker.write(effect, pending, app);
    }

    /// Updates nudo and nudod (for `Restart::Upgrade`) and starts nudo again, once the writes
    /// before it are safe. What the UI remembers is saved first, as the new one reads it. It
    /// comes back only if that did not work, and then the session is as it was, drafts
    /// included: the error goes to the footer.
    fn upgrade(&mut self, io: &mut impl Io, app: &mut App, restart: Restart) {
        self.save_state(io, app);
        // The program that updates must not receive mouse reports.
        io.set_mouse(false);
        let at = app.resume_point();
        let result = match restart {
            Restart::Upgrade => io.upgrade(&at),
            Restart::Relaunch => io.relaunch(&at),
        };
        if let Err(e) = result {
            app.set_status(e.localized(), true);
        }
        self.redraw = true;
    }

    /// Handles the input that can go through. Returns whether any did, which may have
    /// changed the screen.
    fn drain(&mut self, io: &mut impl Io, app: &mut App, worker: &mut Worker) -> bool {
        self.queue.drain(worker, app, |app, what| {
            // The editor must not receive mouse reports. Nothing turns capture back on
            // here: the next frame asks for it again through `set_mouse`, which only
            // writes when the state changes, so it returns to what the app wants.
            io.set_mouse(false);
            io.edit_in_editor(app, what)
        })
    }
}

#[cfg(test)]
mod unchanged_tests {
    use uuid::Uuid;

    use super::*;

    fn id(n: u128) -> TaskId {
        TaskId::from_uuid(Uuid::from_u128(n))
    }

    fn app_with(folded: &[TaskId]) -> App {
        let mut app = App::new(
            None,
            NaiveDate::from_ymd_opt(2026, 11, 27).unwrap(),
            "t".into(),
        );
        app.set_folded(folded.iter().copied());
        app
    }

    #[test]
    fn the_saved_state_is_unchanged_in_any_order_and_changed_by_any_difference() {
        let mut app = app_with(&[id(2), id(1)]);
        let saved = remembered(&app);
        assert!(unchanged(&saved, &app));
        app.set_folded([id(1), id(2)]);
        assert!(unchanged(&saved, &app), "the same set in another order");
        app.set_folded([id(1)]);
        assert!(!unchanged(&saved, &app), "unfolded");
        app.set_folded([id(1), id(2), id(3)]);
        assert!(!unchanged(&saved, &app), "folded");
        app.set_folded([id(1), id(3)]);
        assert!(!unchanged(&saved, &app), "another task, as many");
        app.set_folded([id(2), id(1)]);
        app.set_ids(!saved.ids);
        assert!(!unchanged(&saved, &app), "ids");
        app.set_ids(saved.ids);
        app.set_sidebar(!saved.sidebar);
        assert!(!unchanged(&saved, &app), "sidebar");
        app.set_sidebar(saved.sidebar);
        app.set_news_seen("0.3.0".into());
        assert!(!unchanged(&saved, &app), "news");
        app.set_news_seen(saved.last_news_seen.clone());
        app.record_update(Some("0.4.0".into()), 9);
        assert!(!unchanged(&saved, &app), "update check");
        let saved = remembered(&app);
        assert_eq!(
            (saved.last_update_check, saved.latest_version.as_str()),
            (9, "0.4.0")
        );
        assert!(unchanged(&saved, &app));
    }
}
