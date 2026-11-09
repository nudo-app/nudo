//! The loop that runs the TUI: draws a frame, reads the keys that came, takes in the live
//! events and the worker's answers, and waits for whatever comes next.
//!
//! What it decides is in pure functions of the app and the time ([`Timers`], [`Reloads`],
//! [`on_live`], [`handling`]); what it reads from or does to the terminal goes through
//! [`Io`], so that tests can drive it without one. Keys are read on this thread, never on
//! one of their own, which would take them from `$EDITOR`.

use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

use chrono::NaiveDate;
use nudo_core::project::ProjectIdentity;
use ratatui::crossterm::event::{Event, KeyEventKind, MouseButton, MouseEventKind};
use uuid::Uuid;

use super::app::{App, Focus, Live, LoadState, Mode};
use super::live::LiveEvent;
use super::ui;
use super::worker::{InputQueue, Worker};
use crate::error::{Error, Result};

/// Pause between reloads triggered by live events, so bursts reload once.
pub(super) const RELOAD_DEBOUNCE: Duration = Duration::from_millis(300);
/// Longest stretch of key handling between two frames.
pub(super) const FRAME_BUDGET: Duration = Duration::from_millis(50);
/// Longest wait for keys while work is on its way, so that it shows when it arrives.
pub(super) const BUSY_POLL: Duration = Duration::from_millis(30);
/// Longest wait for keys otherwise, for the new day, the spinner and the footer to expire.
pub(super) const IDLE_WAIT: Duration = Duration::from_millis(200);

/// Everything the loop reads from or does to the world outside the app: the terminal, the
/// clipboard, the editor, the file of what is remembered between runs, and the date.
pub(super) trait Io {
    /// Columns of the terminal.
    fn width(&mut self) -> Result<u16>;
    fn draw(&mut self, app: &App) -> Result<()>;
    /// Whether an event is waiting, after waiting up to `wait` for one.
    fn poll(&mut self, wait: Duration) -> Result<bool>;
    fn read(&mut self) -> Result<Event>;
    /// Turns mouse reporting on or off.
    fn set_mouse(&mut self, on: bool);
    /// Puts the text on the system clipboard.
    fn copy(&mut self, text: String);
    /// Opens the notes of the task in the editor; returns them if they changed.
    fn edit_notes(&mut self, app: &App, id: Uuid) -> Result<Option<String>>;
    /// Remembers whether the sidebar is shown, for the next run.
    fn save_sidebar(&mut self, sidebar: bool);
    /// The local date.
    fn today(&self) -> NaiveDate;
}

/// What the loop wakes up for while it waits for keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Timers {
    /// The logo is being drawn, a step every [`ui::LOGO_STEP`].
    pub animating: bool,
    /// Until the next highlight fades.
    pub highlight: Option<Duration>,
    /// Work is on its way: [`BUSY_POLL`].
    pub busy: bool,
    /// Until typing has stopped for long enough to search.
    pub search: Option<Duration>,
    /// Until `J`/`K` have stopped for long enough to save the new order.
    pub reorder: Option<Duration>,
}

impl Timers {
    pub(super) fn of(app: &App, worker: &Worker, now: Instant) -> Self {
        Timers {
            animating: app.animating(),
            highlight: app.next_expiry(now),
            busy: worker.pending(),
            search: worker.search_wait(app, now),
            reorder: worker.reorder_wait(app, now),
        }
    }

    /// How long to wait for keys: until the first timer is up, and never longer than
    /// [`IDLE_WAIT`].
    pub(super) fn wait(&self) -> Duration {
        let most = if self.animating {
            ui::LOGO_STEP
        } else {
            IDLE_WAIT
        };
        let busy = self.busy.then_some(BUSY_POLL);
        [self.highlight, busy, self.search, self.reorder]
            .into_iter()
            .flatten()
            .fold(most, Duration::min)
    }
}

/// The reloads that live events ask for: at most one every [`RELOAD_DEBOUNCE`], so that a
/// burst reloads once. A reload for another reason (a command, a new day) counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Reloads {
    /// The server announced a change that no reload has asked for yet.
    dirty: bool,
    /// When the last reload was asked for.
    last: Instant,
}

impl Reloads {
    pub(super) fn new(now: Instant) -> Self {
        Reloads {
            dirty: false,
            last: now,
        }
    }

    /// The server announced a change.
    pub(super) fn changed(&mut self) {
        self.dirty = true;
    }

    /// A reload was asked for another reason, which shows the changes too.
    pub(super) fn reloaded(&mut self, now: Instant) {
        self.last = now;
    }

    /// Whether to reload now for the changes announced; if so, it counts as asked.
    pub(super) fn due(&mut self, now: Instant) -> bool {
        if !self.dirty || now.saturating_duration_since(self.last) < RELOAD_DEBOUNCE {
            return false;
        }
        self.dirty = false;
        self.last = now;
        true
    }
}

/// What a live event asks of the loop once the app has taken it in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum LiveAction {
    Nothing,
    /// Ask the server for its version.
    Health,
    /// Reload, when [`Reloads`] lets it.
    Reload,
}

/// Takes a live event into the app. `reload_includes` tells whether the reload on its way
/// already shows this session's own write of a task (see [`Worker::reload_includes`]).
pub(super) fn on_live(
    app: &mut App,
    event: LiveEvent,
    reload_includes: impl FnOnce(&App, Uuid) -> bool,
) -> LiveAction {
    match event {
        LiveEvent::Connected => {
            app.live = Live::Connected;
            // On every connection: it may be a new server after a deploy.
            LiveAction::Health
        }
        LiveEvent::Disconnected(why) => {
            app.live = Live::Offline(why);
            app.server_version = None;
            LiveAction::Nothing
        }
        LiveEvent::Changed => LiveAction::Reload,
        LiveEvent::Task(change) => {
            if reload_includes(app, change.id) {
                return LiveAction::Nothing;
            }
            app.queue_change(change);
            LiveAction::Reload
        }
    }
}

/// What an event from the terminal asks of the loop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Handling {
    /// Nothing: pointer moves come by the hundred and mean nothing.
    Ignore,
    /// A new frame, as the screen may change (a resize), and nothing else.
    Redraw,
    /// A new frame, and a place in the [`InputQueue`].
    Queue,
}

pub(super) fn handling(event: &Event) -> Handling {
    match event {
        // Clicks reach the panels, dragging selects text in the detail and the wheel
        // scrolls the panel under the pointer.
        Event::Mouse(mouse) => match mouse.kind {
            MouseEventKind::Down(MouseButton::Left)
            | MouseEventKind::Drag(MouseButton::Left)
            | MouseEventKind::Up(MouseButton::Left)
            | MouseEventKind::ScrollUp
            | MouseEventKind::ScrollDown => Handling::Queue,
            _ => Handling::Ignore,
        },
        Event::Paste(_) => Handling::Queue,
        Event::Key(key) if key.kind == KeyEventKind::Press => Handling::Queue,
        _ => Handling::Redraw,
    }
}

/// Whether mouse reporting is on. Captured, clicks reach the panels and the wheel arrives
/// as mouse events, which scroll the panel under the pointer. Inputs, popups and the
/// screens before the data leave it off: there the terminal turns the wheel into arrow
/// keys, and text can be selected without the terminal's bypass modifier.
pub(super) fn wants_mouse(app: &App) -> bool {
    app.mode == Mode::Normal && app.load_state == LoadState::Ready
}

/// Whether the sidebar is on screen: in its column, or over the whole width while it has
/// the focus.
pub(super) fn sidebar_visible(app: &App) -> bool {
    if app.sidebar_fits {
        app.sidebar
    } else {
        app.focus == Focus::Sidebar
    }
}

/// Runs the TUI until the user leaves. `live` opens the stream of live events; `followed`
/// brings the places that `--follow` reads.
pub(super) fn event_loop(
    io: &mut impl Io,
    app: &mut App,
    worker: &mut Worker,
    live: impl FnOnce() -> Receiver<LiveEvent>,
    followed: Option<Receiver<ProjectIdentity>>,
) -> Result<()> {
    // Sooner than the first wait for keys.
    worker.poll(app);
    let mut state = LoopState {
        start_live: Some(live),
        live: None,
        followed,
        reloads: Reloads::new(Instant::now()),
        redraw: true,
        sidebar: app.sidebar,
        queue: InputQueue::default(),
    };
    while !app.quit {
        state.save_sidebar(io, app);
        state.start_frame(io, app, worker)?;
        state.read_input(io, app, worker)?;
        state.take_live(app, worker);
        state.after_input(io, app, worker);
    }
    // Keys wait for the writes before them, so none is on its way by now.
    match state.queue.parting_failure(app) {
        Some(failure) => Err(Error::Terminal(failure)),
        None => Ok(()),
    }
}

/// What the loop keeps from one turn to the next.
struct LoopState<F> {
    /// Opens the live stream. Once the first request has had its chance to start a local
    /// server, or the stream would find nobody there and wait for its next retry.
    start_live: Option<F>,
    live: Option<Receiver<LiveEvent>>,
    followed: Option<Receiver<ProjectIdentity>>,
    reloads: Reloads,
    /// Drawing builds every row, so it only happens when something changed.
    redraw: bool,
    /// Whether the sidebar is shown, as last saved.
    sidebar: bool,
    queue: InputQueue,
}

impl<F: FnOnce() -> Receiver<LiveEvent>> LoopState<F> {
    /// Saved as soon as it changes, so that it survives the UI being killed.
    fn save_sidebar(&mut self, io: &mut impl Io, app: &App) {
        if app.sidebar != self.sidebar {
            self.sidebar = app.sidebar;
            io.save_sidebar(self.sidebar);
        }
    }

    /// Brings the app up to date with the terminal, the worker and the clock, and draws it
    /// if anything changed.
    fn start_frame(&mut self, io: &mut impl Io, app: &mut App, worker: &mut Worker) -> Result<()> {
        app.sidebar_fits = io.width()? >= ui::SIDEBAR_MIN_WIDTH;
        app.set_work(worker.pending(), worker.saving(), Instant::now());
        let day = app.today;
        let sidebar_visible = sidebar_visible(app);
        self.redraw |= app.tick(Instant::now(), io.today(), sidebar_visible);
        if app.today != day {
            // The overdue counts of the sidebar come from the server for the new day.
            worker.reload();
            self.reloads.reloaded(Instant::now());
            self.redraw = true;
        }
        io.set_mouse(wants_mouse(app));
        if std::mem::take(&mut self.redraw) {
            io.draw(app)?;
        }
        Ok(())
    }

    /// Every pending event before the next frame: a mouse wheel with inertia sends arrow
    /// keys faster than a frame per key could keep up with. Batches still end every
    /// [`FRAME_BUDGET`], so the list keeps moving while the keys come.
    fn read_input(&mut self, io: &mut impl Io, app: &mut App, worker: &mut Worker) -> Result<()> {
        let mut wait = Timers::of(app, worker, Instant::now()).wait();
        let mut batch = None;
        while !app.quit
            && batch.is_none_or(|start: Instant| start.elapsed() < FRAME_BUDGET)
            && io.poll(wait)?
        {
            wait = Duration::ZERO;
            batch.get_or_insert_with(Instant::now);
            let event = io.read()?;
            match handling(&event) {
                Handling::Ignore => {}
                Handling::Redraw => self.redraw = true,
                Handling::Queue => {
                    self.redraw = true;
                    self.queue.push(event, worker, app);
                    self.drain(io, app, worker);
                }
            }
        }
        Ok(())
    }

    /// Takes in the live events that came, once the stream is open.
    fn take_live(&mut self, app: &mut App, worker: &mut Worker) {
        if self.live.is_none() && worker.server_had_its_chance() {
            self.live = self.start_live.take().map(|start| start());
        }
        let Some(live) = &self.live else {
            return;
        };
        while let Ok(event) = live.try_recv() {
            self.redraw = true;
            match on_live(app, event, |app, id| worker.reload_includes(app, id)) {
                LiveAction::Nothing => {}
                LiveAction::Health => worker.health(),
                LiveAction::Reload => self.reloads.changed(),
            }
        }
    }

    /// Reloads for the live events, takes in the worker's answers and the places followed,
    /// lets through the input that waited for them, and copies what is to be copied.
    fn after_input(&mut self, io: &mut impl Io, app: &mut App, worker: &mut Worker) {
        if self.reloads.due(Instant::now()) {
            worker.reload();
        }
        self.redraw |= worker.poll(app);
        if let Some(followed) = &self.followed {
            while let Ok(identity) = followed.try_recv() {
                app.follow(identity);
            }
        }
        let (changed, reload) = app.open_followed();
        self.redraw |= changed;
        if reload.is_some() {
            worker.reload();
        }
        if worker.take_failed() {
            self.queue.write_failed(app);
        }
        self.redraw |= self.drain(io, app, worker);
        if let Some(text) = app.take_clipboard() {
            io.copy(text);
        }
    }

    /// Handles the input that can go through. Returns whether any did, which may have
    /// changed the screen.
    fn drain(&mut self, io: &mut impl Io, app: &mut App, worker: &mut Worker) -> bool {
        let drained = self
            .queue
            .drain(worker, app, |app, id| io.edit_notes(app, id));
        // Commands reload on their own.
        if drained.commands {
            self.reloads.reloaded(Instant::now());
        }
        drained.events
    }
}
