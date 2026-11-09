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

use super::anim;
use super::app::{App, Focus, Live, Modal};
use super::frame_map::FrameMap;
use super::live::LiveEvent;
use super::view;
use super::worker::{InputQueue, Worker};
use crate::error::{Error, Result};

/// How long live notices have to stop before they reload, so that a burst reloads once.
pub(super) const RELOAD_DEBOUNCE: Duration = Duration::from_millis(300);
/// Longest wait for that reload after the first notice it is for, so that a client that
/// writes without pause cannot keep the screen stale.
pub(super) const RELOAD_CAP: Duration = Duration::from_secs(1);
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
    /// Draws a frame of `app` and returns what it drew, for [`App::drawn`].
    fn draw(&mut self, app: &App) -> Result<FrameMap>;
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
}

impl Timers {
    pub(super) fn of(app: &App, worker: &Worker, reloads: &Reloads, now: Instant) -> Self {
        Timers {
            animating: app.animating(),
            highlight: app.next_expiry(now),
            busy: worker.pending(),
            search: worker.search_wait(app, now),
            reorder: worker.reorder_wait(app, now),
            reload: reloads.wait(now),
        }
    }

    /// How long to wait for keys: until the first timer is up, and never longer than
    /// [`IDLE_WAIT`].
    pub(super) fn wait(&self) -> Duration {
        let most = if self.animating {
            anim::LOGO_STEP
        } else {
            IDLE_WAIT
        };
        let busy = self.busy.then_some(BUSY_POLL);
        [self.highlight, busy, self.search, self.reorder, self.reload]
            .into_iter()
            .flatten()
            .fold(most, Duration::min)
    }
}

/// The reload that live notices ask for: once they have stopped for [`RELOAD_DEBOUNCE`],
/// and no later than [`RELOAD_CAP`] after the first of them, so that a burst reloads once
/// (ADR 0026). Reloads for other reasons, after a write or on a new day, go on their own.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(super) struct Reloads {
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
    pub(super) fn changed(&mut self, now: Instant) {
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
    pub(super) fn wait(&self, now: Instant) -> Option<Duration> {
        let Notices { first, last } = self.waiting?;
        let due = (last + RELOAD_DEBOUNCE).min(first + RELOAD_CAP);
        Some(due.saturating_duration_since(now))
    }

    /// Whether to reload now for the waiting notices; if so, they count as asked for.
    pub(super) fn due(&mut self, now: Instant) -> bool {
        let due = self.wait(now).is_some_and(|left| left.is_zero());
        if due {
            self.waiting = None;
        }
        due
    }
}

/// What a live event asks of the loop once the app has taken it in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum LiveAction {
    Nothing,
    /// Ask the server for its version.
    Health,
    /// Reload, once [`Reloads`] says it is due.
    Reload,
}

/// Takes a live event into the app. The live stream leaves out this session's own events,
/// so every change it brings is someone else's; it is highlighted once the reload of
/// generation `shown_by` has landed ([`Worker::next_generation`]).
pub(super) fn on_live(app: &mut App, event: LiveEvent, shown_by: u64) -> LiveAction {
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
    *app.modal() == Modal::None && app.session().is_ready()
}

/// Whether the sidebar is on screen: in its column, or over the whole width while it has
/// the focus.
pub(super) fn sidebar_visible(app: &App) -> bool {
    if app.chrome().sidebar_fits() {
        app.chrome().sidebar()
    } else {
        app.focus() == Focus::Sidebar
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
        reloads: Reloads::default(),
        redraw: true,
        sidebar: app.chrome().sidebar(),
        queue: InputQueue::default(),
    };
    while !app.session().quitting() {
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
        if app.chrome().sidebar() != self.sidebar {
            self.sidebar = app.chrome().sidebar();
            io.save_sidebar(self.sidebar);
        }
    }

    /// Brings the app up to date with the terminal, the worker and the clock, and draws it
    /// if anything changed.
    fn start_frame(&mut self, io: &mut impl Io, app: &mut App, worker: &mut Worker) -> Result<()> {
        app.set_sidebar_fits(io.width()? >= view::SIDEBAR_MIN_WIDTH);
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
        let mut wait = Timers::of(app, worker, &self.reloads, Instant::now()).wait();
        let mut batch = None;
        while !app.session().quitting()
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
            match on_live(app, event, worker.next_generation()) {
                LiveAction::Nothing => {}
                LiveAction::Health => worker.health(),
                LiveAction::Reload => self.reloads.changed(Instant::now()),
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
        self.queue
            .drain(worker, app, |app, id| io.edit_notes(app, id))
    }
}
