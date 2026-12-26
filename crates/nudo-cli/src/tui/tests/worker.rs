use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::time::{Duration, Instant};

use super::*;
use crate::client::Client;
use crate::client::tests::nudod;
use crate::error::Error;
use crate::tui::app::{LoadState, REORDER_DEBOUNCE};
use crate::tui::components::picker::Destination;
use crate::tui::runtime::effect::EffectResult;
use crate::tui::runtime::input_queue::InputQueue;
use crate::tui::runtime::load::{Load, Loaded};
use crate::tui::runtime::worker::{Request, Response, Worker};
use crate::tui::runtime::write;
use crate::tui::shared::effect::{Answer, Effect, InEditor};
use crate::tui::shared::keymap::{self, Writes};
use crate::tui::shared::live::{ChangeKind, TaskChange};
use crate::tui::shared::msg::Msg;
use crate::tui::shared::undo::Undo;
use crate::tui::shared::versions::ServerInfo;
use nudo_core::api::{Anchor, ProjectInvitation};
use nudo_core::model::{CommentId, NewTask, Role};

/// The answer to the reload on its way.
fn answer_with(worker: &Worker, result: Result<Loaded, Error>) -> Response {
    let generation = worker.reload_generation().expect("a reload on its way");
    Response::Loaded {
        generation,
        result: Box::new(result),
    }
}

/// The write on its way worked.
fn done() -> Response {
    Response::Done(Box::new(Ok(EffectResult::default())))
}

/// The write on its way was refused.
fn failed() -> Response {
    Response::Done(Box::new(Err(Error::Invalid("no".into()))))
}

fn change() -> TaskChange {
    TaskChange {
        id: TaskId::now_v7(),
        project_id: ProjectId::now_v7(),
        kind: ChangeKind::Updated,
    }
}

/// The standard fixture and a worker whose thread is the test: it reads the requests off
/// the channel and sends the answers. Keys go through the input queue as the event loop
/// lets them.
struct Fake {
    f: Fixture,
    worker: PolledWorker,
    queue: InputQueue,
    requests: Receiver<Request>,
    responses: Sender<Response>,
}

impl Fake {
    /// Nothing on its way.
    fn new() -> Self {
        let (worker, requests, responses) = fake_channels();
        Self {
            f: fixture(),
            worker,
            queue: InputQueue::default(),
            requests,
            responses,
        }
    }

    /// Before the first data, with the home being found.
    fn starting() -> Self {
        Self::starting_in(fixture())
    }

    /// Before the first data, of the app `f`.
    fn starting_in(f: Fixture) -> Self {
        let mut w = Self::new();
        w.f = f;
        w.f.app.set_load_state(LoadState::Loading);
        w.worker.start(Arc::new(|_| Ok(None)));
        w.poll();
        w
    }

    /// A write that has worked and whose reload is on its way, with `+` waiting behind it.
    fn reload_on_its_way() -> Self {
        let mut w = Self::new();
        w.press_all(['x', '+'].map(KeyCode::Char));
        w.answer(done());
        assert!(!w.worker.writing() && w.worker.busy());
        assert_eq!(w.queue.waiting(), 1);
        w
    }

    /// Two more tasks in the No date section, the first of them selected.
    fn reorderable() -> (Self, [TaskId; 2]) {
        let mut w = Self::new();
        let mut tasks = w.f.app.data().tasks().to_vec();
        let one = task("one", w.f.nudo, None, None);
        let two = task("two", w.f.nudo, None, None);
        let ids = [one.id, two.id];
        tasks.extend([one, two]);
        w.f.app.set_data(
            w.f.app.data().projects().to_vec(),
            tasks,
            w.f.app.data().older().clone(),
        );
        w.f.app.select_task(ids[0]);
        (w, ids)
    }

    fn poll(&mut self) -> bool {
        self.worker.poll(&mut self.f.app)
    }

    /// Queues a key, letting nothing through.
    fn push(&mut self, pressed: impl Into<KeyEvent>) {
        let msg = Msg::Key(pressed.into());
        self.queue.push(msg, &self.worker, &self.f.app);
    }

    /// Lets through what can go. Returns whether anything did.
    fn drain(&mut self) -> bool {
        self.queue.drain(&mut self.worker, &mut self.f.app, |_, _| {
            panic!("no editor")
        })
    }

    /// Queues a key and lets through what can go.
    fn press(&mut self, pressed: impl Into<KeyEvent>) {
        self.push(pressed);
        self.drain();
    }

    fn press_all<K: Into<KeyEvent>>(&mut self, keys: impl IntoIterator<Item = K>) {
        for pressed in keys {
            self.press(pressed);
        }
    }

    /// Pastes `text` through the queue, and lets through what can go.
    fn paste(&mut self, text: &str) {
        let msg = Msg::Paste(text.into());
        self.queue.push(msg, &self.worker, &self.f.app);
        self.drain();
    }

    /// Presses the keys of the characters of `text`.
    fn type_in(&mut self, text: &str) {
        self.press_all(text.chars().map(KeyCode::Char));
    }

    /// Opens the add input and takes in the answer to its labels, which the keys that send
    /// wait for.
    fn open_add(&mut self) {
        self.press(KeyCode::Char('a'));
        let asked = self.requests.try_recv().expect("the labels are asked for");
        assert!(
            matches!(asked, Request::Effect(e) if matches!(*e, Effect::AskProjectLabels { .. }))
        );
        self.answer(done());
    }

    /// Opens the add input, types `title` and sends it.
    fn add(&mut self, title: &str) {
        self.open_add();
        self.type_in(title);
        self.press(KeyCode::Enter);
    }

    /// Sends an answer as the thread would, and takes it in. Returns what the poll does.
    fn answer(&mut self, response: Response) -> bool {
        self.responses.send(response).unwrap();
        self.poll()
    }

    /// The answer to the reload on its way, with the data the app has.
    fn loaded(&self) -> Response {
        let data = Loaded::of(
            self.f.app.data().projects().to_vec(),
            self.f.app.data().tasks().to_vec(),
        );
        answer_with(&self.worker, Ok(data))
    }

    /// The reload on its way brings the data the app has.
    fn answer_load(&mut self) {
        let response = self.loaded();
        assert!(self.answer(response), "the answer counts as news");
    }

    /// Answers each request as a server that changes nothing would, until none is left.
    fn settle(&mut self) {
        self.poll();
        // Each answer leads to one more request at most: the reload after a write.
        for _ in 0..5 {
            let Ok(request) = self.requests.try_recv() else {
                return;
            };
            let response = match request {
                Request::FindHome(_) => Response::Home(Ok(None)),
                Request::Load { .. } => self.loaded(),
                Request::Effect(_) => done(),
                _ => panic!("not asked for here"),
            };
            self.answer(response);
        }
        panic!("it keeps asking");
    }

    /// The reload on its way fails.
    fn fail_load(&mut self) {
        let response = answer_with(&self.worker, Err(Error::Invalid("no".into())));
        self.answer(response);
    }

    /// What the event loop does when the worker tells of a failed write: drop the keys
    /// behind it, then let through what is left.
    fn take_failure(&mut self) {
        assert!(self.worker.take_failed());
        self.queue.write_failed(&mut self.f.app);
        self.drain();
    }

    /// The write on its way is refused, and the event loop takes it in.
    fn fail_write(&mut self) {
        self.answer(failed());
        self.take_failure();
    }

    /// Answers the write on its way and the reload after it, then lets the keys go.
    fn write_and_reload_done(&mut self) {
        self.answer(done());
        self.answer_load();
        self.drain();
    }

    /// Sends `effect` as the write on its way, and takes it off the requests.
    fn send_effect(&mut self, effect: Effect) {
        let pending = write::begin(&mut self.f.app, &Effect::Reload);
        self.worker.write(effect, pending, &mut self.f.app);
        assert!(matches!(self.requests.try_recv(), Ok(Request::Effect(_))));
    }

    /// The reloads sent since the last look, which must be all that was sent.
    fn loads(&self) -> Vec<Load> {
        self.requests
            .try_iter()
            .map(|request| match request {
                Request::Load { load, .. } => load,
                _ => panic!("not a reload"),
            })
            .collect()
    }

    /// Polls, and returns how many reloads went out.
    fn started(&mut self) -> usize {
        self.poll();
        self.loads().len()
    }

    /// The `first` flag of the next request, which must be a load.
    fn first(&self) -> bool {
        match self.requests.try_recv() {
            Ok(Request::Load { first, .. }) => first,
            _ => panic!("not a load"),
        }
    }

    /// The effects sent since the last look, leaving out everything else.
    fn effects(&self) -> Vec<Effect> {
        self.requests
            .try_iter()
            .filter_map(|request| match request {
                Request::Effect(effect) => Some(*effect),
                _ => None,
            })
            .collect()
    }

    /// The moves sent since the last look.
    fn reorders(&self) -> Vec<(TaskId, Anchor)> {
        self.effects()
            .into_iter()
            .filter_map(|effect| match effect {
                Effect::Reorder(id, anchor) => Some((id, anchor)),
                _ => None,
            })
            .collect()
    }

    /// Forgets what was sent so far.
    fn clear_requests(&self) {
        self.requests.try_iter().for_each(drop);
    }

    /// Nothing takes the requests any more.
    fn drop_requests(&mut self) {
        self.requests = mpsc::channel().1;
    }

    /// The worker thread dies: nothing takes the requests or sends answers.
    fn kill(&mut self) {
        self.drop_requests();
        self.responses = mpsc::channel().0;
    }

    /// The worker thread dies, and the next poll finds out.
    fn die(&mut self) {
        self.kill();
        self.poll();
    }

    /// Moves the selection down to the next task row, past any section header.
    fn down_to_another_task(&mut self) -> TaskId {
        let from = self.f.app.selected_task().map(|t| t.id);
        for _ in 0..5 {
            self.press(KeyCode::Down);
            if let Some(id) = self.f.app.selected_task().map(|t| t.id)
                && Some(id) != from
            {
                return id;
            }
        }
        panic!("no task below");
    }
}

#[test]
fn reloads_asked_during_a_load_end_up_in_one_more() {
    let mut w = Fake::new();
    w.worker.reload();
    w.worker.reload();
    assert_eq!(w.started(), 1);
    for _ in 0..3 {
        w.worker.reload();
        assert_eq!(w.started(), 0);
    }
    w.answer_load();
    assert_eq!(w.started(), 1);
    assert!(w.worker.pending());
    w.answer_load();
    assert_eq!(w.started(), 0);
    assert!(!w.worker.pending());
}

#[test]
fn pending_tells_each_thing_on_its_way_or_wanted() {
    assert!(!Fake::new().worker.pending(), "nothing");
    let mut wanted = Fake::new();
    wanted.worker.reload();
    let mut loading = Fake::new();
    loading.worker.reload();
    loading.poll();
    let mut writing = Fake::new();
    writing.press(KeyCode::Char('x'));
    // Each has one thing pending; searches and subtasks are in `searching.rs`.
    for (what, mut w) in [
        ("a reload wanted", Box::new(wanted)),
        ("the home being found", Box::new(Fake::starting())),
        ("a reload on its way", Box::new(loading)),
        ("a write on its way", Box::new(writing)),
    ] {
        assert!(w.worker.pending(), "{what}");
        w.settle();
        assert!(!w.worker.pending(), "{what}, once answered");
    }
}

#[test]
fn a_load_for_another_page_is_dropped_and_asked_for_again() {
    let mut w = Fake::new();
    set_older(&mut w.f.app, older(250, &[(w.f.nudo, 240)]));
    w.f.show_done(CompletedFilter::All);
    let before = w.f.app.data().tasks().to_vec();

    w.worker.reload();
    assert_eq!(w.started(), 1);

    // The end of the list asks for the next page.
    assert_eq!(w.f.press(KeyCode::End), Some(Effect::Reload));
    let empty = Loaded::of(Vec::new(), Vec::new());
    w.answer(answer_with(&w.worker, Ok(empty)));
    assert_eq!(w.f.app.data().tasks(), before, "the answer was not applied");
    assert_eq!(w.loads().len(), 1, "with the page of now");
}

#[test]
fn another_view_does_not_invalidate_a_load_that_is_the_same_for_all_views() {
    let mut w = Fake::new();
    w.worker.reload();
    assert_eq!(w.started(), 1);

    w.f.press(KeyCode::Char('3'));
    w.answer_load();
    assert_eq!(w.loads().len(), 0);
    assert!(!w.worker.pending());
}

#[test]
fn changes_announced_during_a_load_wait_for_the_next_one() {
    let mut w = Fake::new();
    let id = w.f.app.data().tasks()[0].id;
    w.f.app
        .queue_change(TaskChange { id, ..change() }, w.worker.next_generation());
    w.worker.reload();
    w.poll();

    let late = w.f.app.data().tasks()[1].id;
    let late_change = TaskChange {
        id: late,
        ..change()
    };
    w.f.app
        .queue_change(late_change, w.worker.next_generation());
    w.answer_load();
    assert!(w.f.app.is_highlighted(id));
    assert!(!w.f.app.is_highlighted(late));

    w.worker.reload();
    w.poll();
    assert_eq!(w.loads().len(), 2);
    w.answer_load();
    assert!(w.f.app.is_highlighted(late));
}

#[test]
fn a_failed_load_keeps_the_data_and_the_changes_and_shows_the_error() {
    let mut w = Fake::new();
    let id = w.f.app.data().tasks()[0].id;
    w.f.app
        .queue_change(TaskChange { id, ..change() }, w.worker.next_generation());
    let before = w.f.app.data().tasks().to_vec();

    w.worker.reload();
    w.poll();
    w.fail_load();

    assert_eq!(w.f.app.data().tasks(), before);
    assert!(w.f.app.chrome().status().is_some_and(|s| s.error));
    assert!(!w.f.app.is_highlighted(id));

    // The next reload that lands shows it.
    w.worker.reload();
    w.poll();
    w.answer_load();
    assert!(w.f.app.is_highlighted(id));
}

#[test]
fn a_stale_reload_answer_is_discarded() {
    let mut w = Fake::new();
    w.worker.reload();
    w.poll();
    // A write goes out while the reload is on its way, which may have read before it.
    w.press(KeyCode::Char('x'));
    assert!(w.worker.writing());
    w.clear_requests();

    let before = w.f.app.data().tasks().to_vec();
    let empty = Loaded::of(Vec::new(), Vec::new());
    w.answer(answer_with(&w.worker, Ok(empty)));
    assert_eq!(w.f.app.data().tasks(), before, "the answer was not applied");
    assert!(
        matches!(w.requests.try_recv(), Err(TryRecvError::Empty)),
        "not while the write is on its way"
    );

    // Once the write ends, the reload after it goes out, and that one counts.
    w.answer(done());
    assert_eq!(w.loads().len(), 1);
    w.answer_load();
    assert!(!w.worker.pending());
}

#[test]
fn an_answer_for_an_older_generation_is_dropped() {
    let mut w = Fake::new();
    w.worker.reload();
    w.poll();
    let generation = w.worker.reload_generation().unwrap();
    let empty = Loaded::of(Vec::new(), Vec::new());
    w.answer(Response::Loaded {
        generation: generation - 1,
        result: Box::new(Ok(empty)),
    });
    assert!(!w.f.app.data().tasks().is_empty(), "not applied");
    assert_eq!(
        w.worker.reload_generation(),
        Some(generation),
        "still on its way"
    );

    w.answer_load();
    assert_eq!(w.loads().len(), 1, "the one sent");
    assert!(!w.worker.pending());
}

#[test]
fn the_version_of_a_connection_that_is_gone_is_ignored() {
    let mut w = Fake::new();
    w.f.app.set_live(Live::Offline(Offline::Dropped));
    w.answer(Response::Health(Some(ServerInfo {
        api: 1,
        version: "0.2.0".into(),
        user: None,
    })));
    assert_eq!(w.f.app.chrome().server_api(), None);
}

#[test]
fn a_page_is_asked_for_once_until_it_arrives() {
    let mut f = fixture();
    set_older(&mut f.app, older(450, &[(f.nudo, 440)]));
    f.app.handle_key(key(KeyCode::Char('c')));
    f.app.handle_key(key(KeyCode::Char('c')));
    assert_eq!(f.app.list().done(), CompletedFilter::All);
    assert_eq!(f.app.handle_key(key(KeyCode::Down)), Some(Effect::Reload));
    assert_eq!(f.app.data().older_limit(), 200);
    assert_eq!(f.app.handle_key(key(KeyCode::Up)), None);
    assert_eq!(f.app.handle_key(key(KeyCode::Down)), None);
    assert_eq!(f.app.data().older_limit(), 200, "the page is on its way");

    // The page arrives, with the count of the server.
    set_older(&mut f.app, older(450, &[(f.nudo, 440)]));
    assert_eq!(f.app.handle_key(key(KeyCode::Down)), Some(Effect::Reload));
    assert_eq!(f.app.data().older_limit(), 300);
}

#[test]
fn a_page_that_failed_is_asked_for_on_the_next_move() {
    let mut w = Fake::new();
    set_older(&mut w.f.app, older(450, &[(w.f.nudo, 440)]));
    w.f.app.handle_key(key(KeyCode::Char('c')));
    w.f.app.handle_key(key(KeyCode::Char('c')));
    assert_eq!(w.f.app.handle_key(key(KeyCode::Down)), Some(Effect::Reload));

    w.worker.reload();
    w.poll();
    w.fail_load();
    assert_eq!(w.f.app.handle_key(key(KeyCode::Down)), Some(Effect::Reload));
}

#[test]
fn a_real_worker_loads_and_reads_the_version() {
    let client = nudod();
    let project = client.inbox().unwrap();
    client
        .add_task(&nudo_core::model::NewTask {
            stage: None,
            id: None,
            project_id: project.id,
            parent_id: None,
            title: "from the worker".into(),
            notes_md: String::new(),
            due_date: None,
            due_time: None,
            labels: Vec::new(),
        })
        .unwrap();

    let mut app = App::new(None, day(TODAY), "test".into());
    app.set_live(Live::Connected);
    let mut worker = PolledWorker::spawn(client);
    worker.health();
    worker.reload();
    let deadline = Instant::now() + Duration::from_secs(5);
    while (worker.pending() || app.chrome().server_api().is_none()) && Instant::now() < deadline {
        worker.poll(&mut app);
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(
        app.data()
            .tasks()
            .iter()
            .any(|t| t.title == "from the worker")
    );
    assert!(app.chrome().server_api().is_some());
}

/// A TUI over a real server and worker, without a terminal. Keys are only let through as
/// the event loop would, and nothing arrives until [`Session::pump`].
struct Session {
    client: Client,
    app: App,
    worker: PolledWorker,
    queue: InputQueue,
}

fn session(titles: &[&str]) -> Session {
    let client = nudod();
    let project = client.inbox().unwrap();
    for title in titles {
        client
            .add_task(&NewTask {
                stage: None,
                id: None,
                project_id: project.id,
                parent_id: None,
                title: (*title).into(),
                notes_md: String::new(),
                due_date: Some(day(TODAY)),
                due_time: None,
                labels: Vec::new(),
            })
            .unwrap();
    }
    let mut app = App::new(Some(project.id), day(TODAY), "test".into());
    crate::tui::load(&client, &mut app).unwrap();
    let worker = PolledWorker::spawn(client.clone());
    Session {
        client,
        app,
        worker,
        queue: InputQueue::default(),
    }
}

impl Session {
    fn press(&mut self, code: KeyCode) {
        let msg = Msg::Key(key(code));
        self.queue.push(msg, &self.worker, &self.app);
        self.drain();
    }

    fn drain(&mut self) {
        self.queue
            .drain(&mut self.worker, &mut self.app, |_, _| panic!("no editor"));
    }

    fn send(&mut self, effect: Effect) {
        let pending = write::begin(&mut self.app, &effect);
        self.worker.write(effect, pending, &mut self.app);
    }

    /// Asks to delete the project `id`, as `D` in the sidebar does.
    fn ask_delete_project(&mut self, id: ProjectId) {
        let name = self.app.project_name(id).into_owned();
        self.send(Effect::AskDeleteProject { id, name });
    }

    /// Runs the event loop until nothing is left to do.
    fn pump(&mut self) {
        let deadline = Instant::now() + Duration::from_secs(5);
        while self.worker.pending() || self.queue.waiting() > 0 {
            assert!(Instant::now() < deadline, "stuck");
            self.worker.poll(&mut self.app);
            if self.worker.take_failed() {
                self.queue.write_failed(&mut self.app);
            }
            self.drain();
            if self.app.session().quitting() {
                return;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    fn server_tasks(&self) -> Vec<Task> {
        self.client
            .tasks(&nudo_core::model::TaskFilter {
                status: nudo_core::model::StatusFilter::All,
                ..Default::default()
            })
            .unwrap()
    }
}

/// A second project, with a task.
fn other_project(s: &Session) -> ProjectId {
    let project = s
        .client
        .resolve(&nudo_core::api::ResolveRequest {
            identity: nudo_core::project::ProjectIdentity {
                aliases: Vec::new(),
                key: "/tmp/p".into(),
                name: "p".into(),
                kind: nudo_core::model::ProjectKind::Git,
                root: "/tmp/p".into(),
            },
            machine: "m".into(),
            create: true,
        })
        .unwrap();
    s.client
        .add_task(&NewTask {
            stage: None,
            id: None,
            project_id: project.id,
            parent_id: None,
            title: "t".into(),
            notes_md: String::new(),
            due_date: None,
            due_time: None,
            labels: Vec::new(),
        })
        .unwrap();
    project.id
}

#[test]
fn a_key_reads_what_the_write_before_it_left() {
    let mut s = session(&["task"]);
    s.press(KeyCode::Char('+'));
    s.press(KeyCode::Char('+'));
    assert_eq!(s.queue.waiting(), 1, "the second one waits");
    s.pump();
    assert_eq!(s.server_tasks()[0].due_date, Some(day("2026-10-21")));
}

/// `l` on the open task asks for its labels as `L` does: after a write, it waits for it.
#[test]
fn l_on_the_open_task_waits_for_the_write_before_it() {
    let mut s = session(&["task"]);
    s.press(KeyCode::Right);
    assert_eq!(s.app.focus(), Focus::Detail);
    s.press(KeyCode::Char('+'));
    assert!(s.worker.busy());
    s.press(KeyCode::Char('l'));
    assert_eq!(s.queue.waiting(), 1, "`l` waits");
    s.pump();
    assert!(
        matches!(s.app.modal(), Modal::Labels(_)),
        "{:?}",
        s.app.modal()
    );
}

#[test]
fn reordering_twice_moves_two_places() {
    let mut s = session(&["a", "b", "c"]);
    s.press(KeyCode::Char('j'));
    s.press(KeyCode::Char('j'));
    s.pump();
    assert_eq!(titles(&s.app), ["b", "c", "a"]);
}

#[test]
fn the_done_key_twice_comes_back() {
    let mut s = session(&["task"]);
    s.press(KeyCode::Char('x'));
    // While the first is on its way, a second one is a held key repeating.
    s.press(KeyCode::Char('x'));
    s.pump();
    assert!(s.server_tasks()[0].completed_at.is_some());
    s.press(KeyCode::Char('x'));
    s.pump();
    assert_eq!(s.server_tasks()[0].completed_at, None);
}

#[test]
fn undo_reverts_the_write_on_its_way() {
    let mut s = session(&["task"]);
    s.press(KeyCode::Char('+'));
    s.pump();
    s.press(KeyCode::Char('+'));
    s.press(KeyCode::Char('u'));
    s.pump();
    assert_eq!(s.server_tasks()[0].due_date, Some(day("2026-10-20")));
    assert_eq!(s.app.session().undo().len(), 1);
}

#[test]
fn keys_behind_a_held_key_keep_their_order() {
    let mut s = session(&["a", "b"]);
    s.press(KeyCode::Char('+'));
    s.press(KeyCode::Char('+'));
    let selected = s.app.selected_task().map(|t| t.id);
    s.press(KeyCode::Down);
    assert_eq!(s.queue.waiting(), 2);
    assert_eq!(s.app.selected_task().map(|t| t.id), selected);
    s.pump();
    let tasks = s.server_tasks();
    assert_eq!(
        tasks
            .iter()
            .filter(|t| t.due_date == Some(day("2026-10-21")))
            .count(),
        1
    );
}

#[test]
fn a_click_behind_a_held_key_waits_for_it() {
    let mut s = session(&["first task", "second task"]);
    let screen = render(&mut s.app, 100, 20);
    let first = s.app.selected_task().map(|t| t.id);
    assert_eq!(s.app.selected_task().unwrap().title, "first task");
    s.press(KeyCode::Char('+'));
    s.press(KeyCode::Char('+'));
    let at = spot(&screen, "second task");
    let click = mouse(MouseEventKind::Down(MouseButton::Left), at);
    s.queue
        .push(Msg::Mouse(click, Instant::now()), &s.worker, &s.app);
    s.drain();
    assert_eq!(s.queue.waiting(), 2);
    assert_eq!(s.app.selected_task().map(|t| t.id), first);
    s.pump();
    assert_ne!(s.app.selected_task().map(|t| t.id), first);
    // Both presses went to the task selected before the click.
    let postponed: Vec<TaskId> = s
        .server_tasks()
        .iter()
        .filter(|t| t.due_date == Some(day("2026-10-21")))
        .map(|t| t.id)
        .collect();
    assert_eq!(postponed.into_iter().map(Some).collect::<Vec<_>>(), [first]);
}

#[test]
fn ctrl_c_keeps_the_keys_waiting_for_a_save() {
    let mut s = session(&["a", "b"]);
    s.press(KeyCode::Char('+'));
    s.press(KeyCode::Char('+'));
    assert_eq!(s.queue.waiting(), 1);
    let ctrl_c = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
    s.queue.push(Msg::Key(ctrl_c), &s.worker, &s.app);
    assert_eq!(s.queue.waiting(), 2);
    s.pump();
    assert!(s.app.session().quitting());
}

#[test]
fn a_second_ctrl_c_leaves_without_waiting_for_the_write() {
    let mut w = Fake::new();
    w.press(KeyCode::Char('x'));
    assert!(w.worker.writing());
    w.press(ctrl('c'));
    assert!(!w.f.app.session().quitting());
    assert_eq!(w.queue.waiting(), 1);
    assert_eq!(w.queue.parting_failure(&w.f.app), None);

    w.press(ctrl('c'));
    assert!(w.f.app.session().quitting());
    assert_eq!(w.queue.waiting(), 0);
    assert_eq!(
        w.queue.parting_failure(&w.f.app),
        Some(fl!("tui-write-unknown"))
    );
}

#[test]
fn q_then_ctrl_c_during_a_write_keeps_waiting() {
    let mut w = Fake::new();
    w.press_all([key(KeyCode::Char('x')), key(KeyCode::Char('q')), ctrl('c')]);
    assert!(!w.f.app.session().quitting());
    assert_eq!(w.queue.waiting(), 2);
    assert_eq!(w.queue.parting_failure(&w.f.app), None);
}

#[test]
fn ctrl_c_twice_without_a_write_leaves_with_nothing_to_say() {
    let mut w = Fake::new();
    w.push(ctrl('c'));
    w.push(ctrl('c'));
    w.drain();
    assert!(w.f.app.session().quitting());
    assert_eq!(w.queue.parting_failure(&w.f.app), None);
}

#[test]
fn moving_and_typing_do_not_wait() {
    let mut s = session(&["a", "b"]);
    s.press(KeyCode::Char('+'));
    let selected = s.app.selected_task().map(|t| t.id);
    s.press(KeyCode::Down);
    assert_ne!(s.app.selected_task().map(|t| t.id), selected);
    s.pump();

    s.press(KeyCode::Char('a'));
    s.pump();
    s.press(KeyCode::Char('x'));
    s.press(KeyCode::Enter);
    assert_eq!(*s.app.modal(), Modal::None, "closed once sent");
    let selected = s.app.selected_task().map(|t| t.id);
    s.press(KeyCode::Down);
    assert_eq!(s.queue.waiting(), 0);
    assert_ne!(s.app.selected_task().map(|t| t.id), selected);
    s.pump();
}

#[test]
fn a_key_waits_for_a_write_exactly_when_its_row_says_it_may_write() {
    for binding in keymap::BINDINGS {
        for &code in binding.keys {
            let mut w = Fake::new();
            // Not `space`: a second one on the same task is dropped as a held key.
            w.press(KeyCode::Char('+'));
            assert!(w.worker.writing());
            w.press(code);
            let waits = binding.writes == Writes::Maybe;
            assert_eq!(w.queue.waiting(), usize::from(waits), "{code:?}");
        }
    }
}

#[test]
fn a_settings_key_waits_for_the_write_before_it() {
    use crate::tui::shared::settings::{RemoteRow, Setting, Snapshot};
    let mut w = Fake::new();
    w.press(KeyCode::Char('+'));
    assert!(w.worker.writing());
    w.press(KeyCode::Char('p'));
    w.press(KeyCode::Char('1'));
    w.f.app.set_settings(Snapshot {
        remotes: vec![RemoteRow {
            url: "https://host.example:7878".into(),
            paired: true,
        }],
        ..super::dashboard_settings::snapshot()
    });
    while w.f.app.dashboard().setting() != Setting::Server {
        w.press(KeyCode::Down);
    }
    assert_eq!(w.queue.waiting(), 0);
    w.press(KeyCode::Right);
    assert_eq!(w.queue.waiting(), 1);
    assert!(
        w.requests
            .try_recv()
            .is_ok_and(|r| matches!(r, Request::Effect(_)))
    );
    assert!(
        w.requests.try_recv().is_err(),
        "the switch has not gone out"
    );
    w.write_and_reload_done();
    assert_eq!(w.queue.waiting(), 0);
    let sent: Vec<_> = w.requests.try_iter().collect();
    assert!(
        sent.iter()
            .any(|r| matches!(r, Request::Effect(e) if matches!(**e, Effect::SwitchServer { .. }))),
        "{} requests",
        sent.len()
    );
}

#[test]
fn adding_waits_for_a_move_that_changes_its_project() {
    let mut s = session(&["task"]);
    let inbox = s.app.inbox().unwrap();
    let other = other_project(&s);
    crate::tui::load(&s.client, &mut s.app).unwrap();
    let id = s.app.selected_task().unwrap().id;
    s.app.open_view(View::All);

    s.send(Effect::move_to(&s.app, id, other));
    s.press(KeyCode::Char('a'));
    assert_eq!(s.queue.waiting(), 1, "it reads the project of the task");
    s.pump();
    assert_eq!(s.app.task(id).map(|t| t.project_id), Some(other));
    assert_ne!(other, inbox);
    assert!(matches!(s.app.modal(), Modal::Input(_)));
}

#[test]
fn moving_a_task_through_the_picker_moves_it_on_the_server() {
    let mut s = session(&["task"]);
    let other = other_project(&s);
    crate::tui::load(&s.client, &mut s.app).unwrap();
    let id = s.app.selected_task().unwrap().id;

    s.press(KeyCode::Char('m'));
    s.press(KeyCode::Char('p'));
    assert!(
        matches!(s.app.modal(), Modal::Pick(picker) if picker.selected() == Some(Destination::Project(other)))
    );
    s.press(KeyCode::Enter);
    s.pump();

    assert_eq!(*s.app.modal(), Modal::None);
    let task = s.server_tasks().into_iter().find(|t| t.id == id).unwrap();
    assert_eq!(task.project_id, other);
    assert_eq!(s.app.task(id).map(|t| t.project_id), Some(other));
}

#[test]
fn moving_a_task_under_another_through_the_picker_and_undoing_it() {
    fn server(s: &Session, id: TaskId) -> Task {
        s.server_tasks().into_iter().find(|t| t.id == id).unwrap()
    }
    let mut s = session(&["first", "second"]);
    crate::tui::load(&s.client, &mut s.app).unwrap();
    let tasks = s.server_tasks();
    let id_of = |title: &str| tasks.iter().find(|t| t.title == title).unwrap().id;
    let (first, second) = (id_of("first"), id_of("second"));
    s.app.open_view(View::All);
    s.app.select_task(second);

    s.press(KeyCode::Char('m'));
    for c in "under: first".chars() {
        s.press(KeyCode::Char(c));
    }
    s.press(KeyCode::Enter);
    s.pump();
    assert_eq!(server(&s, second).parent_id, Some(first));
    assert_eq!(s.app.task(second).and_then(|t| t.parent_id), Some(first));
    assert_eq!(s.app.selected_task().map(|t| t.id), Some(second));

    s.press(KeyCode::Char('u'));
    s.pump();
    assert_eq!(server(&s, second).parent_id, None);

    // Under it again with the first row, and out again with the first row of a subtask.
    s.press(KeyCode::Char('m'));
    s.press(KeyCode::Enter);
    s.pump();
    assert_eq!(server(&s, second).parent_id, Some(first));
    s.press(KeyCode::Char('m'));
    s.press(KeyCode::Enter);
    s.pump();
    assert_eq!(server(&s, second).parent_id, None);
}

#[test]
fn quitting_waits_for_the_write() {
    let mut s = session(&["task"]);
    s.press(KeyCode::Char('x'));
    s.press(KeyCode::Char('q'));
    assert!(!s.app.session().quitting(), "the write is on its way");
    s.pump();
    assert!(s.app.session().quitting());
    assert!(s.server_tasks()[0].completed_at.is_some());
    assert_eq!(s.queue.parting_failure(&s.app), None);
}

#[test]
fn quitting_waits_for_every_key_before_it() {
    let mut s = session(&["task"]);
    s.press(KeyCode::Char('+'));
    s.press(KeyCode::Char('+'));
    s.press(KeyCode::Char('+'));
    s.press(KeyCode::Char('q'));
    s.pump();
    assert!(s.app.session().quitting());
    assert_eq!(s.server_tasks()[0].due_date, Some(day("2026-10-22")));
}

#[test]
fn quitting_after_a_write_does_not_wait_for_its_reload() {
    let mut w = Fake::new();
    let id = w.f.app.data().tasks()[0].id;
    let effect = Effect::Reorder(id, Anchor::After(id));
    let pending = write::begin(&mut w.f.app, &effect);
    w.worker.write(effect, pending, &mut w.f.app);
    w.answer(done());
    assert!(w.worker.busy() && !w.worker.writing());

    w.press(KeyCode::Char('q'));
    assert!(w.f.app.session().quitting());
}

#[test]
fn a_failed_write_reloads_only_if_it_may_have_gone_through() {
    // A write without an answer may have; a refused one did not.
    for (why, says, reloads) in [
        (
            Error::Transport("timeout".into()),
            fl!("tui-write-no-answer"),
            1,
        ),
        (Error::Invalid("no".into()), "no".into(), 0),
    ] {
        let mut w = Fake::new();
        w.press(KeyCode::Char('x'));
        w.clear_requests();
        w.answer(Response::Done(Box::new(Err(why))));
        let status = w.f.app.chrome().status().expect("a message");
        assert!(status.error);
        assert_eq!(status.text, says);
        assert_eq!(w.loads().len(), reloads, "{says}");
    }
}

#[test]
fn a_write_that_fails_with_nobody_looking_is_told_on_the_way_out() {
    let mut w = Fake::new();
    w.press(KeyCode::Char('x'));
    assert!(w.worker.writing());
    w.press(KeyCode::Char('q'));
    assert!(!w.f.app.session().quitting());

    w.fail_write();
    assert!(w.f.app.session().quitting());
    assert_eq!(w.queue.parting_failure(&w.f.app).as_deref(), Some("no"));
}

#[test]
fn a_failed_write_drops_the_keys_behind_it_and_a_quit_that_may_be_text() {
    let mut w = Fake::new();
    w.press_all(['x', '+', 'a', 'q'].map(KeyCode::Char));
    assert_eq!(w.queue.waiting(), 3);
    w.fail_write();
    assert_eq!(w.queue.waiting(), 0);
    assert!(
        !w.f.app.session().quitting(),
        "behind `a` it was going to be text"
    );
    assert_eq!(w.effects().len(), 1, "the postponing never went");
}

#[test]
fn ctrl_c_survives_a_failed_write_wherever_it_is() {
    let mut w = Fake::new();
    w.press_all([key(KeyCode::Char('x')), key(KeyCode::Char('+')), ctrl('c')]);
    w.fail_write();
    assert!(w.f.app.session().quitting());
    let why = w.queue.parting_failure(&w.f.app).unwrap();
    assert!(why.starts_with("no\n"), "{why}");
}

#[test]
fn a_reload_after_a_write_that_fails_or_dies_drops_the_keys_behind_it() {
    for end in [Fake::fail_load as fn(&mut Fake), Fake::die] {
        let mut w = Fake::reload_on_its_way();
        w.clear_requests();
        end(&mut w);
        w.take_failure();
        assert_eq!(w.queue.waiting(), 0);
        let never = "the postponing would count from the old date";
        assert!(w.effects().is_empty(), "{never}");
    }
}

#[test]
fn a_failed_reload_after_a_write_is_asked_for_once_more() {
    let mut w = Fake::reload_on_its_way();
    w.clear_requests();
    w.fail_load();
    assert!(w.worker.take_failed());
    assert_eq!(w.loads().len(), 1, "the screen is behind the write");

    // The retry is a plain reload: failing again asks for nothing more.
    w.fail_load();
    assert!(!w.worker.take_failed());
    assert_eq!(w.loads().len(), 0);
    assert!(!w.worker.pending());
}

#[test]
fn a_failed_plain_reload_holds_nothing_back() {
    let mut w = Fake::new();
    w.worker.reload();
    w.poll();
    w.fail_load();
    assert!(!w.worker.take_failed());
    assert!(!w.worker.pending(), "and asks for no other");
}

#[test]
fn the_worker_thread_dying_during_a_reload_says_so() {
    let mut w = Fake::new();
    w.worker.reload();
    w.poll();
    w.die();
    assert!(w.f.app.chrome().status().is_some_and(|s| s.error));
    assert!(!w.worker.take_failed(), "a plain reload holds no keys");
}

#[test]
fn a_reload_asked_once_the_worker_thread_is_gone_says_so_again() {
    let mut w = Fake::new();
    w.die();
    assert!(w.f.app.chrome().status().is_none(), "nothing was pending");
    w.worker.reload();
    assert!(w.poll(), "news for the screen");
    let status = w.f.app.chrome().status().expect("a message");
    assert_eq!(
        (status.text.as_str(), status.error),
        (&*fl!("tui-error-worker"), true)
    );
    assert!(!w.worker.pending());
}

#[test]
fn the_worker_thread_tells_its_end_after_its_last_answer() {
    const WAIT: Duration = Duration::from_secs(5);
    // When the app lets it go.
    let (answers, responses) = mpsc::channel::<Response>();
    let worker = Worker::spawn(nudod(), answers);
    worker.health();
    assert!(matches!(
        responses.recv_timeout(WAIT),
        Ok(Response::Health(Some(_)))
    ));
    drop(worker);
    assert!(matches!(responses.recv_timeout(WAIT), Ok(Response::Gone)));
    assert_eq!(
        responses.recv_timeout(WAIT).unwrap_err(),
        mpsc::RecvTimeoutError::Disconnected,
        "and nothing after it"
    );

    // And when it panics.
    let (answers, responses) = mpsc::channel::<Response>();
    let worker = Worker::on_thread(answers, |requests, answers| {
        requests.recv().unwrap();
        answers.send(Response::Health(None)).unwrap();
        panic!("a bug in the worker");
    });
    worker.health();
    assert!(matches!(
        responses.recv_timeout(WAIT),
        Ok(Response::Health(None))
    ));
    assert!(matches!(responses.recv_timeout(WAIT), Ok(Response::Gone)));
    assert_eq!(
        responses.recv_timeout(WAIT).unwrap_err(),
        mpsc::RecvTimeoutError::Disconnected,
        "and nothing after it"
    );
}

#[test]
fn the_worker_thread_dying_before_the_first_load_stops_the_start() {
    let mut w = Fake::starting();
    w.die();
    assert!(matches!(
        w.f.app.session().load_state(),
        LoadState::Stopped(_)
    ));
    // `r` has nothing to ask: only the way out is taken.
    w.push(KeyCode::Char('r'));
    assert_eq!(w.queue.waiting(), 0);
    w.worker.reload();
    w.poll();
    assert!(matches!(
        w.f.app.session().load_state(),
        LoadState::Stopped(_)
    ));
    assert!(!w.worker.pending());
    w.press(KeyCode::Char('q'));
    assert!(w.f.app.session().quitting());
}

#[test]
fn leaving_the_search_does_not_wait_for_a_write() {
    let mut s = session(&["a", "b"]);
    s.press(KeyCode::Char('+'));
    s.press(KeyCode::Char('/'));
    s.press(KeyCode::Enter);
    s.press(KeyCode::Down);
    assert_eq!(s.queue.waiting(), 0);
    s.pump();
}

#[test]
fn a_write_that_cannot_be_sent_drops_the_keys_behind_it() {
    let mut w = Fake::new();
    w.drop_requests();
    for code in ['x', '+', 'a'] {
        w.push(KeyCode::Char(code));
    }
    w.drain();
    assert_eq!(w.queue.waiting(), 0);
    assert_eq!(*w.f.app.modal(), Modal::None, "`a` never went through");
}

#[test]
fn a_failure_already_on_screen_is_not_told_again_on_the_way_out() {
    let mut w = Fake::new();
    w.press(KeyCode::Char('x'));
    w.answer(failed());
    assert!(w.worker.take_failed());

    w.press(KeyCode::Char('q'));
    assert!(w.f.app.session().quitting());
    assert_eq!(w.queue.parting_failure(&w.f.app), None);
}

fn input_text(app: &App) -> &str {
    match app.modal() {
        Modal::Input(input) => input.field.text(),
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn a_failed_add_brings_the_text_back_and_sends_it_once() {
    let mut w = Fake::new();
    w.add("lost?");
    assert_eq!(*w.f.app.modal(), Modal::None, "closed once sent");
    w.answer(failed());
    assert_eq!(input_text(&w.f.app), "lost?");
    assert_eq!(w.requests.try_iter().count(), 1);
    assert!(w.f.app.chrome().status().is_some_and(|s| s.error));
}

#[test]
fn a_failed_add_respects_what_was_typed_since() {
    let mut w = Fake::new();
    w.add("lost?");
    // A search does not wait for the add, so its text is typed while the add is out.
    w.press_all(['/', 'n'].map(KeyCode::Char));
    assert_eq!(w.queue.waiting(), 0);
    w.answer(failed());
    assert!(matches!(w.f.app.modal(), Modal::Input(i) if i.kind == InputKind::Search));
    assert_eq!(input_text(&w.f.app), "n");
    let status = w.f.app.chrome().status().unwrap();
    assert!(
        status.error && status.text.contains("lost?"),
        "{}",
        status.text
    );
}

#[test]
fn an_add_that_fails_or_dies_names_the_task_if_the_text_cannot_come_back() {
    let refused = |w: &mut Fake| {
        w.answer(failed());
    };
    for end in [refused as fn(&mut Fake), Fake::die] {
        let mut w = Fake::new();
        w.add("lost?");
        let viewpoint = w.f.app.viewpoint();
        w.press(KeyCode::Down);
        assert!(!w.f.app.still_at(&viewpoint), "moved on");
        end(&mut w);
        let status = w.f.app.chrome().status().unwrap();
        let named = status.text.contains("lost?");
        assert!(status.error && named, "{}", status.text);
    }
}

#[test]
fn a_failed_add_names_the_task_on_the_way_out() {
    // Out of the list, and out at once.
    for keys in [
        vec![key(KeyCode::Down), key(KeyCode::Char('q'))],
        vec![ctrl('c')],
    ] {
        let mut w = Fake::new();
        w.add("lost?");
        w.press_all(keys);
        assert!(!w.f.app.session().quitting());
        w.fail_write();
        assert!(w.f.app.session().quitting());
        let why = w.queue.parting_failure(&w.f.app).unwrap();
        assert!(why.contains("lost?"), "{why}");
    }
}

#[test]
fn a_task_just_added_is_selected_unless_the_user_moved_on() {
    let mut s = session(&["a", "b"]);
    s.press(KeyCode::Char('a'));
    s.pump();
    for code in [KeyCode::Char('n'), KeyCode::Enter] {
        s.press(code);
    }
    s.pump();
    assert_eq!(s.app.selected_task().map(|t| t.title.as_str()), Some("n"));

    s.press(KeyCode::Char('a'));
    s.pump();
    for code in [KeyCode::Char('m'), KeyCode::Enter, KeyCode::Up] {
        s.press(code);
    }
    assert!(s.worker.writing(), "the task is on its way");
    let selected = s.app.selected_task().map(|t| t.id);
    s.pump();
    assert!(s.app.data().tasks().iter().any(|t| t.title == "m"));
    assert_eq!(s.app.selected_task().map(|t| t.id), selected);
}

/// A session whose selection is on the section header over the tasks, with a task in a
/// second section so that the first has a header.
fn on_a_header() -> Session {
    let mut s = session(&["a", "b"]);
    let inbox = s.client.inbox().unwrap().id;
    s.client
        .add_task(&NewTask {
            project_id: inbox,
            title: "someday".into(),
            ..Default::default()
        })
        .unwrap();
    crate::tui::load(&s.client, &mut s.app).unwrap();
    s.press(KeyCode::Up);
    assert!(s.app.selected_task().is_none(), "on a header");
    s
}

#[test]
fn a_task_just_added_is_selected_unless_the_user_moved_on_from_a_header() {
    let mut s = on_a_header();
    s.press(KeyCode::Char('a'));
    s.pump();
    for code in [
        KeyCode::Char('n'),
        KeyCode::Enter,
        KeyCode::Down,
        KeyCode::Down,
    ] {
        s.press(code);
    }
    assert_eq!(s.app.selected_task().map(|t| t.title.as_str()), Some("b"));
    s.pump();
    assert!(s.app.data().tasks().iter().any(|t| t.title == "n"));
    assert_eq!(s.app.selected_task().map(|t| t.title.as_str()), Some("b"));
}

#[test]
fn a_task_just_added_is_selected_if_the_user_stayed_on_a_header() {
    let mut s = on_a_header();
    s.press(KeyCode::Char('a'));
    s.pump();
    for code in [KeyCode::Char('n'), KeyCode::Enter] {
        s.press(code);
    }
    s.pump();
    assert_eq!(s.app.selected_task().map(|t| t.title.as_str()), Some("n"));
}

#[test]
fn a_task_just_moved_is_selected_unless_the_user_moved_on() {
    let mut s = session(&["a", "b", "c"]);
    s.press(KeyCode::Char('j'));
    s.pump();
    assert_eq!(s.app.selected_task().map(|t| t.title.as_str()), Some("a"));

    s.press(KeyCode::Char('j'));
    s.press(KeyCode::Up);
    let selected = s.app.selected_task().map(|t| t.title.clone());
    assert_ne!(selected.as_deref(), Some("a"));
    s.pump();
    assert_eq!(titles(&s.app), ["b", "c", "a"]);
    assert_eq!(s.app.selected_task().map(|t| t.title.clone()), selected);
}

#[test]
fn the_delete_dialog_opens_only_if_the_user_stayed() {
    let mut s = session(&[]);
    let project = other_project(&s);
    crate::tui::load(&s.client, &mut s.app).unwrap();
    s.app.open_view(View::Project(project));

    s.ask_delete_project(project);
    s.pump();
    assert_eq!(
        *s.app.modal(),
        Modal::Confirm(asking_project(project, "p", 1, 0))
    );

    s.press(KeyCode::Esc);
    s.ask_delete_project(project);
    s.press(KeyCode::Char('3'));
    s.pump();
    assert_eq!(*s.app.modal(), Modal::None);
}

#[test]
fn a_dropped_delete_dialog_says_so_in_the_footer() {
    let mut s = session(&[]);
    let project = other_project(&s);
    crate::tui::load(&s.client, &mut s.app).unwrap();
    s.app.open_view(View::Project(project));

    s.ask_delete_project(project);
    s.press(KeyCode::Char('?'));
    s.pump();
    assert!(matches!(s.app.modal(), Modal::Help(_)));
    let status = s.app.chrome().status().expect("a notice");
    assert!(!status.error);
    assert!(status.text.contains("not started"), "{}", status.text);

    s.press(KeyCode::Esc);
    dismiss_status(&mut s.app);
    s.ask_delete_project(project);
    s.pump();
    assert_eq!(
        *s.app.modal(),
        Modal::Confirm(asking_project(project, "p", 1, 0))
    );
    assert!(s.app.chrome().status().is_none());
}

#[test]
fn the_worker_thread_dying_leaves_nothing_pending() {
    let mut w = Fake::new();
    w.press(KeyCode::Char('x'));
    assert!(w.worker.pending());
    w.kill();
    assert!(w.poll(), "its death is news, though nothing arrived");
    assert!(!w.worker.pending());
    assert!(w.f.app.chrome().status().is_some_and(|s| s.error));
}

#[test]
fn the_first_load_comes_after_the_home_is_found() {
    let mut w = Fake::starting();
    assert!(matches!(w.requests.try_recv(), Ok(Request::FindHome(_))));
    let other = w.f.other;
    w.responses.send(Response::Home(Ok(Some(other)))).unwrap();
    assert!(!w.worker.server_had_its_chance());
    w.poll();
    assert!(w.worker.server_had_its_chance());
    assert_ne!(
        w.f.app.list().view(),
        View::Project(other),
        "no data to name it yet"
    );
    assert_eq!(w.loads().len(), 1);
    assert_eq!(*w.f.app.session().load_state(), LoadState::Loading);
    w.answer_load();
    assert_eq!(*w.f.app.session().load_state(), LoadState::Ready);
    assert_eq!(w.f.app.list().view(), View::Project(other));
}

#[test]
fn the_all_view_is_kept_when_the_home_is_found() {
    let mut w = Fake::starting();
    // As `--all` asks.
    w.f.app.open_view(View::All);
    let other = w.f.other;
    w.answer(Response::Home(Ok(Some(other))));
    w.answer_load();
    assert_eq!(w.f.app.list().view(), View::All);
    assert_eq!(w.f.app.session().home_project(), Some(other));
}

/// The data the app has, at the start of the TUI outside any project: no home, on Today.
fn starting_outside_a_project() -> Fake {
    let f = Fixture::standard().without_home().build();
    assert_eq!(f.app.list().view(), View::Today);
    Fake::starting_in(f)
}

#[test]
fn outside_a_project_the_first_load_opens_the_inbox_and_keeps_no_home() {
    let mut w = starting_outside_a_project();
    w.answer(Response::Home(Ok(None)));
    assert_eq!(w.f.app.list().view(), View::Today, "no data to name it yet");
    w.answer_load();
    let inbox = w.f.app.inbox().unwrap();
    assert_eq!(w.f.app.list().view(), View::Project(inbox));
    assert_eq!(w.f.app.session().home_project(), None);
}

#[test]
fn the_all_view_is_kept_outside_a_project_too() {
    let mut w = starting_outside_a_project();
    w.f.app.open_view(View::All);
    w.answer(Response::Home(Ok(None)));
    w.answer_load();
    assert_eq!(w.f.app.list().view(), View::All);
}

#[test]
fn a_place_followed_with_the_first_load_wins_over_the_inbox() {
    let mut w = starting_outside_a_project();
    w.f.app.follow(nudo_core::project::ProjectIdentity {
        key: "other".into(),
        aliases: Vec::new(),
        name: "other".into(),
        kind: ProjectKind::Git,
        root: "/somewhere/other".into(),
    });
    w.answer(Response::Home(Ok(None)));
    w.answer_load();
    let inbox = w.f.app.inbox().unwrap();
    assert_eq!(w.f.app.list().view(), View::Project(inbox));
    assert!(w.f.app.open_followed().0);
    assert_eq!(w.f.app.list().view(), View::Project(w.f.other));
    assert_eq!(w.f.app.session().home_project(), Some(w.f.other));
}

#[test]
fn a_home_project_gone_from_the_first_load_starts_on_the_inbox() {
    let mut w = Fake::starting();
    w.answer(Response::Home(Ok(Some(ProjectId::now_v7()))));
    w.answer_load();
    let inbox = w.f.app.inbox().unwrap();
    assert_eq!(w.f.app.list().view(), View::Project(inbox));
}

#[test]
fn a_failed_start_says_why_and_a_retry_starts_over() {
    let mut w = Fake::starting();
    w.answer(Response::Home(Err("no server".into())));
    assert_eq!(
        *w.f.app.session().load_state(),
        LoadState::Failed("no server".into())
    );
    assert!(!w.worker.pending());
    assert_eq!(w.requests.try_iter().count(), 1);

    w.press(KeyCode::Char('r'));
    w.poll();
    assert_eq!(*w.f.app.session().load_state(), LoadState::Loading);
    assert!(matches!(w.requests.try_recv(), Ok(Request::FindHome(_))));
}

/// Where the start fails: finding the project to start on, or the first load after it.
#[derive(Clone, Copy, Debug)]
enum Stage {
    Home,
    FirstLoad,
}

impl Fake {
    /// Before the first data, with the request of `stage` on its way and the requests read.
    fn starting_at(stage: Stage) -> Self {
        let mut w = Self::starting();
        if let Stage::FirstLoad = stage {
            w.answer(Response::Home(Ok(None)));
        }
        w.clear_requests();
        w
    }

    /// The request of the start on its way fails, saying `why`.
    fn fail_start(&mut self, why: &str) {
        let response = match self.worker.reload_generation() {
            Some(_) => answer_with(&self.worker, Err(Error::Invalid(why.into()))),
            None => Response::Home(Err(why.into())),
        };
        self.answer(response);
    }

    /// Whether the next request is the one the start sends at `stage`.
    fn sent_start(&self, stage: Stage) -> bool {
        match self.requests.try_recv() {
            Ok(Request::FindHome(_)) => matches!(stage, Stage::Home),
            Ok(Request::Load { .. }) => matches!(stage, Stage::FirstLoad),
            _ => false,
        }
    }
}

#[test]
fn an_automatic_reload_keeps_the_reason_on_a_failed_start_or_first_load() {
    for stage in [Stage::Home, Stage::FirstLoad] {
        let mut w = Fake::starting_at(stage);
        w.fail_start("no server");
        assert!(
            matches!(w.requests.try_recv(), Err(TryRecvError::Empty)),
            "{stage:?} asks for nothing"
        );

        w.worker.reload();
        w.poll();
        let failed = |why: &str| LoadState::Failed(why.into());
        assert_eq!(
            *w.f.app.session().load_state(),
            failed("no server"),
            "{stage:?}"
        );
        assert!(w.sent_start(stage), "{stage:?}");

        w.fail_start("still no server");
        assert_eq!(
            *w.f.app.session().load_state(),
            failed("still no server"),
            "{stage:?}"
        );
    }
}

#[test]
fn a_retry_after_an_automatic_reload_shows_loading_and_does_not_leak() {
    let mut w = Fake::starting();
    w.answer(Response::Home(Err("no server".into())));
    w.worker.reload();
    w.press(KeyCode::Char('r'));
    w.poll();
    assert_eq!(*w.f.app.session().load_state(), LoadState::Loading);

    w.answer(Response::Home(Err("again".into())));
    w.worker.reload();
    w.poll();
    assert_eq!(
        *w.f.app.session().load_state(),
        LoadState::Failed("again".into())
    );
    assert!(w.requests.try_iter().count() >= 2);
}

#[test]
fn a_retry_during_a_failing_start_does_not_leak_into_the_next_automatic_reload() {
    for stage in [Stage::Home, Stage::FirstLoad] {
        let mut w = Fake::starting_at(stage);
        w.fail_start("no server");
        w.worker.reload();
        w.poll();
        // `r` while the automatic retry is on its way, which fails too and takes the
        // retry with it.
        w.press(KeyCode::Char('r'));
        w.fail_start("again");
        w.clear_requests();

        w.worker.reload();
        w.poll();
        let failed = LoadState::Failed("again".into());
        assert_eq!(*w.f.app.session().load_state(), failed, "{stage:?}");
        assert!(w.sent_start(stage), "{stage:?}");
    }
}

#[test]
fn a_reload_asked_during_a_failed_start_or_first_load_does_not_try_again() {
    for stage in [Stage::Home, Stage::FirstLoad] {
        let mut w = Fake::starting_at(stage);
        w.worker.reload();
        w.fail_start("no server");
        let failed = LoadState::Failed("no server".into());
        assert_eq!(*w.f.app.session().load_state(), failed, "{stage:?}");
        assert!(!w.worker.pending(), "{stage:?}");
        assert!(
            matches!(w.requests.try_recv(), Err(TryRecvError::Empty)),
            "{stage:?}: only the first request"
        );
    }
}

#[test]
fn a_failed_first_load_says_why_inside_the_tui() {
    let mut w = Fake::starting();
    w.answer(Response::Home(Ok(None)));
    w.fail_load();
    assert_eq!(
        *w.f.app.session().load_state(),
        LoadState::Failed("no".into())
    );
    assert!(w.f.app.chrome().status().is_none());
}

#[test]
fn keys_typed_before_the_first_data_wait_for_it() {
    let mut w = Fake::starting();
    assert_eq!(w.requests.try_iter().count(), 1);
    for code in ['a', 'x', 'q'] {
        w.push(KeyCode::Char(code));
    }
    w.queue.push(Msg::Paste("text".into()), &w.worker, &w.f.app);
    assert_eq!(w.queue.waiting(), 4);
    let handled = w.drain();
    assert!(!handled);
    assert_eq!(w.queue.waiting(), 4);
    assert_eq!(*w.f.app.modal(), Modal::None);

    w.answer(Response::Home(Ok(None)));
    w.answer_load();
    w.drain();
    assert_eq!(w.queue.waiting(), 0);
    assert!(
        !w.f.app.session().quitting(),
        "the q was text for the input"
    );
    assert!(matches!(w.f.app.modal(), Modal::Input(_)));
}

#[test]
fn pasting_goes_through_the_queue_in_order() {
    let mut w = Fake::new();
    w.press(KeyCode::Char('a'));
    w.paste("pasted");
    assert_eq!(input_text(&w.f.app), "pasted");

    // Behind a key held by a write, it lands after that key.
    let mut w = Fake::new();
    w.press_all(['x', 'a'].map(KeyCode::Char));
    w.paste("later");
    assert_eq!(w.queue.waiting(), 2);
    assert_eq!(*w.f.app.modal(), Modal::None);
    w.write_and_reload_done();
    assert_eq!(w.queue.waiting(), 0);
    assert_eq!(input_text(&w.f.app), "later");
}

#[test]
fn quitting_acts_at_once_when_it_is_next_before_the_first_data() {
    let mut w = Fake::starting();
    w.press(KeyCode::Char('q'));
    assert!(w.f.app.session().quitting());
}

#[test]
fn ctrl_c_quits_at_once_behind_held_keys() {
    let mut w = Fake::starting();
    w.push(KeyCode::Char('a'));
    w.push(KeyCode::Char('x'));
    w.push(ctrl('c'));
    assert_eq!(w.queue.waiting(), 1);
    w.drain();
    assert!(w.f.app.session().quitting());
}

#[test]
fn held_keys_are_dropped_when_the_first_load_fails() {
    let mut w = Fake::starting();
    assert_eq!(w.requests.try_iter().count(), 1);
    w.push(KeyCode::Char('a'));
    w.push(KeyCode::Char('x'));
    assert_eq!(w.queue.waiting(), 2);
    w.answer(Response::Home(Err("no server".into())));
    assert!(matches!(
        w.f.app.session().load_state(),
        LoadState::Failed(_)
    ));
    w.drain();
    assert_eq!(w.queue.waiting(), 0);
    // Keys typed on the failure screen are ignored too.
    w.push(KeyCode::Char('a'));
    assert_eq!(w.queue.waiting(), 0);
}

#[test]
fn only_a_load_before_the_first_data_may_start_the_server() {
    let mut w = Fake::starting();
    assert!(matches!(w.requests.try_recv(), Ok(Request::FindHome(_))));
    w.answer(Response::Home(Ok(None)));
    assert!(w.first());
    w.fail_load();

    // The user's retry after the home was found.
    w.worker.retry();
    w.poll();
    assert!(w.first());
    w.answer_load();
    assert_eq!(*w.f.app.session().load_state(), LoadState::Ready);

    w.worker.reload();
    w.poll();
    assert!(!w.first());
}

#[test]
fn a_first_load_lets_the_client_start_the_server_again() {
    let client = nudod();
    let load = Load::of(&fixture().app);
    for first in [false, true] {
        // The state after the home was found.
        client.set_start_tried(true);
        let (requests, incoming) = std::sync::mpsc::channel();
        let (done, responses) = std::sync::mpsc::channel::<Response>();
        requests
            .send(Request::Load {
                load: load.clone(),
                first,
                generation: 1,
            })
            .unwrap();
        // The thread ends when the sender is gone.
        drop(requests);
        crate::tui::runtime::worker::serve(&client, &incoming, &done);
        // Nothing else can answer, so a missing answer fails instead of waiting forever.
        drop(done);
        responses.recv().unwrap();
        assert_eq!(client.start_tried(), !first);
    }
}

#[test]
fn a_second_add_dropped_by_a_failed_one_is_told_on_the_way_out() {
    let mut w = Fake::new();
    w.add("first");
    // The New task prompt closed with the first add, and opening it again waits for it.
    w.press_all([
        key(KeyCode::Char('a')),
        key(KeyCode::Char('B')),
        key(KeyCode::Enter),
        ctrl('c'),
    ]);
    assert_eq!(w.queue.waiting(), 4);
    w.fail_write();
    assert!(w.f.app.session().quitting());
    // The failure names the add, whose text came back to the input and stayed unsent.
    let failure = fl!("tui-error-add-failed", title = "first", error = "no");
    let unsent = fl!("tui-error-unsent-text", text = "first");
    assert_eq!(
        w.queue.parting_failure(&w.f.app),
        Some(format!("{failure}\n{unsent}"))
    );
    // Only the first add was ever sent.
    assert_eq!(w.requests.try_iter().count(), 1);
}

#[test]
fn a_dropped_toggle_gives_the_generic_line() {
    let mut w = Fake::new();
    w.press(KeyCode::Char('x'));
    // A second `space` on the same task would be dropped as a held key.
    w.down_to_another_task();
    w.press_all([key(KeyCode::Char('x')), ctrl('c')]);
    w.fail_write();
    assert!(w.f.app.session().quitting());
    let why = w.queue.parting_failure(&w.f.app).unwrap();
    assert_eq!(why.lines().next(), Some("no"));
    assert_eq!(why.lines().count(), 2, "{why}");
}

#[test]
fn the_parting_line_names_the_unsent_text_only_if_the_input_has_some() {
    let unknown = fl!("tui-write-unknown");
    // The subtask input closes as its task goes out, so leaving while it is on its way
    // names no unsent text: the add itself is the one that may not have been saved.
    let mut w = Fake::new();
    w.f.app.select_task(w.f.today);
    w.press(KeyCode::Right);
    w.open_add();
    w.type_in("one");
    w.press_all([key(KeyCode::Enter), ctrl('c'), ctrl('c')]);
    assert_eq!(*w.f.app.modal(), Modal::None);
    assert!(w.f.app.session().quitting());
    let why = w.queue.parting_failure(&w.f.app).unwrap();
    assert!(why.starts_with(&unknown), "{why}");
    assert!(!why.contains("two"), "{why}");

    // An empty input says nothing of it: a search opened behind a move never sent.
    let (mut w, _) = Fake::reorderable();
    w.press_all(['+', 'k', 's'].map(KeyCode::Char));
    assert_eq!(input_text(&w.f.app), "");
    w.press_all([ctrl('c'), ctrl('c')]);
    assert!(w.f.app.session().quitting());
    let unsent = fl!("tui-error-unsent");
    assert_eq!(
        w.queue.parting_failure(&w.f.app),
        Some(format!("{unknown}\n{unsent}"))
    );
}

#[test]
fn leaving_at_once_names_the_add_it_did_not_send() {
    let mut w = Fake::new();
    w.add("first");
    w.press_all([
        key(KeyCode::Char('a')),
        key(KeyCode::Char('B')),
        key(KeyCode::Enter),
        ctrl('c'),
        ctrl('c'),
    ]);
    assert!(w.f.app.session().quitting());
    let why = w.queue.parting_failure(&w.f.app).unwrap();
    assert!(why.contains("may or may not"), "{why}");
    assert!(why.contains("was not saved"), "{why}");
}

/// One effect of each kind. The `match` has no wildcard, so a new effect has to be added
/// here, and so to the tests that go through them all.
#[expect(clippy::too_many_lines, reason = "one literal per kind of effect")]
fn all_effects() -> Vec<Effect> {
    let (id, project) = (TaskId::now_v7(), ProjectId::now_v7());
    let effects = vec![
        Effect::Reload,
        Effect::EditInEditor(InEditor::Notes(id)),
        Effect::SetDone {
            id,
            done: true,
            before: None,
        },
        Effect::Add {
            project: None,
            parent: None,
            title: "x".into(),
            due: None,
            labels: Vec::new(),
        },
        Effect::SetTitle(id, "x".into()),
        Effect::SetStage {
            id,
            stage: None,
            issue: None,
        },
        Effect::SetDue {
            id,
            due: None,
            time: DueTime::Keep,
            before: None,
        },
        notes_effect(id, "x", ""),
        Effect::Move {
            id,
            project,
            name: "x".into(),
            before: None,
        },
        Effect::Reparent {
            id,
            parent: None,
            name: None,
            before: None,
        },
        Effect::MoveMany {
            tasks: vec![(id, None)],
            to: crate::tui::shared::effect::MoveTo::Parent {
                id: None,
                name: None,
            },
        },
        Effect::AskLabels {
            ids: vec![id],
            project,
        },
        Effect::SetLabelsMany {
            tasks: vec![(id, None)],
            add: vec!["x".into()],
            remove: Vec::new(),
        },
        Effect::SetStageMany {
            tasks: vec![(id, None)],
            skipped: 0,
        },
        Effect::AskProjectLabels { project: None },
        Effect::SetLabels {
            id,
            add: vec!["x".into()],
            remove: Vec::new(),
            before: None,
        },
        Effect::EditTask {
            id,
            title: Some("x".into()),
            due: None,
            add_labels: Vec::new(),
            remove_labels: Vec::new(),
            before: None,
        },
        Effect::AskDeleteTask {
            id,
            title: "x".into(),
        },
        Effect::AskDeleteTasks { ids: vec![id] },
        Effect::Delete(id),
        Effect::DeleteMany(vec![id]),
        Effect::AddComment {
            id,
            author: String::new(),
            body: "x".into(),
            reply_to: None,
            ready: false,
            released: false,
        },
        Effect::EditComment {
            id: CommentId::now_v7(),
            body: "x".into(),
        },
        Effect::DeleteComment(CommentId::now_v7()),
        Effect::AddDependency {
            task: id,
            depends_on: id,
        },
        Effect::RemoveDependency {
            task: id,
            depends_on: id,
        },
        Effect::Reorder(id, Anchor::After(id)),
        Effect::Undo {
            entry: crate::tui::shared::undo::Undo::Deleted { id },
            last: true,
        },
        Effect::RenameProject(project, "x".into()),
        Effect::SetStages {
            project,
            set: nudo_core::api::SetStages {
                stages: nudo_core::model::StageDef::MANDATORY.to_vec(),
                moves: std::collections::BTreeMap::default(),
            },
        },
        Effect::UpdateLabel {
            id: nudo_core::model::LabelId::now_v7(),
            name: "x".into(),
            patch: nudo_core::api::UpdateLabel::default(),
        },
        Effect::DeleteLabel {
            id: nudo_core::model::LabelId::now_v7(),
            name: "x".into(),
        },
        Effect::AskDeleteProject {
            id: project,
            name: "x".into(),
        },
        Effect::DeleteProject {
            id: project,
            name: "x".into(),
        },
        Effect::SaveSetting {
            key: "tui.density",
            value: "compact".into(),
        },
        Effect::SaveServer {
            url: "http://x".into(),
        },
        Effect::SwitchServer {
            url: "https://x".into(),
        },
        Effect::UseLocalServer,
        Effect::RemoveRemote {
            url: "https://x".into(),
        },
        Effect::SaveBackupDir { dir: "/x".into() },
        Effect::RestartLocalServer,
        Effect::AnswerInvitation(Answer {
            accept: true,
            project,
            name: "x".into(),
            keys: vec!["k".into()],
        }),
    ];
    for effect in &effects {
        match effect {
            Effect::Reload
            | Effect::OpenLink(_)
            | Effect::EditInEditor(_)
            | Effect::Upgrade
            | Effect::Relaunch
            | Effect::SetDone { .. }
            | Effect::Add { .. }
            | Effect::SetTitle(..)
            | Effect::SetStage { .. }
            | Effect::SetDue { .. }
            | Effect::SetNotes { .. }
            | Effect::Move { .. }
            | Effect::Reparent { .. }
            | Effect::MoveMany { .. }
            | Effect::AskLabels { .. }
            | Effect::AskProjectLabels { .. }
            | Effect::SetLabels { .. }
            | Effect::SetLabelsMany { .. }
            | Effect::SetStageMany { .. }
            | Effect::EditTask { .. }
            | Effect::AskDeleteTask { .. }
            | Effect::AskDeleteTasks { .. }
            | Effect::Delete(_)
            | Effect::DeleteMany(_)
            | Effect::AddComment { .. }
            | Effect::EditComment { .. }
            | Effect::DeleteComment(_)
            | Effect::AddDependency { .. }
            | Effect::RemoveDependency { .. }
            | Effect::Reorder(..)
            | Effect::Undo { .. }
            | Effect::RenameProject(..)
            | Effect::SetStages { .. }
            | Effect::UpdateLabel { .. }
            | Effect::DeleteLabel { .. }
            | Effect::AskDeleteProject { .. }
            | Effect::DeleteProject { .. }
            | Effect::SaveSetting { .. }
            | Effect::SaveServer { .. }
            | Effect::SwitchServer { .. }
            | Effect::UseLocalServer
            | Effect::RemoveRemote { .. }
            | Effect::SaveBackupDir { .. }
            | Effect::RestartLocalServer
            | Effect::AnswerInvitation(_) => {}
        }
    }
    effects
}

#[test]
fn only_effects_that_change_something_write() {
    for effect in all_effects() {
        // A reload and the editor never reach the worker; asking to delete only counts.
        let reads = matches!(
            effect,
            Effect::Reload
                | Effect::EditInEditor(_)
                | Effect::AskDeleteTask { .. }
                | Effect::AskDeleteTasks { .. }
                | Effect::AskLabels { .. }
                | Effect::AskProjectLabels { .. }
                | Effect::AskDeleteProject { .. }
                | Effect::SaveSetting { .. }
                | Effect::SaveServer { .. }
                | Effect::SwitchServer { .. }
                | Effect::UseLocalServer
                | Effect::RemoveRemote { .. }
                | Effect::SaveBackupDir { .. }
                | Effect::RestartLocalServer
        );
        assert_eq!(effect.writes(), !reads, "{effect:?}");
    }
}

#[test]
fn an_effect_that_writes_nothing_holds_the_keys_but_is_not_saving_and_does_not_reload() {
    let mut w = Fake::new();
    let id = w.f.app.data().tasks()[0].id;
    w.send_effect(Effect::AskDeleteTask {
        id,
        title: "x".into(),
    });
    assert!(w.worker.busy() && !w.worker.saving());

    w.answer(done());
    assert!(!w.worker.busy() && !w.worker.pending());
    assert_eq!(w.loads().len(), 0, "nothing changed, nothing to reload");
}

#[test]
fn nothing_to_undo_says_so_without_asking_the_worker() {
    let mut w = Fake::new();
    w.press(KeyCode::Char('u'));
    assert_eq!(
        w.f.app.chrome().status().map(|s| s.text.as_str()),
        Some("Nothing to undo")
    );
    assert!(!w.worker.pending());
    assert!(
        matches!(w.requests.try_recv(), Err(TryRecvError::Empty)),
        "nothing was sent"
    );
}

#[test]
fn an_effect_that_writes_is_saving_and_reloads() {
    let mut w = Fake::new();
    let id = w.f.app.data().tasks()[0].id;
    w.send_effect(Effect::SetTitle(id, "x".into()));
    assert!(w.worker.busy() && w.worker.saving());

    w.answer(done());
    assert!(w.worker.saving(), "its reload is part of it");
    assert_eq!(w.loads().len(), 1);
}

/// `N` with the editor leaving `edited`, through the queue: the requests sent, and the
/// task the editor was opened on.
fn notes_in_the_editor(edited: crate::error::Result<Option<String>>) -> (Fake, Option<InEditor>) {
    let mut w = Fake::new();
    let later = w.f.later;
    w.f.app.select_task(later);
    w.push(KeyCode::Char('N'));
    let mut opened = None;
    let mut edited = Some(edited);
    w.queue.drain(&mut w.worker, &mut w.f.app, |_, what| {
        opened = Some(what);
        edited.take().expect("the editor opens once")
    });
    (w, opened)
}

/// The editor needs the terminal, so it runs on the main thread: only notes that changed
/// go to the worker.
#[test]
fn the_editor_runs_on_the_main_thread() {
    let (w, opened) = notes_in_the_editor(Ok(Some("call Ana".into())));
    assert_eq!(opened, Some(InEditor::Notes(w.f.later)));
    assert_eq!(w.effects(), [notes_effect(w.f.later, "call Ana", "")]);
    assert!(w.worker.saving());

    // Unchanged: nothing goes, and nothing holds the keys.
    let (w, opened) = notes_in_the_editor(Ok(None));
    assert_eq!(opened, Some(InEditor::Notes(w.f.later)));
    assert!(
        matches!(w.requests.try_recv(), Err(TryRecvError::Empty)),
        "nothing was sent"
    );
    assert!(!w.worker.busy());

    // The editor failed: the footer says why, and nothing goes.
    let (w, _) = notes_in_the_editor(Err(Error::Io("vi: not found".into())));
    assert!(
        matches!(w.requests.try_recv(), Err(TryRecvError::Empty)),
        "nothing was sent"
    );
    let status = w.f.app.chrome().status().expect("a message");
    assert_eq!(
        (status.text.as_str(), status.error),
        ("vi: not found", true)
    );
}

#[test]
fn r_reloads_nothing_once_loaded() {
    let mut w = Fake::new();
    w.press_all([KeyCode::Char('r'), KeyCode::Char('r')]);
    assert_eq!(w.started(), 0, "the live events keep the data fresh");
    assert!(!w.worker.busy());
}

/// Polls until the write on its way has been answered, and returns whether a reload was
/// asked for after it.
fn reload_after_write(s: &mut Session) -> bool {
    let deadline = Instant::now() + Duration::from_secs(5);
    while s.worker.writing() {
        assert!(Instant::now() < deadline, "stuck");
        s.worker.poll(&mut s.app);
        std::thread::sleep(Duration::from_millis(1));
    }
    s.worker.pending()
}

#[test]
fn counting_the_tasks_of_a_project_opens_the_dialog_without_a_reload() {
    let mut s = session(&[]);
    let project = other_project(&s);
    crate::tui::load(&s.client, &mut s.app).unwrap();
    s.app.open_view(View::Project(project));

    s.ask_delete_project(project);
    assert!(s.worker.busy() && !s.worker.saving());
    assert!(!reload_after_write(&mut s));
    assert_eq!(
        *s.app.modal(),
        Modal::Confirm(asking_project(project, "p", 1, 0))
    );
}

#[test]
fn asking_to_delete_an_empty_project_deletes_it_and_reloads() {
    let mut s = session(&[]);
    let project = other_project(&s);
    let task = s
        .server_tasks()
        .into_iter()
        .find(|t| t.project_id == project);
    s.client.delete_task(task.unwrap().id).unwrap();
    crate::tui::load(&s.client, &mut s.app).unwrap();
    s.app.open_view(View::Project(project));

    s.ask_delete_project(project);
    assert!(reload_after_write(&mut s));
    s.pump();
    assert!(
        !s.app
            .data()
            .projects()
            .iter()
            .any(|p| p.project.id == project)
    );
}

#[test]
fn j_and_k_write_nothing_until_the_keys_stop() {
    let (mut w, [one, two]) = Fake::reorderable();
    for _ in 0..3 {
        w.press_all(['k', 'j'].map(KeyCode::Char));
    }
    w.press(KeyCode::Char('k'));
    assert_eq!(w.reorders(), []);
    assert!(!w.worker.busy());

    w.f.app.flush_reorders(Instant::now());
    w.drain();
    // No date lists them against their position, so up is after.
    assert_eq!(w.reorders(), [(one, Anchor::After(two))]);
    assert!(w.worker.writing());
}

#[test]
fn a_key_that_writes_goes_after_the_move() {
    let (mut w, [one, two]) = Fake::reorderable();
    w.press_all(['k', '+'].map(KeyCode::Char));
    assert_eq!(w.reorders(), [(one, Anchor::After(two))]);
    assert_eq!(w.queue.waiting(), 1, "the postponing waits for it");
}

#[test]
fn quitting_sends_the_move_and_waits_for_it() {
    let (mut w, _) = Fake::reorderable();
    w.press_all(['k', 'q'].map(KeyCode::Char));
    assert_eq!(w.reorders().len(), 1);
    assert!(!w.f.app.session().quitting());
    w.answer(done());
    w.drain();
    assert!(w.f.app.session().quitting());
    assert_eq!(w.queue.parting_failure(&w.f.app), None);
}

#[test]
fn a_move_waits_for_the_reload_of_the_write_before_it() {
    let mut w = Fake::reload_on_its_way();
    let mut tasks = w.f.app.data().tasks().to_vec();
    let one = task("one", w.f.nudo, None, None);
    let one_id = one.id;
    tasks.push(one);
    w.f.app.set_data(
        w.f.app.data().projects().to_vec(),
        tasks,
        w.f.app.data().older().clone(),
    );
    let someday =
        w.f.app
            .data()
            .tasks()
            .iter()
            .find(|t| t.title == "someday")
            .unwrap()
            .id;
    w.f.app.select_task(someday);
    w.f.app.handle_key(key(KeyCode::Char('k')));
    assert!(w.f.app.reorder_pending());
    w.f.app.flush_reorders(Instant::now());
    w.drain();
    assert!(
        w.reorders().is_empty(),
        "not while the reload is on its way"
    );

    w.answer_load();
    w.drain();
    assert_eq!(w.reorders(), [(someday, Anchor::After(one_id))]);
    assert_eq!(w.queue.waiting(), 1, "`+` goes after it");
}

#[test]
fn j_and_k_go_ahead_of_a_write() {
    let (mut w, _) = Fake::reorderable();
    w.press(KeyCode::Char('+'));
    assert!(w.worker.writing());
    w.press(KeyCode::Char('k'));
    assert_eq!(w.queue.waiting(), 0);
    assert!(w.f.app.reorder_pending());
    w.f.app.flush_reorders(Instant::now());
    w.drain();
    assert!(w.reorders().is_empty(), "one write at a time");
}

#[test]
fn switching_view_sends_the_move() {
    let (mut w, [one, two]) = Fake::reorderable();
    w.press_all(['k', '1'].map(KeyCode::Char));
    assert_eq!(w.f.app.list().view(), View::Today);
    assert_eq!(w.reorders(), [(one, Anchor::After(two))]);
}

#[test]
fn a_failed_move_puts_the_task_back_and_reloads() {
    let (mut w, [one, two]) = Fake::reorderable();
    let before = titles(&w.f.app);
    w.press(KeyCode::Char('k'));
    assert_ne!(titles(&w.f.app), before);
    w.f.app.flush_reorders(Instant::now());
    w.drain();
    assert_eq!(w.reorders(), [(one, Anchor::After(two))]);

    w.answer(failed());
    assert_eq!(titles(&w.f.app), before);
    assert_eq!(w.f.app.chrome().status().unwrap().text, "no");
    assert!(matches!(w.requests.try_recv(), Ok(Request::Load { .. })));
}

#[test]
fn a_second_ctrl_c_tells_of_a_move_never_sent() {
    let (mut w, _) = Fake::reorderable();
    w.press_all([key(KeyCode::Char('+')), key(KeyCode::Char('k')), ctrl('c')]);
    assert!(!w.f.app.session().quitting());
    w.press(ctrl('c'));
    assert!(w.f.app.session().quitting());
    let why = w.queue.parting_failure(&w.f.app).unwrap();
    assert!(why.ends_with(&fl!("tui-error-unsent")), "{why}");
}

#[test]
fn moves_reach_the_server_before_quitting() {
    let mut s = session(&["a", "b", "c"]);
    s.press(KeyCode::Char('j'));
    s.press(KeyCode::Char('j'));
    s.press(KeyCode::Char('q'));
    s.pump();
    assert!(s.app.session().quitting());
    let mut tasks = s.server_tasks();
    tasks.sort_by(|a, b| a.position.total_cmp(&b.position));
    let order: Vec<&str> = tasks.iter().map(|t| t.title.as_str()).collect();
    assert_eq!(order, ["b", "c", "a"]);
}

#[test]
fn a_due_move_behind_a_write_does_not_wake_the_loop_at_once() {
    let (mut w, _) = Fake::reorderable();
    w.press(KeyCode::Char('k'));
    let wait = w.worker.reorder_wait(&w.f.app, Instant::now()).unwrap();
    assert!(wait > Duration::ZERO && wait <= REORDER_DEBOUNCE);
    w.press(KeyCode::Char('+'));
    assert!(w.worker.busy());
    w.press(KeyCode::Char('k'));
    w.f.app.flush_reorders(Instant::now());
    // The busy poll wakes it up once the worker is free.
    assert_eq!(w.worker.reorder_wait(&w.f.app, Instant::now()), None);
}

#[test]
fn a_failed_write_drops_the_moves_not_sent_and_puts_the_tasks_back() {
    let (mut w, _) = Fake::reorderable();
    w.press(KeyCode::Char('+'));
    let before = titles(&w.f.app);
    w.press(KeyCode::Char('k'));
    assert_ne!(titles(&w.f.app), before);

    w.fail_write();
    assert!(!w.f.app.reorder_pending());
    assert_eq!(titles(&w.f.app), before);
    assert_eq!(w.reorders(), []);
}

#[test]
fn asking_to_delete_a_task_goes_after_its_move() {
    let (mut w, [one, two]) = Fake::reorderable();
    w.press(KeyCode::Char('k'));
    w.press(KeyCode::Delete);
    assert_eq!(w.reorders(), [(one, Anchor::After(two))]);
    assert_eq!(w.queue.waiting(), 1, "the question waits for the move");

    w.write_and_reload_done();
    let asked: Vec<TaskId> = w
        .effects()
        .into_iter()
        .filter_map(|effect| match effect {
            Effect::AskDeleteTask { id, .. } => Some(id),
            _ => None,
        })
        .collect();
    assert_eq!(asked, [one]);
}

#[test]
fn deleting_a_subtask_goes_after_its_move() {
    let mut w = Fake::new();
    let second = task("second subtask", w.f.nudo, None, Some(w.f.today));
    let second_id = second.id;
    let mut tasks = w.f.app.data().tasks().to_vec();
    tasks.push(second);
    w.f.app.set_data(
        w.f.app.data().projects().to_vec(),
        tasks,
        w.f.app.data().older().clone(),
    );
    w.f.app.select_task(w.f.today);
    w.press_all([KeyCode::Right, KeyCode::Down]);
    assert_eq!(w.f.app.detail_subtask().map(|t| t.id), Some(w.f.child));
    w.press_all([KeyCode::Char('j'), KeyCode::Delete]);
    assert_eq!(w.reorders(), [(w.f.child, Anchor::After(second_id))]);
    assert_eq!(
        *w.f.app.modal(),
        Modal::None,
        "the question waits for the move"
    );

    w.write_and_reload_done();
    let asked: Vec<TaskId> = w
        .effects()
        .into_iter()
        .filter_map(|effect| match effect {
            Effect::AskDeleteTask { id, .. } => Some(id),
            _ => None,
        })
        .collect();
    assert_eq!(asked, [w.f.child]);
}

/// A session with a task that has an open and a completed subtask, the task selected.
fn with_subtasks() -> (Session, TaskId) {
    let mut s = session(&["parent"]);
    let parent = s.app.data().tasks()[0].clone();
    for title in ["open one", "done one"] {
        let subtask = s
            .client
            .add_task(&NewTask {
                stage: None,
                id: None,
                project_id: parent.project_id,
                parent_id: Some(parent.id),
                title: title.into(),
                notes_md: String::new(),
                due_date: None,
                due_time: None,
                labels: Vec::new(),
            })
            .unwrap();
        if title == "done one" {
            s.client.complete(subtask.id, None).unwrap();
        }
    }
    crate::tui::load(&s.client, &mut s.app).unwrap();
    s.app.select_task(parent.id);
    (s, parent.id)
}

#[test]
fn deleting_a_task_asks_with_its_subtasks_counted_on_the_server() {
    let (mut s, parent) = with_subtasks();
    s.press(KeyCode::Delete);
    s.pump();
    assert_eq!(
        *s.app.modal(),
        Modal::Confirm(asking_task(parent, "parent", 1, 1))
    );
    assert_eq!(s.server_tasks().len(), 3, "only counted");

    s.press(KeyCode::Char('n'));
    s.pump();
    assert_eq!(*s.app.modal(), Modal::None);
    assert_eq!(s.server_tasks().len(), 3);
    assert!(s.app.task(parent).is_some());

    s.press(KeyCode::Delete);
    s.pump();
    s.press(KeyCode::Char('y'));
    s.pump();
    assert_eq!(s.server_tasks(), []);

    s.press(KeyCode::Char('u'));
    s.pump();
    assert_eq!(s.server_tasks().len(), 3, "the subtasks come back too");
    assert!(s.app.task(parent).is_some());
}

#[test]
fn a_dropped_task_question_says_so_in_the_footer() {
    let (mut s, parent) = with_subtasks();
    let title = s.app.task(parent).unwrap().title.clone();
    s.send(Effect::AskDeleteTask { id: parent, title });
    s.press(KeyCode::Char('?'));
    s.pump();
    assert!(matches!(s.app.modal(), Modal::Help(_)));
    let status = s.app.chrome().status().expect("a notice");
    assert!(!status.error);
    assert!(status.text.contains("not started"), "{}", status.text);
    assert_eq!(s.server_tasks().len(), 3);
}

#[test]
fn a_move_reaches_the_server_before_the_task_is_deleted() {
    let mut s = session(&["a", "b", "c"]);
    let a = s
        .app
        .data()
        .tasks()
        .iter()
        .find(|t| t.title == "a")
        .unwrap()
        .id;
    s.press(KeyCode::Char('j'));
    s.press(KeyCode::Delete);
    s.pump();
    assert_eq!(*s.app.modal(), Modal::Confirm(asking_task(a, "a", 0, 0)));
    let order = |s: &Session| {
        let mut tasks = s.server_tasks();
        tasks.sort_by(|a, b| a.position.total_cmp(&b.position));
        tasks.into_iter().map(|t| t.title).collect::<Vec<_>>()
    };
    assert_eq!(order(&s), ["b", "a", "c"]);

    s.press(KeyCode::Char('y'));
    s.pump();
    assert_eq!(order(&s), ["b", "c"]);
}

/// A session with one task, labelled `bug` and `ui`, open in the detail of a frame drawn
/// at 120×24: the task, and where its pills are, in order.
fn labelled_session() -> (Session, TaskId, Vec<(u16, u16)>) {
    let mut s = session(&["tagged"]);
    let id = s.server_tasks()[0].id;
    let patch = nudo_core::model::TaskPatch {
        add_labels: vec!["bug".into(), "ui".into()],
        ..Default::default()
    };
    s.client.edit_task(&id.to_string(), &patch).unwrap();
    crate::tui::load(&s.client, &mut s.app).unwrap();
    select(&mut s.app, id);
    s.press(KeyCode::Right);
    render(&mut s.app, 120, 24);
    let pills = s.app.frame_map().detail().unwrap().labels.iter();
    let pills = pills.map(|(area, _)| (area.x, area.y)).collect();
    (s, id, pills)
}

impl Session {
    /// A click at `at`, through the input queue, with no pump after it.
    fn click(&mut self, at: (u16, u16)) {
        let event = mouse(MouseEventKind::Down(MouseButton::Left), at);
        assert!(self.app.mouse_may_write(event));
        let msg = Msg::Mouse(event, Instant::now());
        self.queue.push(msg, &self.worker, &self.app);
        self.drain();
    }

    fn labels_of(&self, id: TaskId) -> Vec<String> {
        let task = self.client.task(&id.to_string()).unwrap();
        task.labels.into_iter().map(|l| l.name).collect()
    }
}

/// Two clicks on two pills, the second while the first write is on its way: it waits for
/// it, as a key that writes does, so both reach the server and both can be undone.
#[test]
fn a_click_that_takes_a_label_off_waits_for_the_write_before_it() {
    let (mut s, id, pills) = labelled_session();
    s.click(pills[0]);
    assert!(s.worker.busy());
    s.click(pills[1]);
    assert_eq!(s.queue.waiting(), 1, "the second click waits");
    s.pump();
    assert_eq!(s.labels_of(id), Vec::<String>::new());
    let undo = s.app.session().undo();
    assert!(
        matches!(undo, [Undo::Labels { .. }, Undo::Labels { .. }]),
        "{undo:?}"
    );
}

#[test]
fn a_click_on_a_pill_waits_for_a_key_s_write() {
    let (mut s, id, pills) = labelled_session();
    s.press(KeyCode::Char('+'));
    assert!(s.worker.busy());
    s.click(pills[0]);
    assert_eq!(s.queue.waiting(), 1, "the click waits");
    s.pump();
    assert_eq!(s.labels_of(id), ["ui"]);
    let task = s.client.task(&id.to_string()).unwrap();
    assert_eq!(task.due_date, day(TODAY).succ_opt());
    let undo = s.app.session().undo();
    assert!(
        matches!(undo, [Undo::Due { .. }, Undo::Labels { .. }]),
        "{undo:?}"
    );
}

/// The first click takes a label off and lets go of a sidebar shown by the focus, so the
/// pill leaves the cell: the second one does not act on where it was.
#[test]
fn a_second_click_where_a_pill_was_takes_no_other_label_off() {
    let (mut s, id, _) = labelled_session();
    s.app.set_sidebar(false);
    render(&mut s.app, 200, 24);
    for _ in 0..2 {
        s.press(KeyCode::Left);
        render(&mut s.app, 200, 24);
    }
    let pill = s.app.frame_map().detail().unwrap().labels[0].0;
    let (now, later) = (Instant::now(), Duration::from_millis(150));
    for now in [now, now + later] {
        for kind in [MouseEventKind::Down, MouseEventKind::Up] {
            let event = mouse(kind(MouseButton::Left), (pill.x, pill.y));
            (s.queue).push(Msg::Mouse(event, now), &s.worker, &s.app);
            s.drain();
            render(&mut s.app, 200, 24);
        }
    }
    s.pump();
    assert_eq!(s.labels_of(id), ["ui"]);
}

/// Only a press on a pill may write: not one elsewhere, not a drag, and not while
/// something is open over the panels.
#[test]
fn only_a_press_on_a_pill_may_write() {
    let (mut s, _, pills) = labelled_session();
    let at = |kind, (x, y)| mouse(kind, (x, y));
    let press = MouseEventKind::Down(MouseButton::Left);
    assert!(s.app.mouse_may_write(at(press, pills[0])));
    assert!(!s.app.mouse_may_write(at(press, (0, 0))));
    let drag = MouseEventKind::Drag(MouseButton::Left);
    assert!(!s.app.mouse_may_write(at(drag, pills[0])));
    s.press(KeyCode::Char('?'));
    assert!(!s.app.mouse_may_write(at(press, pills[0])));
    s.press(KeyCode::Esc);
    // The search input leaves the panels to the mouse: a press closes it, then acts.
    s.press(KeyCode::Char('s'));
    assert!(matches!(s.app.modal(), Modal::Input(_)));
    assert!(s.app.mouse_may_write(at(press, pills[0])));
    assert!(!s.app.mouse_may_write(at(press, (0, 0))));
}

/// A click on a pill with the search input open waits for the write before it, as one with
/// nothing open does.
#[test]
fn a_click_on_a_pill_with_the_search_open_waits_for_a_key_s_write() {
    let (mut s, id, pills) = labelled_session();
    s.press(KeyCode::Char('+'));
    assert!(s.worker.busy());
    s.press(KeyCode::Char('s'));
    s.click(pills[0]);
    assert_eq!(s.queue.waiting(), 1, "the click waits");
    s.pump();
    assert_eq!(s.labels_of(id), ["ui"]);
    assert_eq!(*s.app.modal(), Modal::None);
}

/// The ids of the tasks marked done or not done since the last look.
fn toggled(w: &Fake) -> Vec<TaskId> {
    w.effects()
        .into_iter()
        .filter_map(|effect| match effect {
            Effect::SetDone { id, .. } => Some(id),
            _ => None,
        })
        .collect()
}

#[test]
fn holding_space_sends_one_toggle_while_it_is_on_its_way() {
    let mut w = Fake::new();
    w.f.app.select_task(w.f.late);
    w.press_all([KeyCode::Char('x'); 5]);
    assert_eq!(toggled(&w), [w.f.late]);
    assert_eq!(w.queue.waiting(), 0, "the repeats are dropped, not queued");

    // Its reload is part of it.
    w.answer(done());
    assert!(!w.worker.writing() && w.worker.busy());
    w.press(KeyCode::Char('x'));
    assert_eq!(w.queue.waiting(), 0);
    w.answer_load();
    w.drain();
    assert_eq!(toggled(&w), []);
    assert_eq!(w.worker.toggling(), None);

    // Once it has ended, the key toggles again.
    w.press(KeyCode::Char('x'));
    assert_eq!(toggled(&w), [w.f.late]);
}

#[test]
fn space_on_another_task_still_waits_behind_a_toggle() {
    let mut w = Fake::new();
    w.f.app.select_task(w.f.late);
    w.press(KeyCode::Char('x'));
    let next = w.down_to_another_task();
    w.press(KeyCode::Char('x'));
    assert_eq!(w.queue.waiting(), 1);
    assert_eq!(toggled(&w), [w.f.late]);
    w.write_and_reload_done();
    assert_eq!(toggled(&w), [next]);
    assert_eq!(w.queue.waiting(), 0);
}

#[test]
fn space_behind_other_waiting_keys_is_kept() {
    let mut w = Fake::new();
    w.f.app.select_task(w.f.late);
    w.press_all(['x', '+', 'x'].map(KeyCode::Char));
    assert_eq!(toggled(&w), [w.f.late]);
    assert_eq!(
        w.queue.waiting(),
        2,
        "behind `+` it may be text for an input"
    );
}

#[test]
fn holding_space_on_a_subtask_in_the_open_task_toggles_it_once() {
    let mut w = Fake::new();
    w.f.app.select_task(w.f.today);
    w.press_all([KeyCode::Right, KeyCode::Down]);
    assert_eq!(w.f.app.detail_subtask().map(|t| t.id), Some(w.f.child));
    w.press_all([KeyCode::Char('x'); 3]);
    assert_eq!(toggled(&w), [w.f.child]);
    assert_eq!(w.queue.waiting(), 0);
}

#[test]
fn the_toggle_target_is_a_task_with_nothing_open_over_the_panels() {
    let mut f = fixture();
    let space = key(KeyCode::Char('x'));
    f.app.select_task(f.late);
    assert_eq!(f.app.toggle_target(space), Some(f.late));
    assert_eq!(f.app.toggle_target(key(KeyCode::Char('+'))), None);
    f.app.select_row(0);
    assert!(matches!(
        f.app.list().selected_row(),
        Some(Row::Section { .. })
    ));
    assert_eq!(f.app.toggle_target(space), None, "a section header folds");
    f.app.select_task(f.late);
    f.press(KeyCode::Char('/'));
    assert_ne!(*f.app.modal(), Modal::None);
    assert_eq!(f.app.toggle_target(space), None, "it is text there");
    f.press(KeyCode::Esc);
    assert_eq!(*f.app.modal(), Modal::None);
    f.app.set_focus(Focus::Sidebar);
    assert_eq!(f.app.toggle_target(space), None);
}

#[test]
fn a_place_is_asked_to_the_closure_on_the_thread_and_comes_back_with_its_answer() {
    const WAIT: Duration = Duration::from_secs(5);
    let identity = nudo_core::project::ProjectIdentity {
        key: "example.com/me/repo".into(),
        aliases: Vec::new(),
        name: "repo".into(),
        kind: nudo_core::model::ProjectKind::Git,
        root: "/somewhere/repo".into(),
    };
    let (answers, responses) = mpsc::channel::<Response>();
    let worker = Worker::spawn(nudod(), answers);
    assert!(!worker.resolves_places());
    worker.place(identity.clone());
    assert!(
        responses.recv_timeout(Duration::from_millis(200)).is_err(),
        "nothing resolves places"
    );
    let worker = worker.with_places(Some(Arc::new(|_, asked| Err(asked.name.clone()))));
    assert!(worker.resolves_places());
    worker.place(identity.clone());
    match responses.recv_timeout(WAIT) {
        Ok(Response::Place(asked, Err(why))) => {
            assert_eq!(asked, identity);
            assert_eq!(why, "repo");
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn the_answer_about_a_place_reloads_only_when_it_is_still_the_place_followed() {
    let mut w = Fake::new();
    let identity = nudo_core::project::ProjectIdentity {
        key: "example.com/me/new".into(),
        aliases: Vec::new(),
        name: "new".into(),
        kind: nudo_core::model::ProjectKind::Git,
        root: "/somewhere/new".into(),
    };
    w.f.app.follow(identity.clone());
    assert_eq!(w.f.app.place_to_ask(), Some(identity.clone()));
    let created = w.f.other;
    assert!(!w.worker.pending());
    // The user moved on meanwhile: the project stays created, nothing more.
    let moved = nudo_core::project::ProjectIdentity {
        key: "elsewhere".into(),
        ..identity.clone()
    };
    w.f.app.follow(moved);
    w.answer(Response::Place(identity.clone(), Ok(Some(created))));
    assert!(!w.worker.pending());
    w.f.app.follow(identity.clone());
    assert_eq!(w.f.app.place_to_ask(), Some(identity.clone()));
    w.answer(Response::Place(identity, Ok(Some(created))));
    assert!(w.worker.pending(), "the reload shows the new project");
}

/// An invitation to the project `name` with these keys.
fn invitation(name: &str, keys: &[&str]) -> ProjectInvitation {
    ProjectInvitation {
        project_id: ProjectId::now_v7(),
        name: name.into(),
        keys: keys.iter().map(ToString::to_string).collect(),
        role: Role::Editor,
        invited_by: "marta".into(),
        invited_at: chrono::DateTime::UNIX_EPOCH,
    }
}

impl Fake {
    /// A write on its way and, over it, the popup of these invitations, on screen.
    fn answering(invitations: &[ProjectInvitation]) -> Self {
        let mut w = Self::new();
        w.f.app.set_invitations(invitations.to_vec());
        w.press_all(['x', 'I'].map(KeyCode::Char));
        w.f.screen();
        w.clear_requests();
        w
    }

    /// The write ends, and its reload brings these invitations.
    fn reload_with(&mut self, invitations: &[ProjectInvitation]) {
        self.answer(done());
        let data = Loaded::of(
            self.f.app.data().projects().to_vec(),
            self.f.app.data().tasks().to_vec(),
        )
        .with_invitations(invitations.to_vec());
        let response = answer_with(&self.worker, Ok(data));
        self.answer(response);
        self.drain();
    }

    /// Answers with `how`: its key, or a click on the button that says it.
    fn answer_invitation(&mut self, how: &str) {
        if let [key] = how.chars().collect::<Vec<_>>()[..] {
            self.press(KeyCode::Char(key));
            return;
        }
        let at = spot(&self.f.screen(), how);
        let down = mouse(MouseEventKind::Down(MouseButton::Left), at);
        let msg = Msg::Mouse(down, Instant::now());
        self.queue.push(msg, &self.worker, &self.f.app);
        self.drain();
    }
}

const ANSWERS: [&str; 4] = ["a", "d", "a accept", "d decline"];

#[test]
fn an_answer_held_by_a_write_goes_out_when_its_invitation_is_as_it_was() {
    let first = invitation("aaa", &["git:host/aaa"]);
    for how in ANSWERS {
        let mut w = Fake::answering(std::slice::from_ref(&first));
        w.answer_invitation(how);
        assert_eq!(w.queue.waiting(), 1, "{how}");
        w.reload_with(std::slice::from_ref(&first));
        let sent = Effect::AnswerInvitation(Answer {
            accept: how.starts_with('a'),
            project: first.project_id,
            name: "aaa".into(),
            keys: first.keys.clone(),
        });
        assert_eq!(w.effects(), [sent], "{how}");
    }
}

#[test]
fn an_answer_held_by_a_write_is_dropped_when_the_reload_changes_what_it_saw() {
    let first = invitation("aaa", &["git:host/aaa"]);
    let second = invitation("bbb", &["git:host/bbb"]);
    let mut grown = first.clone();
    grown.keys.push("git:host/more".into());
    let changes = [
        ("withdrawn", vec![second.clone()]),
        ("one key more", vec![grown, second.clone()]),
        ("all withdrawn", Vec::new()),
    ];
    for how in ANSWERS {
        for (what, after) in &changes {
            let mut w = Fake::answering(&[first.clone(), second.clone()]);
            w.answer_invitation(how);
            w.reload_with(after);
            assert_eq!(w.effects(), [], "{how}, {what}");
            assert_eq!(w.queue.waiting(), 0, "{how}, {what}");
            // The popup stays with what there is now, and nothing else took the key.
            let open = matches!(w.f.app.modal(), Modal::Invitations(_));
            assert_eq!(open, !after.is_empty(), "{how}, {what}");
            assert!(open || w.f.app.modal() == &Modal::None, "{how}, {what}");
        }
    }
}

#[test]
fn a_popup_opened_again_behind_an_answer_does_not_answer_the_next_invitation_unseen() {
    let first = invitation("aaa", &["git:host/aaa"]);
    let second = invitation("bbb", &["git:host/bbb"]);
    let mut w = Fake::answering(&[first, second.clone()]);
    w.answer(done());
    w.answer_load();
    w.f.app
        .set_invitations(vec![invitation("aaa", &["git:host/aaa"]), second.clone()]);
    w.f.screen();
    w.press_all(['a', 'I', 'a'].map(KeyCode::Char));
    assert_eq!(w.effects().len(), 1);
    w.reload_with(&[second]);
    assert_eq!(w.effects(), []);
    assert!(matches!(w.f.app.modal(), Modal::Invitations(_)));
}
