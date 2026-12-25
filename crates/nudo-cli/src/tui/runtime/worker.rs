//! Server work that does not hold up the screen: one thread takes requests in order and
//! answers through the TUI's one background channel ([`Background`](super::msg::Background)),
//! as [`super::live`] does with the event stream. The event loop hands each answer to
//! [`Worker::receive`], and then sends what is due with [`Worker::send_due`]. The thread
//! says it has ended, which only a panic makes it do while the loop runs, with
//! [`Response::Gone`], the last thing it sends.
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
//! in [`InputQueue`](super::input_queue::InputQueue) until the write before them and its reload have ended; moving around and
//! typing go ahead. A `space` on the task whose toggle is still on its way, with nothing
//! waiting, is dropped instead: a held key repeats as presses, and each would flip the
//! task back once its turn came, long after the key was let go.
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

use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

use nudo_core::model::{ProjectId, Task, TaskId};
use nudo_core::project::ProjectIdentity;

use super::effect::EffectResult;
use super::load::{self, Load, Loaded};
use super::write::{self, AfterLoad, PendingWrite, worker_gone};
use crate::client::Client;
use crate::error::{Error, Result};
use crate::tui::app::{App, LoadState};
use crate::tui::shared::effect::{Effect, Search};
use crate::tui::shared::versions::ServerInfo;

/// The project to start on, if any, or why it could not be found, in words.
pub type Home = std::result::Result<Option<ProjectId>, String>;

/// Finds the project to start on, if any, or says in words why it could not.
pub type FindHome = Arc<dyn Fn(&Client) -> Home + Send + Sync>;

/// Looks up the project of a place, creating it when it is a git repo without one.
pub type ResolvePlace = Arc<dyn Fn(&Client, &ProjectIdentity) -> Home + Send + Sync>;

pub(in crate::tui) enum Request {
    FindHome(FindHome),
    Place(ResolvePlace, ProjectIdentity),
    /// `first` when the app has no data yet, so the server may need starting.
    Load {
        load: Load,
        first: bool,
        generation: u64,
    },
    Effect(Box<Effect>),
    Search(Search),
    Subtasks(TaskId),
    Health,
}

#[derive(Debug)]
pub(in crate::tui) enum Response {
    Home(Home),
    /// The project of the place asked about.
    Place(ProjectIdentity, Home),
    /// The answer to the reload of that generation.
    Loaded {
        generation: u64,
        result: Box<Result<Loaded>>,
    },
    Done(Box<Result<EffectResult>>),
    Found(Search, Box<Result<Vec<Task>>>),
    Subtasks(TaskId, Box<Result<Vec<Task>>>),
    /// The API level and the version of the server, if it answered.
    Health(Option<ServerInfo>),
    /// The thread ended. Sent as it ends, a panic included, so after everything else it
    /// sent.
    Gone,
}

/// Sends [`Response::Gone`] when dropped, which the end of the worker thread does, by
/// returning or by unwinding.
struct TellsGone<T: From<Response>>(Sender<T>);

impl<T: From<Response>> Drop for TellsGone<T> {
    fn drop(&mut self) {
        // Nobody may be listening any more: the TUI has ended.
        let _ = self.0.send(Response::Gone.into());
    }
}

/// How far the worker thread has got. It only goes up, `Starting → Serving → Gone`.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum ThreadState {
    /// No request has ended yet, so a local server may not have been started.
    Starting,
    /// A request has ended, so a local server has had its chance to start.
    Serving,
    /// The thread ended, which only a panic makes it do while the app runs: nothing will
    /// answer.
    Gone,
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
        // Boxed: it is far larger than the other states.
        pending: Box<PendingWrite>,
        /// It changes something, as [`Effect::writes`] tells.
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
            Self::Sending { pending, writes } => Some((*pending, writes)),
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
    /// What comes before the first load, until it has worked.
    find_home: Option<FindHome>,
    /// What creates the project of a place followed, under `--follow`.
    places: Option<ResolvePlace>,
    thread: ThreadState,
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
    /// The task the last write marked done or not done, if it did; it counts only while
    /// [`Self::busy`].
    toggled: Option<TaskId>,
    /// Why the last write, or the reload that is part of it, failed.
    failure: Option<String>,
    /// How many of them have failed.
    failures: u64,
    /// How many of them [`Self::take_failed`] has told.
    failures_told: u64,
}

impl Worker {
    /// A worker whose thread runs the requests on `client`, and sends its answers through
    /// `answers`.
    pub fn spawn<T: From<Response> + Send + 'static>(client: Client, answers: Sender<T>) -> Self {
        Self::on_thread(answers, move |requests, answers| {
            serve(&client, &requests, answers);
        })
    }

    /// A worker whose thread runs `serve` over its requests, which sends its answers
    /// through `answers` and then [`Response::Gone`] as it ends, a panic included.
    pub(in crate::tui) fn on_thread<T: From<Response> + Send + 'static>(
        answers: Sender<T>,
        serve: impl FnOnce(Receiver<Request>, &Sender<T>) + Send + 'static,
    ) -> Self {
        let (worker, requests) = Self::channels();
        std::thread::spawn(move || {
            let answers = TellsGone(answers);
            serve(requests, &answers.0);
        });
        worker
    }

    /// A worker, and the end of its channel that the thread takes the requests from.
    pub(in crate::tui) fn channels() -> (Self, Receiver<Request>) {
        let (requests, incoming) = mpsc::channel();
        let worker = Self {
            requests,
            find_home: None,
            places: None,
            thread: ThreadState::Starting,
            reload: ReloadState::Idle,
            wanted: ReloadWanted::No,
            generation: 0,
            searching: false,
            fetching: false,
            write: WriteState::Idle,
            toggled: None,
            failure: None,
            failures: 0,
            failures_told: 0,
        };
        (worker, incoming)
    }

    /// Starts the session: finds the project to start on, then loads.
    pub fn start(&mut self, find_home: FindHome) {
        self.find_home = Some(find_home);
        self.want(ReloadWanted::Auto);
    }

    /// A worker that also creates the project of a place followed, if anything does.
    pub fn with_places(mut self, places: Option<ResolvePlace>) -> Self {
        self.places = places;
        self
    }

    /// Whether places can be asked about.
    pub fn resolves_places(&self) -> bool {
        self.places.is_some()
    }

    /// Asks for the project of `identity`, created if it is a git repo without one. It goes
    /// after what the thread is doing, as the writes do. The answer is dropped when the
    /// worker is gone, as the thread's end tells the app.
    pub fn place(&self, identity: ProjectIdentity) {
        if let Some(places) = &self.places {
            let _ = self
                .requests
                .send(Request::Place(Arc::clone(places), identity));
        }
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

    /// Asks for the version of the server. The answer is dropped when the worker is
    /// gone: [`TellsGone`] tells the app that the worker ended, so there is nobody left
    /// to answer.
    pub fn health(&self) {
        let _ = self.requests.send(Request::Health);
    }

    /// Sends a write. Only with [`Self::busy`] false, which [`InputQueue`](super::input_queue::InputQueue) sees to.
    pub fn write(&mut self, effect: Effect, pending: PendingWrite, app: &mut App) {
        debug_assert!(!self.busy(), "a write was sent while another is in flight");
        self.failure = None;
        let writes = effect.writes();
        self.toggled = match &effect {
            Effect::SetDone { id, .. } => Some(*id),
            _ => None,
        };
        self.write = WriteState::Sending {
            pending: Box::new(pending),
            writes,
        };
        if self
            .requests
            .send(Request::Effect(Box::new(effect)))
            .is_err()
        {
            self.done(Err(worker_gone()), app);
            return;
        }
        // A reload on its way may have read before the write: it is stale. Any effect
        // counts, even one that only reads, as asking to delete an empty project deletes it.
        self.generation += 1;
    }

    /// The generation of the first reload sure to show a change announced now: the next
    /// one to be sent. One on its way may have read before the change.
    pub fn next_generation(&self) -> u64 {
        self.generation + 1
    }

    /// Whether the first request has ended, which may have started a local server.
    pub fn server_had_its_chance(&self) -> bool {
        self.thread != ThreadState::Starting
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

    /// The task being marked done or not done, while that write or its reload is on its
    /// way.
    pub fn toggling(&self) -> Option<TaskId> {
        self.toggled.filter(|_| self.busy())
    }

    /// Whether something is being saved, for the notice: an effect that only reads does not
    /// count, though it holds the keys like any other.
    pub fn saving(&self) -> bool {
        matches!(
            self.write,
            WriteState::Sending { writes: true, .. } | WriteState::Reloading(_)
        )
    }

    /// How many writes, or reloads that were part of one, have failed.
    pub(super) fn failures(&self) -> u64 {
        self.failures
    }

    /// Why the last of them failed.
    pub(super) fn last_failure(&self) -> Option<String> {
        self.failure.clone()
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

    /// Sends what is due: the reload that is wanted, the search and the subtasks. With the
    /// thread gone, nothing asked of it since it ended will be answered, so whatever is
    /// pending ends at once, as when it ended. Returns whether the screen may have changed.
    pub fn send_due(&mut self, app: &mut App) -> bool {
        let gone = self.thread == ThreadState::Gone && self.thread_gone(app);
        let shown = self.start_reload(app);
        self.send_reads(app);
        gone || shown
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
        let shown = wanted == ReloadWanted::ByUser
            && matches!(app.session().load_state(), LoadState::Failed(_));
        if shown {
            app.set_load_state(LoadState::Loading);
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
            first: !app.session().is_ready(),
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
        let at = app.search().at().filter(|_| !self.searching)?;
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
                app.subtasks_ended(id, Err(worker_gone()));
            }
        }
    }

    /// Takes in what the thread sent. Returns whether the screen may have changed: an
    /// answer always may; the end of the thread only if anything was pending.
    pub fn receive(&mut self, response: Response, app: &mut App) -> bool {
        match response {
            Response::Home(result) => self.found_home(result, app),
            Response::Place(identity, result) => {
                // The server does not announce a new project: the reload shows it.
                if app.place_resolved(&identity, result) {
                    self.want(ReloadWanted::Auto);
                }
            }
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
            Response::Health(info) => app.server_answered(info),
            Response::Gone => return self.thread_gone(app),
        }
        true
    }

    fn found_home(&mut self, result: Home, app: &mut App) {
        self.reload = ReloadState::Idle;
        self.thread = self.thread.max(ThreadState::Serving);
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
                app.set_load_state(LoadState::Failed(why));
            }
        }
    }

    fn done(&mut self, result: Result<EffectResult>, app: &mut App) {
        let Some((pending, writes)) = self.write.take_sending() else {
            return;
        };
        if let Err(e) = &result {
            self.write_failed(write::failure(&pending, e, writes));
            // The screen may be behind a write that went through, or show a task moved
            // where the server did not put it.
            if write::outcome_unknown(e, writes) || pending.reorders() {
                self.want(ReloadWanted::Auto);
            }
        }
        if let Some(after) = write::finish(app, &pending, result, writes) {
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
                let first = !app.session().is_ready();
                loaded.apply(app);
                if first && app.go_home_or_inbox().is_some() {
                    self.want(ReloadWanted::Auto);
                }
                app.set_load_state(LoadState::Ready);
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
        if app.session().is_ready() {
            app.set_status(e.localized(), true);
        } else {
            // A reload asked meanwhile is part of what failed; only `r` tries again.
            self.wanted = ReloadWanted::No;
            app.set_load_state(LoadState::Failed(e.localized()));
        }
    }

    /// Only a panic gets here, when the thread ends and on every [`Self::send_due`] after
    /// that. Nothing else will answer, so nothing can stay pending. Returns whether
    /// anything was pending.
    fn thread_gone(&mut self, app: &mut App) -> bool {
        let pending = self.pending();
        let writing = self.writing();
        if matches!(self.write, WriteState::Reloading(_)) {
            self.write_failed(worker_gone().localized());
        }
        self.done(Err(worker_gone()), app);
        self.thread = ThreadState::Gone;
        self.reload = ReloadState::Idle;
        self.wanted = ReloadWanted::No;
        self.write = WriteState::Idle;
        self.searching = false;
        self.fetching = false;
        if !app.session().is_ready() {
            app.set_load_state(LoadState::Stopped(worker_gone().localized()));
            return pending;
        }
        // A write in flight was told by `done`, naming the task if it was an add.
        if pending && !writing {
            app.set_status(worker_gone().localized(), true);
        }
        pending
    }
}

/// Answers each request through `responses`, in order. Ends when the app is gone.
pub(in crate::tui) fn serve<T: From<Response>>(
    client: &Client,
    requests: &Receiver<Request>,
    responses: &Sender<T>,
) {
    for request in requests {
        let response = match request {
            Request::FindHome(find_home) => {
                // A retry is a chance for a server that could not start before.
                client.may_start_again();
                Response::Home(find_home(client))
            }
            Request::Place(resolve, identity) => {
                Response::Place(identity.clone(), resolve(client, &identity))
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
            Request::Effect(effect) => Response::Done(Box::new(effect.run(client))),
            Request::Search(search) => {
                let result = search.run(client);
                Response::Found(search, Box::new(result))
            }
            Request::Subtasks(id) => Response::Subtasks(id, Box::new(load::subtasks(client, id))),
            Request::Health => Response::Health(client.health().ok().map(|health| ServerInfo {
                api: health.api_version,
                version: health.version,
                user: client.me().ok().map(|me| me.id),
            })),
        };
        if responses.send(response.into()).is_err() {
            return;
        }
    }
}
