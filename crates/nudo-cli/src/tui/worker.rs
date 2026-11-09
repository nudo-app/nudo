//! Server work that does not hold up the screen: one thread takes requests in order and
//! answers through a channel, as [`super::live`] does with the event stream.
//!
//! The worker keeps two sides, each in an explicit state. On the reload side
//! ([`ReloadState`]) the home is found first, and then one reload is on its way at most;
//! the next one waits in [`ReloadWanted`], which also tells whether the user asked for it.
//! On the write side ([`WriteState`]) one write is on its way at most, and then the reload
//! that shows it, which counts as part of the write. The two overlap: a plain reload may
//! be on its way when a write goes out, which makes it stale (see below). Searches and the
//! subtasks of a result are two more kinds of request, one of each on its way.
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

use super::app::{self, App, Command, Live, LoadState, Modal};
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

/// The reload side. Until the home has been found once, a reload finds it first:
/// `Idle → FindingHome → Idle → Loading → Idle`; after that, `Idle → Loading → Idle`.
#[derive(Default)]
enum ReloadState {
    #[default]
    Idle,
    /// The project to start on is being found.
    FindingHome,
    Loading(ReloadInFlight),
}

impl ReloadState {
    /// Takes the reload on its way if its answer carries `generation`; it stays on its
    /// way otherwise.
    fn take_answered(&mut self, generation: u64) -> Option<ReloadInFlight> {
        match std::mem::take(self) {
            Self::Loading(reload) if reload.generation == generation => Some(reload),
            other => {
                *self = other;
                None
            }
        }
    }
}

/// Whether a reload is due, and who asked for it. It only goes up, `No → Auto → ByUser`,
/// until the reload starts or a failure drops it, so an automatic reload never takes the
/// place of a retry the user asked for.
#[derive(Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum ReloadWanted {
    #[default]
    No,
    Auto,
    /// `r` on the failure screen, which shows `Loading` while it runs.
    ByUser,
}

/// The write side: one write at a time, and the reload that shows it counts as part of
/// it. `Idle → Sending → Reloading → Idle`, or `Idle → Sending → Idle` when the write
/// fails or changes nothing.
#[derive(Default)]
enum WriteState {
    #[default]
    Idle,
    Sending {
        pending: PendingWrite,
        /// It changes something, as [`Job::writes`] tells.
        writes: bool,
    },
    /// It ended and changed something; the reload that shows it is wanted or on its way,
    /// and this follows it.
    Reloading(AfterLoad),
}

impl WriteState {
    /// Takes the write on its way, if any; the reload after one stays.
    fn take_sending(&mut self) -> Option<(PendingWrite, bool)> {
        match std::mem::take(self) {
            Self::Sending { pending, writes } => Some((pending, writes)),
            other => {
                *self = other;
                None
            }
        }
    }

    /// Ends the write whose reload has come, and returns what follows it; a write on its
    /// way stays.
    fn take_reloading(&mut self) -> Option<AfterLoad> {
        match std::mem::take(self) {
            Self::Reloading(after) => Some(after),
            other => {
                *self = other;
                None
            }
        }
    }
}

pub struct Worker {
    requests: Sender<Request>,
    responses: Receiver<Response>,
    /// What comes before the first load, until it has worked.
    find_home: Option<FindHome>,
    /// The first request has ended, or the thread is gone, so a local server has had its
    /// chance to start.
    server_had_its_chance: bool,
    reload: ReloadState,
    wanted: ReloadWanted,
    /// The number the last reload or write took. A reload's answer is current only while
    /// it is still its own.
    generation: u64,
    /// A search is on its way.
    searching: bool,
    /// The subtasks of a result are on their way.
    fetching: bool,
    write: WriteState,
    /// Why the last write, or the reload that is part of it, failed.
    failure: Option<String>,
    /// How many of them have failed.
    failures: u64,
    /// How many of them [`Self::take_failed`] has told.
    failures_told: u64,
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
            server_had_its_chance: false,
            reload: ReloadState::Idle,
            wanted: ReloadWanted::No,
            generation: 0,
            searching: false,
            fetching: false,
            write: WriteState::Idle,
            failure: None,
            failures: 0,
            failures_told: 0,
        };
        (worker, jobs, done)
    }

    /// Starts the session: finds the project to start on, then loads.
    pub fn start(&mut self, find_home: FindHome) {
        self.find_home = Some(find_home);
        self.want(ReloadWanted::Auto);
    }

    /// Asks for a reload.
    pub fn reload(&mut self) {
        self.want(ReloadWanted::Auto);
    }

    /// A reload the user asked for, which shows `Loading` on the failure screen.
    pub fn retry(&mut self) {
        self.want(ReloadWanted::ByUser);
    }

    /// Asks for a reload, keeping a retry the user asked for.
    fn want(&mut self, wanted: ReloadWanted) {
        self.wanted = self.wanted.max(wanted);
    }

    /// Asks for the version of the server.
    pub fn health(&self) {
        let _ = self.requests.send(Request::Health);
    }

    /// Sends a write. Only with [`Self::busy`] false, which [`InputQueue`] sees to.
    pub fn write(&mut self, job: Job, pending: PendingWrite, app: &mut App) {
        self.failure = None;
        let writes = job.writes();
        self.write = WriteState::Sending { pending, writes };
        if self.requests.send(Request::Job(Box::new(job))).is_err() {
            self.done(Err(gone()), app);
            return;
        }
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
        self.server_had_its_chance
    }

    /// Whether anything is on its way or about to be.
    pub fn pending(&self) -> bool {
        self.wanted != ReloadWanted::No
            || !matches!(self.reload, ReloadState::Idle)
            || self.searching
            || self.fetching
            || self.busy()
    }

    /// Whether a write or the reload that follows it has not ended.
    pub fn busy(&self) -> bool {
        !matches!(self.write, WriteState::Idle)
    }

    /// Whether something is being saved, for the notice: a job that only reads does not
    /// count, though it holds the keys like any other.
    pub fn saving(&self) -> bool {
        matches!(
            self.write,
            WriteState::Sending { writes: true, .. } | WriteState::Reloading(_)
        )
    }

    /// Whether a write has not ended; only its reload is left otherwise.
    pub fn writing(&self) -> bool {
        matches!(self.write, WriteState::Sending { .. })
    }

    /// Whether a write or its reload failed since the last time this was asked.
    pub fn take_failed(&mut self) -> bool {
        let unseen = self.failures != self.failures_told;
        self.failures_told = self.failures;
        unseen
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
        arrived |= self.start_reload(app);
        self.send_reads(app);
        arrived
    }

    /// Starts the reload that is wanted, unless one is on its way, or a write, whose
    /// reload must see it. Returns whether the screen changed.
    fn start_reload(&mut self, app: &mut App) -> bool {
        if self.wanted == ReloadWanted::No
            || !matches!(self.reload, ReloadState::Idle)
            || self.writing()
        {
            return false;
        }
        let wanted = std::mem::take(&mut self.wanted);
        // A retry the user asked for after a first load that failed. An automatic one
        // keeps the reason on screen until it works.
        let shown =
            wanted == ReloadWanted::ByUser && matches!(app.load_state, LoadState::Failed(_));
        if shown {
            app.load_state = LoadState::Loading;
        }
        self.reload = match &self.find_home {
            Some(find_home) => {
                let request = Request::FindHome(Arc::clone(find_home));
                if self.requests.send(request).is_ok() {
                    ReloadState::FindingHome
                } else {
                    ReloadState::Idle
                }
            }
            None => self.send_load(app),
        };
        shown
    }

    /// Sends the reload the app needs now, with the next generation, and returns the
    /// state that leaves.
    fn send_load(&mut self, app: &App) -> ReloadState {
        self.generation += 1;
        let load = Load::of(app);
        let request = Request::Load {
            load: load.clone(),
            first: app.load_state != LoadState::Ready,
            generation: self.generation,
        };
        if self.requests.send(request).is_err() {
            return ReloadState::Idle;
        }
        ReloadState::Loading(ReloadInFlight {
            load,
            generation: self.generation,
        })
    }

    /// The generation of the reload on its way, which its answer carries.
    #[cfg(test)]
    pub fn reload_generation(&self) -> Option<u64> {
        match &self.reload {
            ReloadState::Loading(reload) => Some(reload.generation),
            _ => None,
        }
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
        self.reload = ReloadState::Idle;
        self.server_had_its_chance = true;
        match result {
            Ok(home) => {
                self.find_home = None;
                if let Some(id) = home {
                    app.set_home(id);
                }
                self.want(ReloadWanted::Auto);
            }
            // A reload asked meanwhile is part of what failed; only `r` tries again.
            Err(why) => {
                self.wanted = ReloadWanted::No;
                app.load_state = LoadState::Failed(why);
            }
        }
    }

    fn done(&mut self, result: Result<Outcome>, app: &mut App) {
        let Some((pending, writes)) = self.write.take_sending() else {
            return;
        };
        if let Err(e) = &result {
            self.write_failed(job::failure(&pending, e, writes));
            // The screen may be behind a write that went through, or show a task moved
            // where the server did not put it.
            if job::outcome_unknown(e, writes) || pending.reorders() {
                self.want(ReloadWanted::Auto);
            }
        }
        if let Some(after) = job::finish(app, pending, result, writes) {
            self.write = WriteState::Reloading(after);
            self.want(ReloadWanted::Auto);
        }
    }

    fn write_failed(&mut self, why: String) {
        self.failure = Some(why);
        self.failures += 1;
    }

    fn loaded(&mut self, generation: u64, result: Result<Loaded>, app: &mut App) {
        // Only the answer to the reload on its way counts.
        let Some(reload) = self.reload.take_answered(generation) else {
            return;
        };
        // A write or another reload took a number after it, or the view or the page
        // changed meanwhile: this is not what the app needs now.
        if generation != self.generation || reload.load != Load::of(app) {
            self.want(ReloadWanted::Auto);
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
                if let Some(after) = self.write.take_reloading() {
                    after.apply(app);
                }
            }
            Err(e) => self.load_failed(&e, app),
        }
    }

    fn load_failed(&mut self, e: &Error, app: &mut App) {
        // The keys behind the write would read what it left, which never came. Its own
        // event will not reload either, so one more reload is asked for, once: a plain
        // one, which nothing follows.
        if self.write.take_reloading().is_some() {
            self.write_failed(e.localized());
            self.want(ReloadWanted::Auto);
        }
        app.older_page_ended();
        if app.load_state == LoadState::Ready {
            app.set_status(e.localized(), true);
        } else {
            // A reload asked meanwhile is part of what failed; only `r` tries again.
            self.wanted = ReloadWanted::No;
            app.load_state = LoadState::Failed(e.localized());
        }
    }

    /// Only a panic gets here. Nothing else will answer, so nothing can stay pending.
    /// Returns whether anything was pending.
    fn thread_gone(&mut self, app: &mut App) -> bool {
        let pending = self.pending();
        let writing = self.writing();
        if matches!(self.write, WriteState::Reloading(_)) {
            self.write_failed(gone().localized());
        }
        self.done(Err(gone()), app);
        self.server_had_its_chance = true;
        self.reload = ReloadState::Idle;
        self.wanted = ReloadWanted::No;
        self.write = WriteState::Idle;
        self.searching = false;
        self.fetching = false;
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
            message.push_str(&match &app.modal {
                // What the user pressed `enter` on and is still in the input.
                Modal::Input(input) if !input.field.text().is_empty() => {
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
