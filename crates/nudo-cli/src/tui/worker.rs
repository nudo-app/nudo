//! Server work that does not hold up the screen: one thread takes requests in order and
//! answers through a channel, as [`super::live`] does with the event stream.
//!
//! Reloads coalesce: at most one is on its way and one more is wanted, which reads the
//! state of the app at the moment it starts.
//!
//! Every reload and every write takes the next number of one counter, the *generation*
//! (ADR 0026). A reload's answer is applied only if no reload or write has taken a number
//! since, and the view still needs what it asked for; otherwise it is dropped and another
//! one is wanted. A change announced by another client waits for the first reload that
//! is sure to show it, [`Worker::next_generation`]. The events of this session's own
//! writes never get here (see [`super::live`]): the reload after each write shows it.
//!
//! Searches keep to the same idea: one on its way, and whatever the app needs when it ends
//! goes next, so typing never leaves a queue of old queries behind.
//!
//! Writes go one at a time. A key reads the state the previous one left: postponing twice
//! counts from the new date, undoing reverts the last change. So keys that may write wait
//! in [`InputQueue`] until the write before them and its reload have ended; moving around and
//! typing go ahead.
//!
//! `J`/`K` move the task on screen at once and write nothing; the new place goes to the
//! server as one write once the presses stop (see [`App::reorder_due`]), or before a key
//! that writes or quits, so that it reads the order the user sees.
//!
//! A request cannot be cancelled, so with a server that does not answer a write holds the
//! queue for as long as the request lasts. `q` and a first `ctrl+c` wait for it; a second
//! `ctrl+c` leaves at once and tells on the way out that the outcome of the write is
//! unknown. Either way the parting message names the keys that would have written and
//! never went. The worker thread dies with the process.

use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::time::{Duration, Instant};

use nudo_core::model::Task;
use ratatui::crossterm::event::Event;
use uuid::Uuid;

use super::app::{self, App, Command, Live, LoadState, Mode};
use super::job::{self, AfterLoad, Job, Load, Loaded, Outcome, PendingWrite, Search};
use crate::client::Client;
use crate::error::{Error, Result};

/// Finds the project to start on, if any, or says in words why it could not.
pub type FindHome = Arc<dyn Fn(&Client) -> std::result::Result<Option<Uuid>, String> + Send + Sync>;

pub(super) enum Request {
    FindHome(FindHome),
    /// `first` when the app has no data yet, so the server may need starting.
    Load {
        load: Load,
        first: bool,
        generation: u64,
    },
    Job(Box<Job>),
    Search(Search),
    Subtasks(Uuid),
    Health,
}

#[derive(Debug)]
pub(super) enum Response {
    Home(std::result::Result<Option<Uuid>, String>),
    /// The answer to the reload of that generation.
    Loaded {
        generation: u64,
        result: Box<Result<Loaded>>,
    },
    Done(Box<Result<Outcome>>),
    Found(Search, Box<Result<Vec<Task>>>),
    Subtasks(Uuid, Box<Result<Vec<Task>>>),
    /// The version of the server, if it answered.
    Health(Option<String>),
}

struct ReloadInFlight {
    load: Load,
    generation: u64,
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "the request flags are states of one machine; WorkerState enum in #419"
)]
pub struct Worker {
    requests: Sender<Request>,
    responses: Receiver<Response>,
    /// What comes before the first load, until it has worked.
    find_home: Option<FindHome>,
    /// It is on its way.
    finding: bool,
    /// It has answered once, so a local server has had its chance to start.
    found: bool,
    reload_in_flight: Option<ReloadInFlight>,
    /// The number the last reload or write took. A reload's answer is current only while
    /// it is still its own.
    generation: u64,
    /// A search is on its way.
    searching: bool,
    /// The subtasks of a result are on their way.
    fetching: bool,
    wanted: bool,
    /// The pending reload was asked by the user.
    asked: bool,
    /// The write on its way.
    writing: Option<PendingWrite>,
    /// The write on its way changes something, as [`Job::writes`] tells.
    writes: bool,
    /// What follows the reload after a write; it counts as part of the write.
    after: Option<AfterLoad>,
    /// Why the last write, or the reload that is part of it, failed.
    failure: Option<String>,
    /// How many of them have failed.
    failures: u64,
    /// One failed since the last time anyone asked.
    failed: bool,
}

impl Worker {
    pub fn spawn(client: Client) -> Self {
        let (worker, requests, responses) = Self::channels();
        std::thread::spawn(move || serve(&client, &requests, &responses));
        worker
    }

    /// A worker, and the ends of its channels that the thread takes.
    pub(super) fn channels() -> (Self, Receiver<Request>, Sender<Response>) {
        let (requests, jobs) = mpsc::channel();
        let (done, responses) = mpsc::channel();
        let worker = Worker {
            requests,
            responses,
            find_home: None,
            finding: false,
            found: false,
            reload_in_flight: None,
            generation: 0,
            searching: false,
            fetching: false,
            wanted: false,
            asked: false,
            writing: None,
            writes: false,
            after: None,
            failure: None,
            failures: 0,
            failed: false,
        };
        (worker, jobs, done)
    }

    /// Starts the session: finds the project to start on, then loads.
    pub fn start(&mut self, find_home: FindHome) {
        self.find_home = Some(find_home);
        self.wanted = true;
    }

    /// Asks for a reload.
    pub fn reload(&mut self) {
        self.wanted = true;
    }

    /// A reload the user asked for, which shows `Loading` on the failure screen.
    pub fn retry(&mut self) {
        self.wanted = true;
        self.asked = true;
    }

    /// Asks for the version of the server.
    pub fn health(&self) {
        let _ = self.requests.send(Request::Health);
    }

    /// Sends a write. Only with [`Self::busy`] false, which [`InputQueue`] sees to.
    pub fn write(&mut self, job: Job, pending: PendingWrite, app: &mut App) {
        self.failure = None;
        self.writes = job.writes();
        if self.requests.send(Request::Job(Box::new(job))).is_err() {
            self.writing = Some(pending);
            self.done(Err(gone()), app);
            return;
        }
        self.writing = Some(pending);
        // A reload on its way may have read before the write: it is stale. Any job counts,
        // even one that only reads, as asking to delete an empty project deletes it.
        self.generation += 1;
    }

    /// The generation of the first reload sure to show a change announced now: the next
    /// one to be sent. One on its way may have read before the change.
    pub fn next_generation(&self) -> u64 {
        self.generation + 1
    }

    /// Whether the first request has ended, which may have started a local server.
    pub fn server_had_its_chance(&self) -> bool {
        self.found
    }

    /// Whether anything is on its way or about to be.
    pub fn pending(&self) -> bool {
        self.wanted
            || self.finding
            || self.searching
            || self.fetching
            || self.reload_in_flight.is_some()
            || self.busy()
    }

    /// Whether a write or the reload that follows it has not ended.
    pub fn busy(&self) -> bool {
        self.writing.is_some() || self.after.is_some()
    }

    /// Whether something is being saved, for the notice: a job that only reads does not
    /// count, though it holds the keys like any other.
    pub fn saving(&self) -> bool {
        (self.writing.is_some() && self.writes) || self.after.is_some()
    }

    /// Whether a write has not ended; only its reload is left otherwise.
    pub fn writing(&self) -> bool {
        self.writing.is_some()
    }

    /// Whether a write or its reload failed since the last time this was asked.
    pub fn take_failed(&mut self) -> bool {
        std::mem::take(&mut self.failed)
    }

    /// Takes in what has arrived and starts the reload that is due. Returns whether
    /// anything arrived, which means the screen may have changed.
    pub fn poll(&mut self, app: &mut App) -> bool {
        let mut arrived = false;
        loop {
            match self.responses.try_recv() {
                Ok(response) => {
                    arrived = true;
                    self.receive(response, app);
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    arrived |= self.thread_gone(app);
                    break;
                }
            }
        }
        // After a write, whose reload must see it.
        if self.wanted && !self.finding && self.reload_in_flight.is_none() && self.writing.is_none()
        {
            self.wanted = false;
            let asked = std::mem::take(&mut self.asked);
            // A retry the user asked for after a first load that failed. An automatic
            // one keeps the reason on screen until it works.
            if asked && matches!(app.load_state, LoadState::Failed(_)) {
                app.load_state = LoadState::Loading;
                arrived = true;
            }
            if let Some(find_home) = &self.find_home {
                self.finding = self
                    .requests
                    .send(Request::FindHome(Arc::clone(find_home)))
                    .is_ok();
            } else {
                self.send_load(app);
            }
        }
        self.send_reads(app);
        arrived
    }

    /// Sends the reload the app needs now, with the next generation.
    fn send_load(&mut self, app: &App) {
        self.generation += 1;
        let load = Load::of(app);
        let request = Request::Load {
            load: load.clone(),
            first: app.load_state != LoadState::Ready,
            generation: self.generation,
        };
        if self.requests.send(request).is_ok() {
            self.reload_in_flight = Some(ReloadInFlight {
                load,
                generation: self.generation,
            });
        }
    }

    /// The generation of the reload on its way, which its answer carries.
    #[cfg(test)]
    pub fn reload_generation(&self) -> Option<u64> {
        self.reload_in_flight
            .as_ref()
            .map(|reload| reload.generation)
    }

    /// How long until the search that is due can go out. Nothing while one is on its way:
    /// the next one waits for that answer, which the busy poll picks up.
    pub fn search_wait(&self, app: &App, now: Instant) -> Option<Duration> {
        let at = app.search_at.filter(|_| !self.searching)?;
        Some(at.saturating_duration_since(now))
    }

    /// How long until the move made with `J`/`K` that is due can go out. Nothing while the
    /// worker is busy: it waits for that to end, which the busy poll picks up.
    pub fn reorder_wait(&self, app: &App, now: Instant) -> Option<Duration> {
        if self.busy() {
            return None;
        }
        app.reorder_wait(now)
    }

    /// Starts the search and the subtasks that are due, one of each at a time.
    fn send_reads(&mut self, app: &mut App) {
        if !self.searching
            && let Some(search) = app.search_due(Instant::now())
        {
            self.searching = self.requests.send(Request::Search(search)).is_ok();
            app.search_sent();
        }
        if !self.fetching
            && let Some(id) = app.subtasks_wanted()
        {
            self.fetching = self.requests.send(Request::Subtasks(id)).is_ok();
            if !self.fetching {
                app.subtasks_ended(id, Err(gone()));
            }
        }
    }

    fn receive(&mut self, response: Response, app: &mut App) {
        match response {
            Response::Home(result) => self.found_home(result, app),
            Response::Loaded { generation, result } => self.loaded(generation, *result, app),
            Response::Done(result) => self.done(*result, app),
            Response::Found(search, result) => {
                self.searching = false;
                app.search_ended(search, *result);
            }
            Response::Subtasks(id, result) => {
                self.fetching = false;
                app.subtasks_ended(id, *result);
            }
            Response::Health(version) => {
                // Late for a connection that is gone.
                if app.live == Live::Connected {
                    app.server_version = version;
                }
            }
        }
    }

    fn found_home(&mut self, result: std::result::Result<Option<Uuid>, String>, app: &mut App) {
        self.finding = false;
        self.found = true;
        match result {
            Ok(home) => {
                self.find_home = None;
                if let Some(id) = home {
                    app.set_home(id);
                }
                self.wanted = true;
            }
            // A reload asked meanwhile is part of what failed; only `r` tries again.
            Err(why) => {
                self.wanted = false;
                app.load_state = LoadState::Failed(why);
            }
        }
    }

    fn done(&mut self, result: Result<Outcome>, app: &mut App) {
        let Some(pending) = self.writing.take() else {
            return;
        };
        if let Err(e) = &result {
            self.write_failed(job::failure(&pending, e, self.writes));
            // The screen may be behind a write that went through, or show a task moved
            // where the server did not put it.
            self.wanted |= job::outcome_unknown(e, self.writes) || pending.reorders();
        }
        self.after = job::finish(app, pending, result, self.writes);
        if self.after.is_some() {
            self.wanted = true;
        }
    }

    fn write_failed(&mut self, why: String) {
        self.failure = Some(why);
        self.failures += 1;
        self.failed = true;
    }

    fn loaded(&mut self, generation: u64, result: Result<Loaded>, app: &mut App) {
        // Only the answer to the reload on its way counts.
        let Some(reload) = self
            .reload_in_flight
            .take_if(|reload| reload.generation == generation)
        else {
            return;
        };
        // A write or another reload took a number after it, or the view or the page
        // changed meanwhile: this is not what the app needs now.
        if generation != self.generation || reload.load != Load::of(app) {
            self.wanted = true;
            return;
        }
        match result {
            Ok(loaded) => {
                if app.load_state != LoadState::Ready {
                    app.go_home();
                }
                loaded.apply(app);
                app.load_state = LoadState::Ready;
                app.apply_changes(generation, Instant::now());
                if let Some(after) = self.after.take() {
                    after.apply(app);
                }
            }
            Err(e) => {
                // The keys behind the write would read what it left, which never came. Its
                // own event will not reload either, so one more reload is asked for, once:
                // it has no `after`.
                if self.after.take().is_some() {
                    self.write_failed(e.localized());
                    self.wanted = true;
                }
                app.older_page_ended();
                if app.load_state == LoadState::Ready {
                    app.set_status(e.localized(), true);
                } else {
                    // A reload asked meanwhile is part of what failed; only `r` tries again.
                    self.wanted = false;
                    app.load_state = LoadState::Failed(e.localized());
                }
            }
        }
    }

    /// Only a panic gets here. Nothing else will answer, so nothing can stay pending.
    /// Returns whether anything was pending.
    fn thread_gone(&mut self, app: &mut App) -> bool {
        let pending = self.pending();
        let writing = self.writing.is_some();
        if self.writing.is_none() && self.after.is_some() {
            self.write_failed(gone().localized());
        }
        self.done(Err(gone()), app);
        self.finding = false;
        self.found = true;
        self.reload_in_flight = None;
        self.searching = false;
        self.fetching = false;
        self.wanted = false;
        self.after = None;
        if app.load_state != LoadState::Ready {
            app.load_state = LoadState::Stopped(gone().localized());
        } else if pending && !writing {
            // A write in flight was told by `done`, naming the task if it was an add.
            app.set_status(gone().localized(), true);
        }
        pending
    }
}

fn gone() -> Error {
    Error::Transport(fl!("tui-error-worker"))
}

/// Ends when the app is gone.
pub(super) fn serve(client: &Client, requests: &Receiver<Request>, responses: &Sender<Response>) {
    for request in requests {
        let response = match request {
            Request::FindHome(find_home) => {
                // A retry is a chance for a server that could not start before.
                client.may_start_again();
                Response::Home(find_home(client))
            }
            Request::Load {
                load,
                first,
                generation,
            } => {
                // The home may have been found before the local server went down, so
                // a retry of the first load is a chance to start it again.
                if first {
                    client.may_start_again();
                }
                let result = Box::new(load.run(client));
                Response::Loaded { generation, result }
            }
            Request::Job(job) => Response::Done(Box::new(job.run(client))),
            Request::Search(search) => {
                let result = search.run(client);
                Response::Found(search, Box::new(result))
            }
            Request::Subtasks(id) => Response::Subtasks(id, Box::new(job::subtasks(client, id))),
            Request::Health => Response::Health(client.health().ok().map(|health| health.version)),
        };
        if responses.send(response).is_err() {
            return;
        }
    }
}

/// Keys, pastes and clicks in the order they came. They go through as soon as they can, and once
/// one has to wait the ones behind it wait too, or they would act on another task.
#[derive(Default)]
pub struct InputQueue {
    events: VecDeque<Waiting>,
    /// Why a write failed after the key that ended the session was pressed, so with
    /// nobody looking at the footer.
    unseen: Option<String>,
    /// A second `ctrl+c` came while a write was on its way: leave without waiting for it.
    abandon: bool,
    /// A key that would have written was dropped after a failure or by leaving at once,
    /// so something the user asked for was never sent.
    dropped: bool,
}

struct Waiting {
    event: Event,
    /// How many writes had failed when it came.
    failures: u64,
    /// When it came, so that a click queued behind a save still tells a double click.
    at: Instant,
}

impl InputQueue {
    pub fn push(&mut self, event: Event, worker: &Worker, app: &App) {
        // A click acts on the frame the user sees, so none is held for later.
        if matches!(event, Event::Mouse(_)) && app.load_state != LoadState::Ready {
            return;
        }
        // While the first data loads, keys are held and run once it arrives. If the
        // load failed there is nothing to act on, so only the way out and `r` stay.
        if app.load_state.is_failed()
            && !matches!(&event, Event::Key(key) if app.key_works_at_start(*key))
        {
            return;
        }
        // `ctrl+c` always acts, so it must not wait behind keys held for the first data.
        // Once ready, keys queued behind a save stay: quitting waits for the save and
        // they are part of it.
        if app.load_state == LoadState::Loading
            && matches!(&event, Event::Key(key) if app::is_interrupt(*key))
        {
            self.events.clear();
        }
        // The user is stuck behind a write that does not end.
        if worker.writing()
            && matches!(&event, Event::Key(key) if app::is_interrupt(*key))
            && self
                .events
                .iter()
                .any(|waiting| matches!(&waiting.event, Event::Key(key) if app::is_interrupt(*key)))
        {
            self.abandon = true;
            self.unseen = Some(fl!("tui-write-unknown"));
            self.dropped |= app.reorder_pending()
                || self
                    .events
                    .iter()
                    .any(|waiting| may_write(&waiting.event, app));
            self.events.clear();
            return;
        }
        self.events.push_back(Waiting {
            event,
            failures: worker.failures,
            at: Instant::now(),
        });
    }

    /// Handles what can go through. `edit_notes` opens the editor and returns the notes
    /// if they changed. Returns whether any event was handled, so the screen may have
    /// changed.
    pub fn drain(
        &mut self,
        worker: &mut Worker,
        app: &mut App,
        mut edit_notes: impl FnMut(&App, Uuid) -> Result<Option<String>>,
    ) -> bool {
        if self.abandon {
            app.quit = true;
            return true;
        }
        let mut handled = false;
        // The first load failed: what was held while it ran has nothing to act on.
        if app.load_state.is_failed() {
            self.events.retain(
                |waiting| matches!(&waiting.event, Event::Key(key) if app.key_works_at_start(*key)),
            );
        }
        while !app.quit {
            if !worker.busy() {
                // A key that writes or quits goes after the moves made with `J`/`K`.
                if self
                    .events
                    .front()
                    .is_some_and(|waiting| needs_reorders(&waiting.event, app))
                {
                    app.flush_reorders(Instant::now());
                }
                if let Some(command) = app.reorder_due(Instant::now()) {
                    self.send(command, worker, app, &mut edit_notes);
                    continue;
                }
            }
            let Some(waiting) = self.events.front() else {
                break;
            };
            if must_wait(&waiting.event, worker, app) {
                break;
            }
            let Waiting {
                event,
                failures,
                at,
            } = self.events.pop_front().expect("just seen");
            handled = true;
            let command = match event {
                Event::Key(key) => app.handle_key(key),
                Event::Paste(text) => {
                    app.handle_paste(&text);
                    None
                }
                Event::Mouse(mouse) => app.handle_mouse(mouse, at),
                _ => None,
            };
            if app.quit && worker.failures > failures {
                self.unseen.clone_from(&worker.failure);
            }
            match command {
                // Reloads coalesce: a held key going through the views asks for many.
                Some(Command::Reload) => {
                    if matches!(app.load_state, LoadState::Failed(_)) {
                        worker.retry();
                    } else {
                        worker.reload();
                    }
                }
                Some(command) => self.send(command, worker, app, &mut edit_notes),
                None => {}
            }
        }
        handled
    }

    /// Sends a command that may write. Only with [`Worker::busy`] false.
    fn send(
        &mut self,
        command: Command,
        worker: &mut Worker,
        app: &mut App,
        edit_notes: impl FnOnce(&App, Uuid) -> Result<Option<String>>,
    ) {
        let pending = job::begin(app, &command);
        match job::prepare(app, command, edit_notes) {
            Ok(job) => {
                worker.write(job, pending, app);
                // It may have failed without leaving, with the thread gone.
                if worker.take_failed() {
                    self.write_failed(app);
                }
            }
            Err(e) => drop(job::finish(app, pending, Err(e), true)),
        }
    }

    /// A write or its reload failed: what was typed after it counted on it, and retrying each
    /// against a server that does not answer would take a timeout per key. Only the way
    /// out stays: `ctrl+c`, or a key that quits now and is next, as behind other keys it
    /// may have been meant as text for an input they open. The moves made with `J`/`K` and
    /// not sent yet go too, and their tasks go back to where they were.
    pub fn write_failed(&mut self, app: &mut App) {
        let mut first = true;
        let mut dropped = false;
        self.events.retain(|waiting| {
            let keep = matches!(
                &waiting.event,
                Event::Key(key) if app::is_interrupt(*key) || (first && app.key_quits(*key))
            );
            first = false;
            dropped |= !keep && may_write(&waiting.event, app);
            keep
        });
        let dropped = app.drop_reorders() || dropped;
        // Each failure starts over: what an earlier one dropped was in plain sight.
        self.dropped = dropped;
    }

    /// What the app should say on the way out, if anything: why a write failed with nobody
    /// looking, or that the outcome of one is unknown, and what was never sent.
    pub fn parting_failure(&self, app: &App) -> Option<String> {
        let mut message = self.unseen.clone()?;
        if self.dropped {
            message.push('\n');
            message.push_str(&match &app.mode {
                // What the user pressed `enter` on and is still in the input.
                Mode::Input(input) if !input.field.text().is_empty() => {
                    fl!("tui-error-unsent-text", text = input.field.text())
                }
                _ => fl!("tui-error-unsent"),
            });
        }
        Some(message)
    }

    #[cfg(test)]
    pub fn waiting(&self) -> usize {
        self.events.len()
    }
}

/// Whether the event is a key that would write as things are now.
fn may_write(event: &Event, app: &App) -> bool {
    matches!(event, Event::Key(key) if app.key_may_write(*key))
}

/// Whether the event is a key that must find the moves made with `J`/`K` on the server:
/// one that writes, or one that leaves.
fn needs_reorders(event: &Event, app: &App) -> bool {
    matches!(event, Event::Key(key) if app.key_may_write(*key) || app.key_quits(*key))
}

fn must_wait(event: &Event, worker: &Worker, app: &App) -> bool {
    // Before the first data, only a quit or `r` at the front acts; behind a held key it
    // may be text for an input that key opens.
    if app.load_state != LoadState::Ready {
        return !matches!(event, Event::Key(key) if app.key_works_at_start(*key));
    }
    let Event::Key(key) = event else {
        return false;
    };
    if !worker.busy() {
        return false;
    }
    // Leaving needs no reload, only that the write is safe, and that the moves made with
    // `J`/`K` have gone, which waits for the worker to be free.
    if app.key_quits(*key) {
        return worker.writing() || app.reorder_pending();
    }
    app.key_may_write(*key)
}
