use std::sync::mpsc::{Receiver, Sender};
use std::time::{Duration, Instant};

use super::*;
use crate::client::Client;
use crate::client::tests::nudod;
use crate::error::Error;
use crate::tui::app::{LoadState, REORDER_DEBOUNCE};
use crate::tui::job::{self, Job, Load, Loaded};
use crate::tui::keymap::{self, Writes};
use crate::tui::live::{ChangeKind, TaskChange};
use crate::tui::worker::{InputQueue, Request, Response, Worker};
use nudo_core::api::Anchor;
use nudo_core::model::NewTask;
use ratatui::crossterm::event::Event;

fn loaded(app: &App) -> Response {
    Response::Loaded(Box::new(Ok(Loaded::of(
        app.projects.clone(),
        app.tasks.clone(),
    ))))
}

fn sent(requests: &Receiver<Request>) -> Vec<Load> {
    requests
        .try_iter()
        .map(|request| match request {
            Request::Load { load, .. } => load,
            _ => panic!("not a reload"),
        })
        .collect()
}

fn started(worker: &mut Worker, requests: &Receiver<Request>, app: &mut App) -> usize {
    worker.poll(app);
    sent(requests).len()
}

fn answer(worker: &mut Worker, responses: &Sender<Response>, app: &mut App) {
    responses.send(loaded(app)).unwrap();
    assert!(worker.poll(app), "the answer counts as news");
}

fn change() -> TaskChange {
    TaskChange {
        id: Uuid::now_v7(),
        project_id: Uuid::now_v7(),
        kind: ChangeKind::Updated,
    }
}

#[test]
fn reloads_asked_during_a_load_end_up_in_one_more() {
    let mut f = fixture();
    let (mut worker, requests, responses) = Worker::channels();

    worker.reload();
    worker.reload();
    assert_eq!(started(&mut worker, &requests, &mut f.app), 1);
    for _ in 0..3 {
        worker.reload();
        assert_eq!(started(&mut worker, &requests, &mut f.app), 0);
    }
    answer(&mut worker, &responses, &mut f.app);
    assert_eq!(started(&mut worker, &requests, &mut f.app), 1);
    assert!(worker.pending());
    answer(&mut worker, &responses, &mut f.app);
    assert_eq!(started(&mut worker, &requests, &mut f.app), 0);
    assert!(!worker.pending());
}

#[test]
fn a_load_for_another_page_is_dropped_and_asked_for_again() {
    let mut f = fixture();
    let (mut worker, requests, responses) = Worker::channels();
    set_older(&mut f.app, older(250, &[(f.nudo, 240)]));
    f.show_done(CompletedFilter::All);
    let before = f.app.tasks.clone();

    worker.reload();
    worker.poll(&mut f.app);
    assert_eq!(sent(&requests).len(), 1);

    // The end of the list asks for the next page.
    assert_eq!(f.press(KeyCode::End), Some(Command::Reload));
    responses
        .send(Response::Loaded(Box::new(Ok(Loaded::of(
            Vec::new(),
            Vec::new(),
        )))))
        .unwrap();
    worker.poll(&mut f.app);
    assert_eq!(f.app.tasks, before, "the answer was not applied");
    assert_eq!(sent(&requests).len(), 1, "with the page of now");
}

#[test]
fn another_view_does_not_invalidate_a_load_that_is_the_same_for_all_views() {
    let mut f = fixture();
    let (mut worker, requests, responses) = Worker::channels();
    worker.reload();
    worker.poll(&mut f.app);
    assert_eq!(sent(&requests).len(), 1);

    f.press(KeyCode::Char('3'));
    answer(&mut worker, &responses, &mut f.app);
    assert_eq!(sent(&requests).len(), 0);
    assert!(!worker.pending());
}

#[test]
fn changes_announced_during_a_load_wait_for_the_next_one() {
    let mut f = fixture();
    let (mut worker, requests, responses) = Worker::channels();
    let id = f.app.tasks[0].id;
    f.app.queue_change(TaskChange { id, ..change() });
    worker.reload();
    worker.poll(&mut f.app);

    let late = f.app.tasks[1].id;
    f.app.queue_change(TaskChange {
        id: late,
        ..change()
    });
    answer(&mut worker, &responses, &mut f.app);
    assert!(f.app.is_highlighted(id));
    assert!(!f.app.is_highlighted(late));

    worker.reload();
    worker.poll(&mut f.app);
    assert_eq!(sent(&requests).len(), 2);
    answer(&mut worker, &responses, &mut f.app);
    assert!(f.app.is_highlighted(late));
}

#[test]
fn a_failed_load_keeps_the_data_and_the_changes_and_shows_the_error() {
    let mut f = fixture();
    let (mut worker, _requests, responses) = Worker::channels();
    let id = f.app.tasks[0].id;
    f.app.queue_change(TaskChange { id, ..change() });
    let before = f.app.tasks.clone();

    worker.reload();
    worker.poll(&mut f.app);
    responses
        .send(Response::Loaded(Box::new(Err(Error::Invalid("no".into())))))
        .unwrap();
    worker.poll(&mut f.app);

    assert_eq!(f.app.tasks, before);
    assert!(f.app.status.as_ref().is_some_and(|s| s.error));
    assert_eq!(f.app.pending_changes(), 1);
}

#[test]
fn the_version_of_a_connection_that_is_gone_is_ignored() {
    let mut f = fixture();
    let (mut worker, _requests, responses) = Worker::channels();
    f.app.set_live(Live::Offline(Offline::Dropped));
    responses
        .send(Response::Health(Some("1.2.3".into())))
        .unwrap();
    worker.poll(&mut f.app);
    assert_eq!(f.app.server_version, None);
}

#[test]
fn a_page_is_asked_for_once_until_it_arrives() {
    let mut f = fixture();
    set_older(&mut f.app, older(450, &[(f.nudo, 440)]));
    f.app.handle_key(key(KeyCode::Char('c')));
    assert_eq!(f.app.handle_key(key(KeyCode::Down)), Some(Command::Reload));
    assert_eq!(f.app.older_limit, 200);
    assert_eq!(f.app.handle_key(key(KeyCode::Up)), None);
    assert_eq!(f.app.handle_key(key(KeyCode::Down)), None);
    assert_eq!(f.app.older_limit, 200, "the page is on its way");

    // The page arrives, with the count of the server.
    set_older(&mut f.app, older(450, &[(f.nudo, 440)]));
    assert_eq!(f.app.handle_key(key(KeyCode::Down)), Some(Command::Reload));
    assert_eq!(f.app.older_limit, 300);
}

#[test]
fn a_page_that_failed_is_asked_for_on_the_next_move() {
    let mut f = fixture();
    let (mut worker, _requests, responses) = Worker::channels();
    set_older(&mut f.app, older(450, &[(f.nudo, 440)]));
    f.app.handle_key(key(KeyCode::Char('c')));
    assert_eq!(f.app.handle_key(key(KeyCode::Down)), Some(Command::Reload));

    worker.reload();
    worker.poll(&mut f.app);
    responses
        .send(Response::Loaded(Box::new(Err(Error::Invalid("no".into())))))
        .unwrap();
    worker.poll(&mut f.app);
    assert_eq!(f.app.handle_key(key(KeyCode::Down)), Some(Command::Reload));
}

#[test]
fn a_real_worker_loads_and_reads_the_version() {
    let client = nudod();
    let project = client.inbox().unwrap();
    client
        .add_task(&nudo_core::model::NewTask {
            project_id: project.id,
            parent_id: None,
            title: "from the worker".into(),
            notes_md: String::new(),
            due_date: None,
        })
        .unwrap();

    let mut app = App::new(None, day(TODAY), "test".into());
    app.set_live(Live::Connected);
    let mut worker = Worker::spawn(client);
    worker.health();
    worker.reload();
    let deadline = Instant::now() + Duration::from_secs(5);
    while (worker.pending() || app.server_version.is_none()) && Instant::now() < deadline {
        worker.poll(&mut app);
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(app.tasks.iter().any(|t| t.title == "from the worker"));
    assert!(app.server_version.is_some());
}

/// A TUI over a real server and worker, without a terminal. Keys are only let through as
/// the event loop would, and nothing arrives until [`Session::pump`].
struct Session {
    client: Client,
    app: App,
    worker: Worker,
    queue: InputQueue,
}

fn session(titles: &[&str]) -> Session {
    let client = nudod();
    let project = client.inbox().unwrap();
    for title in titles {
        client
            .add_task(&NewTask {
                project_id: project.id,
                parent_id: None,
                title: (*title).into(),
                notes_md: String::new(),
                due_date: Some(day(TODAY)),
            })
            .unwrap();
    }
    let mut app = App::new(Some(project.id), day(TODAY), "test".into());
    crate::tui::load(&client, &mut app).unwrap();
    let worker = Worker::spawn(client.clone());
    Session {
        client,
        app,
        worker,
        queue: InputQueue::default(),
    }
}

impl Session {
    fn press(&mut self, code: KeyCode) {
        let event = Event::Key(key(code));
        self.queue.push(event, &self.worker, &self.app);
        self.drain();
    }

    fn drain(&mut self) {
        self.queue
            .drain(&mut self.worker, &mut self.app, |_, _| panic!("no editor"));
    }

    fn send(&mut self, command: Command) {
        let pending = job::begin(&mut self.app, &command);
        let job = job::prepare(&mut self.app, command, |_, _| Ok(None)).unwrap();
        self.worker.write(job, pending, &mut self.app);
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
            if self.app.quit {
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
fn other_project(s: &Session) -> Uuid {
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
            project_id: project.id,
            parent_id: None,
            title: "t".into(),
            notes_md: String::new(),
            due_date: None,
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

#[test]
fn reordering_twice_moves_two_places() {
    let mut s = session(&["a", "b", "c"]);
    s.press(KeyCode::Char('J'));
    s.press(KeyCode::Char('J'));
    s.pump();
    assert_eq!(titles(&s.app), ["b", "c", "a"]);
}

#[test]
fn the_done_key_twice_comes_back() {
    let mut s = session(&["task"]);
    s.press(KeyCode::Char(' '));
    s.press(KeyCode::Char(' '));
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
    assert_eq!(s.app.undo.len(), 1);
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
    let screen = render(&s.app, 100, 20);
    let first = s.app.selected_task().map(|t| t.id);
    assert_eq!(s.app.selected_task().unwrap().title, "first task");
    s.press(KeyCode::Char('+'));
    s.press(KeyCode::Char('+'));
    let at = spot(&screen, "second task");
    let event = Event::Mouse(mouse(MouseEventKind::Down(MouseButton::Left), at));
    s.queue.push(event, &s.worker, &s.app);
    s.drain();
    assert_eq!(s.queue.waiting(), 2);
    assert_eq!(s.app.selected_task().map(|t| t.id), first);
    s.pump();
    assert_ne!(s.app.selected_task().map(|t| t.id), first);
    // Both presses went to the task selected before the click.
    let postponed: Vec<Uuid> = s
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
    s.queue.push(Event::Key(ctrl_c), &s.worker, &s.app);
    assert_eq!(s.queue.waiting(), 2);
    s.pump();
    assert!(s.app.quit);
}

#[test]
fn a_second_ctrl_c_leaves_without_waiting_for_the_write() {
    let (mut f, mut worker, mut queue, _responses, _requests) = fake_worker();
    let press = |queue: &mut InputQueue, worker: &mut Worker, app: &mut App, event: KeyEvent| {
        queue.push(Event::Key(event), worker, app);
        queue.drain(worker, app, |_, _| panic!("no editor"));
    };
    press(&mut queue, &mut worker, &mut f.app, key(KeyCode::Char(' ')));
    assert!(worker.writing());
    press(&mut queue, &mut worker, &mut f.app, ctrl('c'));
    assert!(!f.app.quit);
    assert_eq!(queue.waiting(), 1);
    assert_eq!(queue.parting_failure(&f.app), None);

    press(&mut queue, &mut worker, &mut f.app, ctrl('c'));
    assert!(f.app.quit);
    assert_eq!(queue.waiting(), 0);
    assert_eq!(
        queue.parting_failure(&f.app),
        Some(fl!("tui-write-unknown"))
    );
}

#[test]
fn q_then_ctrl_c_during_a_write_keeps_waiting() {
    let (mut f, mut worker, mut queue, _responses, _requests) = fake_worker();
    let press = |queue: &mut InputQueue, worker: &mut Worker, app: &mut App, event: KeyEvent| {
        queue.push(Event::Key(event), worker, app);
        queue.drain(worker, app, |_, _| panic!("no editor"));
    };
    press(&mut queue, &mut worker, &mut f.app, key(KeyCode::Char(' ')));
    press(&mut queue, &mut worker, &mut f.app, key(KeyCode::Char('q')));
    press(&mut queue, &mut worker, &mut f.app, ctrl('c'));
    assert!(!f.app.quit);
    assert_eq!(queue.waiting(), 2);
    assert_eq!(queue.parting_failure(&f.app), None);
}

#[test]
fn ctrl_c_twice_without_a_write_leaves_with_nothing_to_say() {
    let (mut f, mut worker, mut queue, _responses, _requests) = fake_worker();
    queue.push(Event::Key(ctrl('c')), &worker, &f.app);
    queue.push(Event::Key(ctrl('c')), &worker, &f.app);
    queue.drain(&mut worker, &mut f.app, |_, _| panic!("no editor"));
    assert!(f.app.quit);
    assert_eq!(queue.parting_failure(&f.app), None);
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
    s.press(KeyCode::Char('x'));
    s.press(KeyCode::Enter);
    assert_eq!(s.app.mode, Mode::Normal, "closed once sent");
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
            let (mut f, mut worker, mut queue, _responses, _requests) = fake_worker();
            push(&mut queue, &mut worker, &mut f.app, key(KeyCode::Char(' ')));
            assert!(worker.writing());
            push(&mut queue, &mut worker, &mut f.app, key(code));
            let waits = binding.writes == Writes::Maybe;
            assert_eq!(queue.waiting(), usize::from(waits), "{code:?}");
        }
    }
}

#[test]
fn adding_waits_for_a_move_that_changes_its_project() {
    let mut s = session(&["task"]);
    let inbox = s.app.inbox().unwrap();
    let other = other_project(&s);
    crate::tui::load(&s.client, &mut s.app).unwrap();
    let id = s.app.selected_task().unwrap().id;
    s.app.open_view(View::All);

    s.send(Command::Move(id, other));
    s.press(KeyCode::Char('a'));
    assert_eq!(s.queue.waiting(), 1, "it reads the project of the task");
    s.pump();
    assert_eq!(s.app.task(id).map(|t| t.project_id), Some(other));
    assert_ne!(other, inbox);
    assert!(matches!(s.app.mode, Mode::Input(_)));
}

#[test]
fn quitting_waits_for_the_write() {
    let mut s = session(&["task"]);
    s.press(KeyCode::Char(' '));
    s.press(KeyCode::Char('q'));
    assert!(!s.app.quit, "the write is on its way");
    s.pump();
    assert!(s.app.quit);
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
    assert!(s.app.quit);
    assert_eq!(s.server_tasks()[0].due_date, Some(day("2026-10-22")));
}

#[test]
fn quitting_after_a_write_does_not_wait_for_its_reload() {
    let (mut worker, _requests, responses) = Worker::channels();
    let mut f = fixture();
    let mut queue = InputQueue::default();
    let id = f.app.tasks[0].id;
    let command = Command::Reorder(id, nudo_core::api::Anchor::After(id));
    let pending = job::begin(&mut f.app, &command);
    let prepared = job::prepare(&mut f.app, command, |_, _| Ok(None)).unwrap();
    worker.write(prepared, pending, &mut f.app);
    responses
        .send(Response::Done(Box::new(job::tests_outcome())))
        .unwrap();
    worker.poll(&mut f.app);
    assert!(worker.busy() && !worker.writing());

    queue.push(Event::Key(key(KeyCode::Char('q'))), &worker, &f.app);
    queue.drain(&mut worker, &mut f.app, |_, _| panic!("no editor"));
    assert!(f.app.quit);
}

/// A task, a fake worker with nothing in flight, and the channel ends the test drives it through.
fn fake_worker() -> (
    Fixture,
    Worker,
    InputQueue,
    Sender<Response>,
    Receiver<Request>,
) {
    let f = fixture();
    let (worker, requests, responses) = Worker::channels();
    (f, worker, InputQueue::default(), responses, requests)
}

fn failed() -> Response {
    Response::Done(Box::new(Err(Error::Invalid("no".into()))))
}

#[test]
fn a_write_without_an_answer_says_it_may_have_gone_through_and_reloads() {
    let (mut f, mut worker, mut queue, responses, requests) = fake_worker();
    queue.push(Event::Key(key(KeyCode::Char(' '))), &worker, &f.app);
    queue.drain(&mut worker, &mut f.app, |_, _| panic!("no editor"));
    requests.try_iter().for_each(drop);

    let late = Error::Transport("timeout".into());
    responses.send(Response::Done(Box::new(Err(late)))).unwrap();
    worker.poll(&mut f.app);

    let status = f.app.status.as_ref().expect("a message");
    assert!(status.error);
    assert_eq!(status.text, fl!("tui-write-no-answer"));
    assert!(matches!(requests.try_recv(), Ok(Request::Load { .. })));
}

#[test]
fn a_refused_write_does_not_reload() {
    let (mut f, mut worker, mut queue, responses, requests) = fake_worker();
    queue.push(Event::Key(key(KeyCode::Char(' '))), &worker, &f.app);
    queue.drain(&mut worker, &mut f.app, |_, _| panic!("no editor"));
    requests.try_iter().for_each(drop);

    responses.send(failed()).unwrap();
    worker.poll(&mut f.app);

    assert_eq!(f.app.status.as_ref().unwrap().text, "no");
    assert!(requests.try_recv().is_err());
}

#[test]
fn a_write_that_fails_with_nobody_looking_is_told_on_the_way_out() {
    let (mut f, mut worker, mut queue, responses, _requests) = fake_worker();
    let press = |queue: &mut InputQueue, worker: &mut Worker, app: &mut App, code| {
        queue.push(Event::Key(key(code)), worker, app);
        queue.drain(worker, app, |_, _| panic!("no editor"));
    };
    press(&mut queue, &mut worker, &mut f.app, KeyCode::Char(' '));
    assert!(worker.writing());
    press(&mut queue, &mut worker, &mut f.app, KeyCode::Char('q'));
    assert!(!f.app.quit);

    responses.send(failed()).unwrap();
    worker.poll(&mut f.app);
    assert!(worker.take_failed());
    queue.write_failed(&mut f.app);
    queue.drain(&mut worker, &mut f.app, |_, _| panic!("no editor"));
    assert!(f.app.quit);
    assert_eq!(queue.parting_failure(&f.app).as_deref(), Some("no"));
}

#[test]
fn a_failed_write_drops_the_keys_behind_it_and_a_quit_that_may_be_text() {
    let (mut f, mut worker, mut queue, responses, requests) = fake_worker();
    for code in [
        KeyCode::Char(' '),
        KeyCode::Char('+'),
        KeyCode::Char('a'),
        KeyCode::Char('q'),
    ] {
        queue.push(Event::Key(key(code)), &worker, &f.app);
        queue.drain(&mut worker, &mut f.app, |_, _| panic!("no editor"));
    }
    assert_eq!(queue.waiting(), 3);
    responses.send(failed()).unwrap();
    worker.poll(&mut f.app);
    assert!(worker.take_failed());
    queue.write_failed(&mut f.app);
    queue.drain(&mut worker, &mut f.app, |_, _| panic!("no editor"));
    assert_eq!(queue.waiting(), 0);
    assert!(!f.app.quit, "behind `a` it was going to be text");
    let writes = requests
        .try_iter()
        .filter(|r| matches!(r, Request::Job(_)))
        .count();
    assert_eq!(writes, 1, "the postponing never went");
}

#[test]
fn ctrl_c_survives_a_failed_write_wherever_it_is() {
    let (mut f, mut worker, mut queue, responses, _requests) = fake_worker();
    for event in [key(KeyCode::Char(' ')), key(KeyCode::Char('+')), ctrl('c')] {
        queue.push(Event::Key(event), &worker, &f.app);
        queue.drain(&mut worker, &mut f.app, |_, _| panic!("no editor"));
    }
    responses.send(failed()).unwrap();
    worker.poll(&mut f.app);
    worker.take_failed();
    queue.write_failed(&mut f.app);
    queue.drain(&mut worker, &mut f.app, |_, _| panic!("no editor"));
    assert!(f.app.quit);
    let why = queue.parting_failure(&f.app).unwrap();
    assert!(why.starts_with("no\n"), "{why}");
}

/// A write that has worked and whose reload is on its way, with `+` waiting behind it.
fn reload_on_its_way() -> (
    Fixture,
    Worker,
    InputQueue,
    Sender<Response>,
    Receiver<Request>,
) {
    let (mut f, mut worker, mut queue, responses, requests) = fake_worker();
    for code in [KeyCode::Char(' '), KeyCode::Char('+')] {
        queue.push(Event::Key(key(code)), &worker, &f.app);
        queue.drain(&mut worker, &mut f.app, |_, _| panic!("no editor"));
    }
    responses
        .send(Response::Done(Box::new(job::tests_outcome())))
        .unwrap();
    worker.poll(&mut f.app);
    assert!(!worker.writing() && worker.busy());
    assert_eq!(queue.waiting(), 1);
    (f, worker, queue, responses, requests)
}

#[test]
fn a_failed_reload_after_a_write_drops_the_keys_behind_it() {
    let (mut f, mut worker, mut queue, responses, requests) = reload_on_its_way();
    responses
        .send(Response::Loaded(Box::new(Err(Error::Invalid("no".into())))))
        .unwrap();
    worker.poll(&mut f.app);
    assert!(worker.take_failed());
    queue.write_failed(&mut f.app);
    queue.drain(&mut worker, &mut f.app, |_, _| panic!("no editor"));
    assert_eq!(queue.waiting(), 0);
    let writes = requests
        .try_iter()
        .filter(|r| matches!(r, Request::Job(_)))
        .count();
    assert_eq!(writes, 1, "the postponing would count from the old date");
}

#[test]
fn a_failed_plain_reload_holds_nothing_back() {
    let (mut f, mut worker, _turns, responses, _requests) = fake_worker();
    worker.reload();
    worker.poll(&mut f.app);
    responses
        .send(Response::Loaded(Box::new(Err(Error::Invalid("no".into())))))
        .unwrap();
    worker.poll(&mut f.app);
    assert!(!worker.take_failed());
}

#[test]
fn the_worker_thread_dying_during_a_reload_after_a_write_drops_the_keys_behind_it() {
    let (mut f, mut worker, mut queue, responses, requests) = reload_on_its_way();
    drop((requests, responses));
    worker.poll(&mut f.app);
    assert!(worker.take_failed());
    queue.write_failed(&mut f.app);
    assert_eq!(queue.waiting(), 0);
}

#[test]
fn the_worker_thread_dying_during_a_reload_says_so() {
    let (mut f, mut worker, _turns, responses, requests) = fake_worker();
    worker.reload();
    worker.poll(&mut f.app);
    drop((requests, responses));
    worker.poll(&mut f.app);
    assert!(f.app.status.as_ref().is_some_and(|s| s.error));
}

#[test]
fn the_worker_thread_dying_before_the_first_load_stops_the_start() {
    let (mut f, mut worker, requests, responses) = starting();
    let mut queue = InputQueue::default();
    drop((requests, responses));
    worker.poll(&mut f.app);
    assert!(matches!(f.app.load_state, LoadState::Stopped(_)));
    // `r` has nothing to ask: only the way out is taken.
    queue.push(Event::Key(key(KeyCode::Char('r'))), &worker, &f.app);
    assert_eq!(queue.waiting(), 0);
    worker.reload();
    worker.poll(&mut f.app);
    assert!(matches!(f.app.load_state, LoadState::Stopped(_)));
    assert!(!worker.pending());
    queue.push(Event::Key(key(KeyCode::Char('q'))), &worker, &f.app);
    queue.drain(&mut worker, &mut f.app, |_, _| panic!("no editor"));
    assert!(f.app.quit);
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
    let (mut f, mut worker, mut queue, _responses, requests) = fake_worker();
    drop(requests);
    for code in [KeyCode::Char(' '), KeyCode::Char('+'), KeyCode::Char('a')] {
        queue.push(Event::Key(key(code)), &worker, &f.app);
    }
    queue.drain(&mut worker, &mut f.app, |_, _| panic!("no editor"));
    assert_eq!(queue.waiting(), 0);
    assert_eq!(f.app.mode, Mode::Normal, "`a` never went through");
}

#[test]
fn a_failure_already_on_screen_is_not_told_again_on_the_way_out() {
    let (mut f, mut worker, mut queue, responses, _requests) = fake_worker();
    queue.push(Event::Key(key(KeyCode::Char(' '))), &worker, &f.app);
    queue.drain(&mut worker, &mut f.app, |_, _| panic!("no editor"));
    responses.send(failed()).unwrap();
    worker.poll(&mut f.app);
    assert!(worker.take_failed());

    queue.push(Event::Key(key(KeyCode::Char('q'))), &worker, &f.app);
    queue.drain(&mut worker, &mut f.app, |_, _| panic!("no editor"));
    assert!(f.app.quit);
    assert_eq!(queue.parting_failure(&f.app), None);
}

fn add_input(f: &mut Fixture, queue: &mut InputQueue, worker: &mut Worker, text: &str) {
    for code in std::iter::once(KeyCode::Char('a'))
        .chain(text.chars().map(KeyCode::Char))
        .chain([KeyCode::Enter])
    {
        queue.push(Event::Key(key(code)), worker, &f.app);
        queue.drain(worker, &mut f.app, |_, _| panic!("no editor"));
    }
}

fn input_text(app: &App) -> &str {
    match &app.mode {
        Mode::Input(input) => input.field.text(),
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn a_failed_add_brings_the_text_back_and_sends_it_once() {
    let (mut f, mut worker, mut queue, responses, requests) = fake_worker();
    add_input(&mut f, &mut queue, &mut worker, "lost?");
    assert_eq!(f.app.mode, Mode::Normal, "closed once sent");
    responses.send(failed()).unwrap();
    worker.poll(&mut f.app);
    assert_eq!(input_text(&f.app), "lost?");
    assert_eq!(requests.try_iter().count(), 1);
    assert!(f.app.status.as_ref().is_some_and(|s| s.error));
}

#[test]
fn a_failed_add_respects_what_was_typed_since() {
    let (mut f, mut worker, mut queue, responses, _requests) = fake_worker();
    add_input(&mut f, &mut queue, &mut worker, "lost?");
    // A search does not wait for the add, so its text is typed while the add is out.
    for code in [KeyCode::Char('/'), KeyCode::Char('n')] {
        queue.push(Event::Key(key(code)), &worker, &f.app);
        queue.drain(&mut worker, &mut f.app, |_, _| panic!("no editor"));
    }
    assert_eq!(queue.waiting(), 0);
    responses.send(failed()).unwrap();
    worker.poll(&mut f.app);
    assert!(matches!(&f.app.mode, Mode::Input(i) if i.kind == InputKind::Search));
    assert_eq!(input_text(&f.app), "n");
    let status = f.app.status.as_ref().unwrap();
    assert!(
        status.error && status.text.contains("lost?"),
        "{}",
        status.text
    );
}

#[test]
fn a_failed_add_names_the_task_if_the_text_cannot_come_back() {
    let (mut f, mut worker, mut queue, responses, _requests) = fake_worker();
    add_input(&mut f, &mut queue, &mut worker, "lost?");
    let viewpoint = f.app.viewpoint();
    queue.push(Event::Key(key(KeyCode::Down)), &worker, &f.app);
    queue.drain(&mut worker, &mut f.app, |_, _| panic!("no editor"));
    assert!(!f.app.still_at(&viewpoint), "moved on");
    responses.send(failed()).unwrap();
    worker.poll(&mut f.app);
    let status = f.app.status.as_ref().unwrap();
    assert!(
        status.error && status.text.contains("lost?"),
        "{}",
        status.text
    );
}

#[test]
fn the_worker_thread_dying_during_an_add_keeps_the_task_name() {
    let (mut f, mut worker, mut queue, responses, requests) = fake_worker();
    add_input(&mut f, &mut queue, &mut worker, "lost?");
    queue.push(Event::Key(key(KeyCode::Down)), &worker, &f.app);
    queue.drain(&mut worker, &mut f.app, |_, _| panic!("no editor"));
    drop((requests, responses));
    worker.poll(&mut f.app);
    let status = f.app.status.as_ref().unwrap();
    assert!(
        status.error && status.text.contains("lost?"),
        "{}",
        status.text
    );
}

#[test]
fn a_failed_add_names_the_task_on_the_way_out() {
    let (mut f, mut worker, mut queue, responses, _requests) = fake_worker();
    add_input(&mut f, &mut queue, &mut worker, "lost?");
    for code in [KeyCode::Down, KeyCode::Char('q')] {
        queue.push(Event::Key(key(code)), &worker, &f.app);
        queue.drain(&mut worker, &mut f.app, |_, _| panic!("no editor"));
    }
    assert!(!f.app.quit);
    responses.send(failed()).unwrap();
    worker.poll(&mut f.app);
    assert!(worker.take_failed());
    queue.write_failed(&mut f.app);
    queue.drain(&mut worker, &mut f.app, |_, _| panic!("no editor"));
    assert!(f.app.quit);
    assert!(
        queue
            .parting_failure(&f.app)
            .is_some_and(|why| why.contains("lost?"))
    );
}

#[test]
fn a_failed_add_names_the_task_on_the_way_out_of_the_input() {
    let (mut f, mut worker, mut queue, responses, _requests) = fake_worker();
    add_input(&mut f, &mut queue, &mut worker, "lost?");
    queue.push(Event::Key(ctrl('c')), &worker, &f.app);
    queue.drain(&mut worker, &mut f.app, |_, _| panic!("no editor"));
    responses.send(failed()).unwrap();
    worker.poll(&mut f.app);
    assert!(worker.take_failed());
    queue.write_failed(&mut f.app);
    queue.drain(&mut worker, &mut f.app, |_, _| panic!("no editor"));
    assert!(f.app.quit);
    assert!(
        queue
            .parting_failure(&f.app)
            .is_some_and(|why| why.contains("lost?"))
    );
}

#[test]
fn a_task_just_added_is_selected_unless_the_user_moved_on() {
    let mut s = session(&["a", "b"]);
    for code in [KeyCode::Char('a'), KeyCode::Char('n'), KeyCode::Enter] {
        s.press(code);
    }
    s.pump();
    assert_eq!(s.app.selected_task().map(|t| t.title.as_str()), Some("n"));

    for code in [
        KeyCode::Char('a'),
        KeyCode::Char('m'),
        KeyCode::Enter,
        KeyCode::Up,
    ] {
        s.press(code);
    }
    assert!(s.worker.writing(), "the task is on its way");
    let selected = s.app.selected_task().map(|t| t.id);
    s.pump();
    assert!(s.app.tasks.iter().any(|t| t.title == "m"));
    assert_eq!(s.app.selected_task().map(|t| t.id), selected);
}

/// A session whose selection is on the section header over the tasks.
fn on_a_header() -> Session {
    let mut s = session(&["a", "b"]);
    s.press(KeyCode::Up);
    assert!(s.app.selected_task().is_none(), "on a header");
    s
}

#[test]
fn a_task_just_added_is_selected_unless_the_user_moved_on_from_a_header() {
    let mut s = on_a_header();
    for code in [
        KeyCode::Char('a'),
        KeyCode::Char('n'),
        KeyCode::Enter,
        KeyCode::Down,
        KeyCode::Down,
    ] {
        s.press(code);
    }
    assert_eq!(s.app.selected_task().map(|t| t.title.as_str()), Some("b"));
    s.pump();
    assert!(s.app.tasks.iter().any(|t| t.title == "n"));
    assert_eq!(s.app.selected_task().map(|t| t.title.as_str()), Some("b"));
}

#[test]
fn a_task_just_added_is_selected_if_the_user_stayed_on_a_header() {
    let mut s = on_a_header();
    for code in [KeyCode::Char('a'), KeyCode::Char('n'), KeyCode::Enter] {
        s.press(code);
    }
    s.pump();
    assert_eq!(s.app.selected_task().map(|t| t.title.as_str()), Some("n"));
}

#[test]
fn a_task_just_moved_is_selected_unless_the_user_moved_on() {
    let mut s = session(&["a", "b", "c"]);
    s.press(KeyCode::Char('J'));
    s.pump();
    assert_eq!(s.app.selected_task().map(|t| t.title.as_str()), Some("a"));

    s.press(KeyCode::Char('J'));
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

    s.send(Command::AskDeleteProject(project));
    s.pump();
    assert!(matches!(s.app.mode, Mode::ConfirmDeleteProject { .. }));

    s.press(KeyCode::Esc);
    s.send(Command::AskDeleteProject(project));
    s.press(KeyCode::Char('3'));
    s.pump();
    assert_eq!(s.app.mode, Mode::Normal);
}

#[test]
fn a_dropped_delete_dialog_says_so_in_the_footer() {
    let mut s = session(&[]);
    let project = other_project(&s);
    crate::tui::load(&s.client, &mut s.app).unwrap();
    s.app.open_view(View::Project(project));

    s.send(Command::AskDeleteProject(project));
    s.press(KeyCode::Char('?'));
    s.pump();
    assert_eq!(s.app.mode, Mode::Help);
    let status = s.app.status.as_ref().expect("a notice");
    assert!(!status.error);
    assert!(status.text.contains("not started"), "{}", status.text);

    s.press(KeyCode::Esc);
    dismiss_status(&mut s.app);
    s.send(Command::AskDeleteProject(project));
    s.pump();
    assert!(matches!(s.app.mode, Mode::ConfirmDeleteProject { .. }));
    assert!(s.app.status.is_none());
}

#[test]
fn an_event_ahead_of_the_response_is_not_taken_for_a_change_elsewhere() {
    let mut s = session(&["a"]);
    for code in [KeyCode::Char('a'), KeyCode::Char('n'), KeyCode::Enter] {
        s.press(code);
    }
    let deadline = Instant::now() + Duration::from_secs(5);
    let added = loop {
        if let Some(task) = s.server_tasks().into_iter().find(|t| t.title == "n") {
            break task;
        }
        assert!(Instant::now() < deadline, "stuck");
    };
    s.app.queue_change(TaskChange {
        id: added.id,
        project_id: added.project_id,
        kind: ChangeKind::Created,
    });
    s.pump();
    assert!(s.app.tasks.iter().any(|t| t.id == added.id));
    assert!(!s.app.is_highlighted(added.id));
}

#[test]
fn the_worker_thread_dying_leaves_nothing_pending() {
    let mut f = fixture();
    let (mut worker, requests, responses) = Worker::channels();
    let mut queue = InputQueue::default();
    queue.push(Event::Key(key(KeyCode::Char(' '))), &worker, &f.app);
    queue.drain(&mut worker, &mut f.app, |_, _| panic!("no editor"));
    assert!(worker.pending());
    drop((requests, responses));
    worker.poll(&mut f.app);
    assert!(!worker.pending());
    assert!(f.app.status.as_ref().is_some_and(|s| s.error));
}

fn starting() -> (Fixture, Worker, Receiver<Request>, Sender<Response>) {
    let mut f = fixture();
    f.app.set_load_state(LoadState::Loading);
    let (mut worker, requests, responses) = Worker::channels();
    worker.start(std::sync::Arc::new(|_| Ok(None)));
    worker.poll(&mut f.app);
    (f, worker, requests, responses)
}

#[test]
fn the_first_load_comes_after_the_home_is_found() {
    let (mut f, mut worker, requests, responses) = starting();
    assert!(matches!(requests.try_recv(), Ok(Request::FindHome(_))));
    let other = f.other;
    responses.send(Response::Home(Ok(Some(other)))).unwrap();
    assert!(!worker.server_had_its_chance());
    worker.poll(&mut f.app);
    assert!(worker.server_had_its_chance());
    assert_ne!(f.app.view, View::Project(other), "no data to name it yet");
    assert_eq!(sent(&requests).len(), 1);
    assert_eq!(f.app.load_state, LoadState::Loading);
    answer(&mut worker, &responses, &mut f.app);
    assert_eq!(f.app.load_state, LoadState::Ready);
    assert_eq!(f.app.view, View::Project(other));
}

#[test]
fn the_all_view_is_kept_when_the_home_is_found() {
    let (mut f, mut worker, _requests, responses) = starting();
    // As `--all` asks.
    f.app.open_view(View::All);
    let other = f.other;
    responses.send(Response::Home(Ok(Some(other)))).unwrap();
    worker.poll(&mut f.app);
    answer(&mut worker, &responses, &mut f.app);
    assert_eq!(f.app.view, View::All);
    assert_eq!(f.app.home_project, Some(other));
}

#[test]
fn a_failed_start_says_why_and_a_retry_starts_over() {
    let (mut f, mut worker, requests, responses) = starting();
    responses
        .send(Response::Home(Err("no server".into())))
        .unwrap();
    worker.poll(&mut f.app);
    assert_eq!(f.app.load_state, LoadState::Failed("no server".into()));
    assert!(!worker.pending());
    assert_eq!(requests.try_iter().count(), 1);

    let mut queue = InputQueue::default();
    queue.push(Event::Key(key(KeyCode::Char('r'))), &worker, &f.app);
    queue.drain(&mut worker, &mut f.app, |_, _| panic!("no editor"));
    worker.poll(&mut f.app);
    assert_eq!(f.app.load_state, LoadState::Loading);
    assert!(matches!(requests.try_recv(), Ok(Request::FindHome(_))));
}

#[test]
fn an_automatic_reload_keeps_the_reason_on_a_failed_start() {
    let (mut f, mut worker, requests, responses) = starting();
    responses
        .send(Response::Home(Err("no server".into())))
        .unwrap();
    worker.poll(&mut f.app);
    assert_eq!(requests.try_iter().count(), 1);

    worker.reload();
    worker.poll(&mut f.app);
    assert_eq!(f.app.load_state, LoadState::Failed("no server".into()));
    assert!(matches!(requests.try_recv(), Ok(Request::FindHome(_))));

    responses
        .send(Response::Home(Err("still no server".into())))
        .unwrap();
    worker.poll(&mut f.app);
    assert_eq!(
        f.app.load_state,
        LoadState::Failed("still no server".into())
    );
}

#[test]
fn an_automatic_reload_keeps_the_reason_on_a_failed_first_load() {
    let (mut f, mut worker, requests, responses) = starting();
    responses.send(Response::Home(Ok(None))).unwrap();
    worker.poll(&mut f.app);
    responses
        .send(Response::Loaded(Box::new(Err(Error::Invalid("no".into())))))
        .unwrap();
    worker.poll(&mut f.app);
    let LoadState::Failed(why) = f.app.load_state.clone() else {
        panic!("not failed");
    };
    requests.try_iter().count();

    worker.reload();
    worker.poll(&mut f.app);
    assert_eq!(f.app.load_state, LoadState::Failed(why));
    assert!(matches!(requests.try_recv(), Ok(Request::Load { .. })));
}

#[test]
fn a_retry_after_an_automatic_reload_shows_loading_and_does_not_leak() {
    let (mut f, mut worker, requests, responses) = starting();
    responses
        .send(Response::Home(Err("no server".into())))
        .unwrap();
    worker.poll(&mut f.app);
    worker.reload();
    let mut queue = InputQueue::default();
    queue.push(Event::Key(key(KeyCode::Char('r'))), &worker, &f.app);
    queue.drain(&mut worker, &mut f.app, |_, _| panic!("no editor"));
    worker.poll(&mut f.app);
    assert_eq!(f.app.load_state, LoadState::Loading);

    responses.send(Response::Home(Err("again".into()))).unwrap();
    worker.poll(&mut f.app);
    worker.reload();
    worker.poll(&mut f.app);
    assert_eq!(f.app.load_state, LoadState::Failed("again".into()));
    assert!(requests.try_iter().count() >= 2);
}

#[test]
fn a_reload_asked_during_a_failed_start_does_not_try_again() {
    let (mut f, mut worker, requests, responses) = starting();
    worker.reload();
    responses
        .send(Response::Home(Err("no server".into())))
        .unwrap();
    worker.poll(&mut f.app);
    assert_eq!(f.app.load_state, LoadState::Failed("no server".into()));
    assert!(!worker.pending());
    assert_eq!(requests.try_iter().count(), 1, "only the first search");
}

#[test]
fn a_reload_asked_during_a_failed_first_load_does_not_try_again() {
    let (mut f, mut worker, _requests, responses) = starting();
    responses.send(Response::Home(Ok(None))).unwrap();
    worker.poll(&mut f.app);
    worker.reload();
    responses
        .send(Response::Loaded(Box::new(Err(Error::Invalid("no".into())))))
        .unwrap();
    worker.poll(&mut f.app);
    assert_eq!(f.app.load_state, LoadState::Failed("no".into()));
    assert!(!worker.pending());
}

#[test]
fn a_failed_first_load_says_why_inside_the_tui() {
    let (mut f, mut worker, _requests, responses) = starting();
    responses.send(Response::Home(Ok(None))).unwrap();
    worker.poll(&mut f.app);
    responses
        .send(Response::Loaded(Box::new(Err(Error::Invalid("no".into())))))
        .unwrap();
    worker.poll(&mut f.app);
    assert_eq!(f.app.load_state, LoadState::Failed("no".into()));
    assert!(f.app.status.is_none());
}

#[test]
fn keys_typed_before_the_first_data_wait_for_it() {
    let (mut f, mut worker, requests, responses) = starting();
    assert_eq!(requests.try_iter().count(), 1);
    let mut queue = InputQueue::default();
    for code in [KeyCode::Char('a'), KeyCode::Char('x'), KeyCode::Char('q')] {
        queue.push(Event::Key(key(code)), &worker, &f.app);
    }
    queue.push(Event::Paste("text".into()), &worker, &f.app);
    assert_eq!(queue.waiting(), 4);
    let drained = queue.drain(&mut worker, &mut f.app, |_, _| panic!("no editor"));
    assert!(!drained.events);
    assert_eq!(queue.waiting(), 4);
    assert_eq!(f.app.mode, Mode::Normal);

    responses.send(Response::Home(Ok(None))).unwrap();
    worker.poll(&mut f.app);
    answer(&mut worker, &responses, &mut f.app);
    queue.drain(&mut worker, &mut f.app, |_, _| panic!("no editor"));
    assert_eq!(queue.waiting(), 0);
    assert!(!f.app.quit, "the q was text for the input");
    assert!(matches!(f.app.mode, Mode::Input(_)));
}

#[test]
fn quitting_acts_at_once_when_it_is_next_before_the_first_data() {
    let (mut f, mut worker, _requests, _responses) = starting();
    let mut queue = InputQueue::default();
    queue.push(Event::Key(key(KeyCode::Char('q'))), &worker, &f.app);
    queue.drain(&mut worker, &mut f.app, |_, _| panic!("no editor"));
    assert!(f.app.quit);
}

#[test]
fn ctrl_c_quits_at_once_behind_held_keys() {
    let (mut f, mut worker, _requests, _responses) = starting();
    let mut queue = InputQueue::default();
    for code in [KeyCode::Char('a'), KeyCode::Char('x')] {
        queue.push(Event::Key(key(code)), &worker, &f.app);
    }
    let ctrl_c = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
    queue.push(Event::Key(ctrl_c), &worker, &f.app);
    assert_eq!(queue.waiting(), 1);
    queue.drain(&mut worker, &mut f.app, |_, _| panic!("no editor"));
    assert!(f.app.quit);
}

#[test]
fn held_keys_are_dropped_when_the_first_load_fails() {
    let (mut f, mut worker, requests, responses) = starting();
    assert_eq!(requests.try_iter().count(), 1);
    let mut queue = InputQueue::default();
    for code in [KeyCode::Char('a'), KeyCode::Char('x')] {
        queue.push(Event::Key(key(code)), &worker, &f.app);
    }
    assert_eq!(queue.waiting(), 2);
    responses
        .send(Response::Home(Err("no server".into())))
        .unwrap();
    worker.poll(&mut f.app);
    assert!(matches!(f.app.load_state, LoadState::Failed(_)));
    queue.drain(&mut worker, &mut f.app, |_, _| panic!("no editor"));
    assert_eq!(queue.waiting(), 0);
    // Keys typed on the failure screen are ignored too.
    queue.push(Event::Key(key(KeyCode::Char('a'))), &worker, &f.app);
    assert_eq!(queue.waiting(), 0);
}

/// The `first` flag of the next request, which must be a load.
fn first_of(requests: &Receiver<Request>) -> bool {
    match requests.try_recv() {
        Ok(Request::Load { first, .. }) => first,
        _ => panic!("not a load"),
    }
}

#[test]
fn only_a_load_before_the_first_data_may_start_the_server() {
    let (mut f, mut worker, requests, responses) = starting();
    assert!(matches!(requests.try_recv(), Ok(Request::FindHome(_))));
    responses.send(Response::Home(Ok(None))).unwrap();
    worker.poll(&mut f.app);
    assert!(first_of(&requests));
    responses
        .send(Response::Loaded(Box::new(Err(Error::Invalid("no".into())))))
        .unwrap();
    worker.poll(&mut f.app);

    // The user's retry after the home was found.
    worker.retry();
    worker.poll(&mut f.app);
    assert!(first_of(&requests));
    answer(&mut worker, &responses, &mut f.app);
    assert_eq!(f.app.load_state, LoadState::Ready);

    worker.reload();
    worker.poll(&mut f.app);
    assert!(!first_of(&requests));
}

#[test]
fn a_first_load_lets_the_client_start_the_server_again() {
    let client = nudod();
    let load = Load::of(&fixture().app);
    for first in [false, true] {
        // The state after the home was found.
        client.start_tried.set(true);
        let (requests, jobs) = std::sync::mpsc::channel();
        let (done, responses) = std::sync::mpsc::channel();
        requests
            .send(Request::Load {
                load: load.clone(),
                first,
            })
            .unwrap();
        // The thread ends when the sender is gone.
        drop(requests);
        crate::tui::worker::serve(&client, &jobs, &done);
        responses.recv().unwrap();
        assert_eq!(client.start_tried.get(), !first);
    }
}

#[test]
fn a_second_add_dropped_by_a_failed_one_is_told_on_the_way_out() {
    let (mut f, mut worker, mut queue, responses, requests) = fake_worker();
    add_input(&mut f, &mut queue, &mut worker, "first");
    // The New task prompt closed with the first add, and opening it again waits for it.
    for event in [
        key(KeyCode::Char('a')),
        key(KeyCode::Char('B')),
        key(KeyCode::Enter),
        ctrl('c'),
    ] {
        queue.push(Event::Key(event), &worker, &f.app);
        queue.drain(&mut worker, &mut f.app, |_, _| panic!("no editor"));
    }
    assert_eq!(queue.waiting(), 4);
    responses.send(failed()).unwrap();
    worker.poll(&mut f.app);
    assert!(worker.take_failed());
    queue.write_failed(&mut f.app);
    queue.drain(&mut worker, &mut f.app, |_, _| panic!("no editor"));
    assert!(f.app.quit);
    let why = queue.parting_failure(&f.app).unwrap();
    assert!(why.contains("first") && why.contains("no"), "{why}");
    assert_eq!(why.lines().count(), 2, "{why}");
    // Only the first add was ever sent.
    assert_eq!(requests.try_iter().count(), 1);
}

#[test]
fn a_dropped_toggle_gives_the_generic_line() {
    let (mut f, mut worker, mut queue, responses, _requests) = fake_worker();
    for event in [key(KeyCode::Char(' ')), key(KeyCode::Char(' ')), ctrl('c')] {
        queue.push(Event::Key(event), &worker, &f.app);
        queue.drain(&mut worker, &mut f.app, |_, _| panic!("no editor"));
    }
    responses.send(failed()).unwrap();
    worker.poll(&mut f.app);
    assert!(worker.take_failed());
    queue.write_failed(&mut f.app);
    queue.drain(&mut worker, &mut f.app, |_, _| panic!("no editor"));
    assert!(f.app.quit);
    let why = queue.parting_failure(&f.app).unwrap();
    assert_eq!(why.lines().next(), Some("no"));
    assert_eq!(why.lines().count(), 2, "{why}");
}

#[test]
fn leaving_at_once_names_the_add_it_did_not_send() {
    let (mut f, mut worker, mut queue, _responses, _requests) = fake_worker();
    add_input(&mut f, &mut queue, &mut worker, "first");
    for event in [
        key(KeyCode::Char('a')),
        key(KeyCode::Char('B')),
        key(KeyCode::Enter),
        ctrl('c'),
        ctrl('c'),
    ] {
        queue.push(Event::Key(event), &worker, &f.app);
        queue.drain(&mut worker, &mut f.app, |_, _| panic!("no editor"));
    }
    assert!(f.app.quit);
    let why = queue.parting_failure(&f.app).unwrap();
    assert!(why.contains("may or may not"), "{why}");
    assert!(why.contains("was not saved"), "{why}");
}

/// Sends `job` as the write on its way, and takes it off the requests.
fn send_job(f: &mut Fixture, worker: &mut Worker, requests: &Receiver<Request>, job: Job) {
    let pending = job::begin(&mut f.app, &Command::Reload);
    worker.write(job, pending, &mut f.app);
    assert!(matches!(requests.try_recv(), Ok(Request::Job(_))));
}

#[test]
fn only_jobs_that_change_something_write() {
    let id = Uuid::now_v7();
    assert!(!Job::Nothing(None).writes());
    assert!(
        !Job::AskDeleteProject {
            id,
            name: String::new()
        }
        .writes()
    );
    assert!(
        !Job::AskDeleteTask {
            id,
            title: String::new()
        }
        .writes()
    );
    assert!(Job::SetTitle(id, String::new()).writes());
    assert!(
        Job::DeleteProject {
            id,
            name: String::new()
        }
        .writes()
    );
}

#[test]
fn a_job_that_writes_nothing_holds_the_keys_but_is_not_saving_and_does_not_reload() {
    let (mut f, mut worker, _turns, responses, requests) = fake_worker();
    send_job(&mut f, &mut worker, &requests, Job::Nothing(None));
    assert!(worker.busy() && !worker.saving());

    responses
        .send(Response::Done(Box::new(job::tests_outcome())))
        .unwrap();
    worker.poll(&mut f.app);
    assert!(!worker.busy() && !worker.pending());
    assert_eq!(
        sent(&requests).len(),
        0,
        "nothing changed, nothing to reload"
    );
}

#[test]
fn nothing_to_undo_says_so_without_reloading() {
    let (mut f, mut worker, _turns, responses, requests) = fake_worker();
    send_job(
        &mut f,
        &mut worker,
        &requests,
        Job::Nothing(Some("none".into())),
    );
    let outcome = Job::Nothing(Some("none".into())).run(&nudod());
    responses.send(Response::Done(Box::new(outcome))).unwrap();
    worker.poll(&mut f.app);
    assert_eq!(f.app.status.as_ref().map(|s| s.text.as_str()), Some("none"));
    assert!(!worker.pending());
    assert_eq!(sent(&requests).len(), 0);
}

#[test]
fn a_job_that_writes_is_saving_and_reloads() {
    let (mut f, mut worker, _turns, responses, requests) = fake_worker();
    let id = f.app.tasks[0].id;
    send_job(
        &mut f,
        &mut worker,
        &requests,
        Job::SetTitle(id, "x".into()),
    );
    assert!(worker.busy() && worker.saving());

    responses
        .send(Response::Done(Box::new(job::tests_outcome())))
        .unwrap();
    worker.poll(&mut f.app);
    assert!(worker.saving(), "its reload is part of it");
    assert_eq!(sent(&requests).len(), 1);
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

    s.send(Command::AskDeleteProject(project));
    assert!(s.worker.busy() && !s.worker.saving());
    assert!(!reload_after_write(&mut s));
    assert!(matches!(s.app.mode, Mode::ConfirmDeleteProject { .. }));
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

    s.send(Command::AskDeleteProject(project));
    assert!(reload_after_write(&mut s));
    s.pump();
    assert!(!s.app.projects.iter().any(|p| p.project.id == project));
}

/// What the event loop does with a live event of a task.
fn live_task(worker: &mut Worker, app: &mut App, id: Uuid) -> bool {
    if worker.reload_includes(app, id) {
        return false;
    }
    app.queue_change(TaskChange { id, ..change() });
    worker.reload();
    true
}

/// A write of the first task that has worked, its response in but not yet polled.
fn own_write_reloading() -> (Fixture, Worker, Sender<Response>, Receiver<Request>) {
    let (mut f, mut worker, mut queue, responses, requests) = fake_worker();
    queue.push(Event::Key(key(KeyCode::Char(' '))), &worker, &f.app);
    queue.drain(&mut worker, &mut f.app, |_, _| panic!("no editor"));
    requests.try_iter().for_each(drop);
    responses
        .send(Response::Done(Box::new(job::tests_outcome())))
        .unwrap();
    (f, worker, responses, requests)
}

#[test]
fn the_event_of_an_own_write_does_not_reload_again() {
    let (mut f, mut worker, responses, requests) = own_write_reloading();
    let (own, other) = (f.app.tasks[0].id, f.app.tasks[1].id);
    assert_eq!(started(&mut worker, &requests, &mut f.app), 1);

    assert!(!live_task(&mut worker, &mut f.app, own));
    assert!(live_task(&mut worker, &mut f.app, other));
    answer(&mut worker, &responses, &mut f.app);
    assert_eq!(
        started(&mut worker, &requests, &mut f.app),
        1,
        "for the other"
    );
    answer(&mut worker, &responses, &mut f.app);
    assert!(!f.app.is_highlighted(own));
    assert!(f.app.is_highlighted(other));
}

#[test]
fn only_the_first_event_of_an_own_write_is_skipped() {
    let (mut f, mut worker, _responses, requests) = own_write_reloading();
    let own = f.app.tasks[0].id;
    assert_eq!(started(&mut worker, &requests, &mut f.app), 1);
    assert!(!live_task(&mut worker, &mut f.app, own));
    assert!(live_task(&mut worker, &mut f.app, own));
}

#[test]
fn an_event_before_the_reload_starts_or_after_it_ends_reloads() {
    let (mut f, mut worker, responses, requests) = own_write_reloading();
    let own = f.app.tasks[0].id;
    // The write's response is not polled yet, so no reload is on its way.
    assert!(live_task(&mut worker, &mut f.app, own));
    assert_eq!(started(&mut worker, &requests, &mut f.app), 1);
    answer(&mut worker, &responses, &mut f.app);
    assert!(live_task(&mut worker, &mut f.app, own));
}

#[test]
fn a_failed_reload_that_stood_in_for_an_event_is_asked_for_again() {
    let (mut f, mut worker, responses, requests) = own_write_reloading();
    let own = f.app.tasks[0].id;
    assert_eq!(started(&mut worker, &requests, &mut f.app), 1);
    assert!(!live_task(&mut worker, &mut f.app, own));
    responses
        .send(Response::Loaded(Box::new(Err(Error::Invalid("no".into())))))
        .unwrap();
    assert_eq!(started(&mut worker, &requests, &mut f.app), 1);
}

#[test]
fn an_event_after_one_already_waiting_for_the_task_reloads() {
    let (mut f, mut worker, _responses, requests) = own_write_reloading();
    let own = f.app.tasks[0].id;
    // The write's own event came before its response was noted.
    f.app.queue_change(TaskChange {
        id: own,
        ..change()
    });
    assert_eq!(started(&mut worker, &requests, &mut f.app), 1);
    assert!(live_task(&mut worker, &mut f.app, own));
}

#[test]
fn a_failed_write_does_not_make_the_next_event_of_its_task_own() {
    let (mut f, mut worker, mut queue, responses, requests) = fake_worker();
    let own = f.app.tasks[0].id;
    queue.push(Event::Key(key(KeyCode::Char(' '))), &worker, &f.app);
    queue.drain(&mut worker, &mut f.app, |_, _| panic!("no editor"));
    responses.send(failed()).unwrap();
    worker.poll(&mut f.app);
    requests.try_iter().for_each(drop);
    worker.reload();
    assert_eq!(started(&mut worker, &requests, &mut f.app), 1);
    assert!(live_task(&mut worker, &mut f.app, own));
}

/// The fake worker with two more tasks in the No date section, the first of them selected.
fn reorderable() -> (
    Fixture,
    Worker,
    InputQueue,
    Sender<Response>,
    Receiver<Request>,
    [Uuid; 2],
) {
    let (mut f, worker, queue, responses, requests) = fake_worker();
    let mut tasks = f.app.tasks.clone();
    let one = task("one", f.nudo, None, None);
    let two = task("two", f.nudo, None, None);
    let ids = [one.id, two.id];
    tasks.extend([one, two]);
    f.app.set_data(f.app.projects.clone(), tasks);
    f.app.select_task(ids[0]);
    (f, worker, queue, responses, requests, ids)
}

fn push(queue: &mut InputQueue, worker: &mut Worker, app: &mut App, event: KeyEvent) {
    queue.push(Event::Key(event), worker, app);
    queue.drain(worker, app, |_, _| panic!("no editor"));
}

/// The reorders sent so far.
fn reorders(requests: &Receiver<Request>) -> Vec<(Uuid, Anchor)> {
    requests
        .try_iter()
        .filter_map(|request| match request {
            Request::Job(job) => match *job {
                Job::Reorder(id, anchor) => Some((id, anchor)),
                _ => None,
            },
            _ => None,
        })
        .collect()
}

#[test]
fn j_and_k_write_nothing_until_the_keys_stop() {
    let (mut f, mut worker, mut queue, _responses, requests, [one, two]) = reorderable();
    for _ in 0..3 {
        push(&mut queue, &mut worker, &mut f.app, key(KeyCode::Char('K')));
        push(&mut queue, &mut worker, &mut f.app, key(KeyCode::Char('J')));
    }
    push(&mut queue, &mut worker, &mut f.app, key(KeyCode::Char('K')));
    assert!(reorders(&requests).is_empty());
    assert!(!worker.busy());

    f.app.flush_reorders(Instant::now());
    queue.drain(&mut worker, &mut f.app, |_, _| panic!("no editor"));
    // No date lists them against their position, so up is after.
    assert_eq!(reorders(&requests), [(one, Anchor::After(two))]);
    assert!(worker.writing());
}

#[test]
fn a_key_that_writes_goes_after_the_move() {
    let (mut f, mut worker, mut queue, _responses, requests, [one, two]) = reorderable();
    push(&mut queue, &mut worker, &mut f.app, key(KeyCode::Char('K')));
    push(&mut queue, &mut worker, &mut f.app, key(KeyCode::Char('+')));
    assert_eq!(reorders(&requests), [(one, Anchor::After(two))]);
    assert_eq!(queue.waiting(), 1, "the postponing waits for it");
}

#[test]
fn quitting_sends_the_move_and_waits_for_it() {
    let (mut f, mut worker, mut queue, responses, requests, _) = reorderable();
    push(&mut queue, &mut worker, &mut f.app, key(KeyCode::Char('K')));
    push(&mut queue, &mut worker, &mut f.app, key(KeyCode::Char('q')));
    assert_eq!(reorders(&requests).len(), 1);
    assert!(!f.app.quit);
    responses
        .send(Response::Done(Box::new(job::tests_outcome())))
        .unwrap();
    worker.poll(&mut f.app);
    queue.drain(&mut worker, &mut f.app, |_, _| panic!("no editor"));
    assert!(f.app.quit);
    assert_eq!(queue.parting_failure(&f.app), None);
}

#[test]
fn a_move_waits_for_the_reload_of_the_write_before_it() {
    let (mut f, mut worker, mut queue, responses, requests) = reload_on_its_way();
    let mut tasks = f.app.tasks.clone();
    let one = task("one", f.nudo, None, None);
    let one_id = one.id;
    tasks.push(one);
    f.app.set_data(f.app.projects.clone(), tasks);
    let someday = f
        .app
        .tasks
        .iter()
        .find(|t| t.title == "someday")
        .unwrap()
        .id;
    f.app.select_task(someday);
    f.app.handle_key(key(KeyCode::Char('K')));
    assert!(f.app.reorder_pending());
    f.app.flush_reorders(Instant::now());
    queue.drain(&mut worker, &mut f.app, |_, _| panic!("no editor"));
    assert!(
        reorders(&requests).is_empty(),
        "not while the reload is on its way"
    );

    responses.send(loaded(&f.app)).unwrap();
    worker.poll(&mut f.app);
    queue.drain(&mut worker, &mut f.app, |_, _| panic!("no editor"));
    assert_eq!(reorders(&requests), [(someday, Anchor::After(one_id))]);
    assert_eq!(queue.waiting(), 1, "`+` goes after it");
}

#[test]
fn j_and_k_go_ahead_of_a_write() {
    let (mut f, mut worker, mut queue, _responses, requests, _) = reorderable();
    push(&mut queue, &mut worker, &mut f.app, key(KeyCode::Char('+')));
    assert!(worker.writing());
    push(&mut queue, &mut worker, &mut f.app, key(KeyCode::Char('K')));
    assert_eq!(queue.waiting(), 0);
    assert!(f.app.reorder_pending());
    f.app.flush_reorders(Instant::now());
    queue.drain(&mut worker, &mut f.app, |_, _| panic!("no editor"));
    assert!(reorders(&requests).is_empty(), "one write at a time");
}

#[test]
fn switching_view_sends_the_move() {
    let (mut f, mut worker, mut queue, _responses, requests, [one, two]) = reorderable();
    push(&mut queue, &mut worker, &mut f.app, key(KeyCode::Char('K')));
    push(&mut queue, &mut worker, &mut f.app, key(KeyCode::Char('1')));
    assert_eq!(f.app.view, View::Today);
    assert_eq!(reorders(&requests), [(one, Anchor::After(two))]);
}

#[test]
fn a_failed_move_puts_the_task_back_and_reloads() {
    let (mut f, mut worker, mut queue, responses, requests, [one, two]) = reorderable();
    let before = titles(&f.app);
    push(&mut queue, &mut worker, &mut f.app, key(KeyCode::Char('K')));
    assert_ne!(titles(&f.app), before);
    f.app.flush_reorders(Instant::now());
    queue.drain(&mut worker, &mut f.app, |_, _| panic!("no editor"));
    assert_eq!(reorders(&requests), [(one, Anchor::After(two))]);

    responses.send(failed()).unwrap();
    worker.poll(&mut f.app);
    assert_eq!(titles(&f.app), before);
    assert_eq!(f.app.status.as_ref().unwrap().text, "no");
    assert!(matches!(requests.try_recv(), Ok(Request::Load { .. })));
}

#[test]
fn a_second_ctrl_c_tells_of_a_move_never_sent() {
    let (mut f, mut worker, mut queue, _responses, _requests, _) = reorderable();
    push(&mut queue, &mut worker, &mut f.app, key(KeyCode::Char('+')));
    push(&mut queue, &mut worker, &mut f.app, key(KeyCode::Char('K')));
    push(&mut queue, &mut worker, &mut f.app, ctrl('c'));
    assert!(!f.app.quit);
    push(&mut queue, &mut worker, &mut f.app, ctrl('c'));
    assert!(f.app.quit);
    let why = queue.parting_failure(&f.app).unwrap();
    assert!(why.ends_with(&fl!("tui-error-unsent")), "{why}");
}

#[test]
fn moves_reach_the_server_before_quitting() {
    let mut s = session(&["a", "b", "c"]);
    s.press(KeyCode::Char('J'));
    s.press(KeyCode::Char('J'));
    s.press(KeyCode::Char('q'));
    s.pump();
    assert!(s.app.quit);
    let mut tasks = s.server_tasks();
    tasks.sort_by(|a, b| a.position.total_cmp(&b.position));
    let order: Vec<&str> = tasks.iter().map(|t| t.title.as_str()).collect();
    assert_eq!(order, ["b", "c", "a"]);
}

#[test]
fn a_due_move_behind_a_write_does_not_wake_the_loop_at_once() {
    let (mut f, mut worker, mut queue, _responses, _requests, _) = reorderable();
    push(&mut queue, &mut worker, &mut f.app, key(KeyCode::Char('K')));
    let wait = worker.reorder_wait(&f.app, Instant::now()).unwrap();
    assert!(wait > Duration::ZERO && wait <= REORDER_DEBOUNCE);
    push(&mut queue, &mut worker, &mut f.app, key(KeyCode::Char('+')));
    assert!(worker.busy());
    push(&mut queue, &mut worker, &mut f.app, key(KeyCode::Char('K')));
    f.app.flush_reorders(Instant::now());
    // The busy poll wakes it up once the worker is free.
    assert_eq!(worker.reorder_wait(&f.app, Instant::now()), None);
}

#[test]
fn a_failed_write_drops_the_moves_not_sent_and_puts_the_tasks_back() {
    let (mut f, mut worker, mut queue, responses, requests, _) = reorderable();
    push(&mut queue, &mut worker, &mut f.app, key(KeyCode::Char('+')));
    let before = titles(&f.app);
    push(&mut queue, &mut worker, &mut f.app, key(KeyCode::Char('K')));
    assert_ne!(titles(&f.app), before);

    responses.send(failed()).unwrap();
    worker.poll(&mut f.app);
    assert!(worker.take_failed());
    queue.write_failed(&mut f.app);
    assert!(!f.app.reorder_pending());
    assert_eq!(titles(&f.app), before);
    queue.drain(&mut worker, &mut f.app, |_, _| panic!("no editor"));
    assert!(reorders(&requests).is_empty());
}

/// The jobs sent so far, leaving out the reloads.
fn jobs(requests: &Receiver<Request>) -> Vec<Job> {
    requests
        .try_iter()
        .filter_map(|request| match request {
            Request::Job(job) => Some(*job),
            _ => None,
        })
        .collect()
}

/// Answers the write on its way and the reload after it, then lets the keys go.
fn write_and_reload_done(
    f: &mut Fixture,
    worker: &mut Worker,
    queue: &mut InputQueue,
    responses: &Sender<Response>,
) {
    responses
        .send(Response::Done(Box::new(job::tests_outcome())))
        .unwrap();
    worker.poll(&mut f.app);
    responses.send(loaded(&f.app)).unwrap();
    worker.poll(&mut f.app);
    queue.drain(worker, &mut f.app, |_, _| panic!("no editor"));
}

#[test]
fn asking_to_delete_a_task_goes_after_its_move() {
    let (mut f, mut worker, mut queue, responses, requests, [one, two]) = reorderable();
    push(&mut queue, &mut worker, &mut f.app, key(KeyCode::Char('K')));
    push(&mut queue, &mut worker, &mut f.app, key(KeyCode::Delete));
    assert_eq!(reorders(&requests), [(one, Anchor::After(two))]);
    assert_eq!(queue.waiting(), 1, "the question waits for the move");

    write_and_reload_done(&mut f, &mut worker, &mut queue, &responses);
    let asked: Vec<Uuid> = jobs(&requests)
        .into_iter()
        .filter_map(|job| match job {
            Job::AskDeleteTask { id, .. } => Some(id),
            _ => None,
        })
        .collect();
    assert_eq!(asked, [one]);
}

#[test]
fn deleting_a_subtask_goes_after_its_move() {
    let (mut f, mut worker, mut queue, responses, requests) = fake_worker();
    let second = task("second subtask", f.nudo, None, Some(f.today));
    let second_id = second.id;
    let mut tasks = f.app.tasks.clone();
    tasks.push(second);
    f.app.set_data(f.app.projects.clone(), tasks);
    f.app.select_task(f.today);
    push(&mut queue, &mut worker, &mut f.app, key(KeyCode::Right));
    push(&mut queue, &mut worker, &mut f.app, key(KeyCode::Char('j')));
    assert_eq!(f.app.detail_subtask().map(|t| t.id), Some(f.child));
    push(&mut queue, &mut worker, &mut f.app, key(KeyCode::Char('J')));
    push(&mut queue, &mut worker, &mut f.app, key(KeyCode::Delete));
    assert_eq!(reorders(&requests), [(f.child, Anchor::After(second_id))]);
    assert_eq!(f.app.mode, Mode::Normal, "the question waits for the move");

    write_and_reload_done(&mut f, &mut worker, &mut queue, &responses);
    assert!(matches!(
        f.app.mode,
        Mode::ConfirmDeleteTask { id, open: 0, completed: 0, .. } if id == f.child
    ));
    push(&mut queue, &mut worker, &mut f.app, key(KeyCode::Char('y')));
    let deleted: Vec<Uuid> = jobs(&requests)
        .into_iter()
        .filter_map(|job| match job {
            Job::Delete(id) => Some(id),
            _ => None,
        })
        .collect();
    assert_eq!(deleted, [f.child]);
}

/// A session with a task that has an open and a completed subtask, the task selected.
fn with_subtasks() -> (Session, Uuid) {
    let mut s = session(&["parent"]);
    let parent = s.app.tasks[0].clone();
    for title in ["open one", "done one"] {
        let subtask = s
            .client
            .add_task(&NewTask {
                project_id: parent.project_id,
                parent_id: Some(parent.id),
                title: title.into(),
                notes_md: String::new(),
                due_date: None,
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
        s.app.mode,
        Mode::ConfirmDeleteTask {
            id: parent,
            title: "parent".into(),
            open: 1,
            completed: 1,
        }
    );
    assert_eq!(s.server_tasks().len(), 3, "only counted");

    s.press(KeyCode::Char('n'));
    s.pump();
    assert_eq!(s.app.mode, Mode::Normal);
    assert_eq!(s.server_tasks().len(), 3);
    assert!(s.app.task(parent).is_some());

    s.press(KeyCode::Delete);
    s.pump();
    s.press(KeyCode::Char('y'));
    s.pump();
    assert!(s.server_tasks().is_empty());

    s.press(KeyCode::Char('u'));
    s.pump();
    assert_eq!(s.server_tasks().len(), 3, "the subtasks come back too");
    assert!(s.app.task(parent).is_some());
}

#[test]
fn a_dropped_task_question_says_so_in_the_footer() {
    let (mut s, parent) = with_subtasks();
    s.send(Command::AskDeleteTask(parent));
    s.press(KeyCode::Char('?'));
    s.pump();
    assert_eq!(s.app.mode, Mode::Help);
    let status = s.app.status.as_ref().expect("a notice");
    assert!(!status.error);
    assert!(status.text.contains("not started"), "{}", status.text);
    assert_eq!(s.server_tasks().len(), 3);
}

#[test]
fn a_move_reaches_the_server_before_the_task_is_deleted() {
    let mut s = session(&["a", "b", "c"]);
    s.press(KeyCode::Char('J'));
    s.press(KeyCode::Delete);
    s.pump();
    assert!(matches!(&s.app.mode, Mode::ConfirmDeleteTask { title, .. } if title == "a"));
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
