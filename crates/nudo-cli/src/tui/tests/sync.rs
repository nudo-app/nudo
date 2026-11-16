//! The sync protocol of ADR 0026, end to end: a real nudod, the real live stream
//! (`live::spawn`) and a real worker. Writes from the TUI's own client are not announced to
//! it; those of another client (`Client::as_another_session`) are, and highlight once a
//! reload shows them.
//!
//! An absence is never proved by waiting. Events come in the order nudod sent them, so a
//! write from another client sent last, the *sentinel*, arriving first proves that every
//! event before it was dropped.

use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::sync::mpsc::{self, Receiver};

use nudo_core::api::{self, Anchor};
use nudo_core::model::{NewTask, TaskPatch};

use super::*;
use crate::client::Client;
use crate::client::tests::nudod;
use crate::tui::runtime::event_loop::on_live;
use crate::tui::runtime::live::{self, LiveEvent};
use crate::tui::shared::live::{ChangeKind, TaskChange};

/// Longest wait for anything in these tests.
const WAIT: Duration = Duration::from_secs(5);

/// The events of the stream of `server`, as the TUI of session `own` gets them.
fn stream(server: String, own: Uuid) -> Receiver<LiveEvent> {
    let (tx, events) = mpsc::channel();
    live::spawn(server, None, own, tx);
    events
}

/// The live stream of `client`'s server, as the TUI of `client` follows it, once it is
/// open.
fn follow(client: &Client) -> Receiver<LiveEvent> {
    let events = stream(client.server().to_string(), client.session_id());
    assert_eq!(next(&events), LiveEvent::Connected);
    // The reload that follows every connection.
    assert_eq!(next(&events), LiveEvent::Changed);
    events
}

fn next(events: &Receiver<LiveEvent>) -> LiveEvent {
    events.recv_timeout(WAIT).expect("a live event")
}

fn add(client: &Client, project: ProjectId, title: &str) -> Task {
    let task = NewTask {
        project_id: project,
        title: title.into(),
        ..Default::default()
    };
    client.add_task(&task).unwrap()
}

/// What the stream says of a task change.
fn task_change(task: &Task, kind: ChangeKind) -> LiveEvent {
    LiveEvent::Task(TaskChange {
        id: task.id,
        project_id: task.project_id,
        kind,
    })
}

/// A write from another client, and the event it comes back as.
fn sentinel(client: &Client, project: ProjectId) -> LiveEvent {
    let task = add(&client.as_another_session(), project, "sentinel");
    task_change(&task, ChangeKind::Created)
}

/// The TUI's data, loaded from the server of `client`, starting on project `home`.
fn loaded_app(client: &Client, home: ProjectId) -> App {
    let mut app = App::new(Some(home), day(TODAY), "test".into());
    crate::tui::load(client, &mut app).unwrap();
    app
}

/// Asks `worker` for a reload and waits until it has landed.
fn reload(worker: &mut PolledWorker, app: &mut App) {
    worker.reload();
    let deadline = Instant::now() + WAIT;
    while worker.pending() {
        assert!(Instant::now() < deadline, "the reload never ended");
        worker.poll(app);
        std::thread::sleep(Duration::from_millis(1));
    }
}

#[test]
fn an_own_write_is_not_announced_and_another_clients_is() {
    let client = nudod();
    let inbox = client.inbox().unwrap().id;
    let events = follow(&client);

    let mine = add(&client, inbox, "mine");
    let patch = TaskPatch {
        title: Some("still mine".into()),
        ..Default::default()
    };
    client.edit_task(&mine.id.to_string(), &patch).unwrap();
    let other = client.as_another_session();
    let theirs = add(&other, inbox, "theirs");
    assert_eq!(next(&events), task_change(&theirs, ChangeKind::Created));

    // Another client's change to a task this TUI wrote is someone else's too.
    other.complete(mine.id, None).unwrap();
    assert_eq!(next(&events), task_change(&mine, ChangeKind::Updated));
}

#[test]
fn every_write_of_the_tui_counts_as_its_own() {
    let client = nudod();
    let init = |path: &str| {
        let request = api::ResolveRequest {
            identity: nudo_core::project::ProjectIdentity {
                aliases: Vec::new(),
                key: path.into(),
                name: path.into(),
                kind: ProjectKind::Dir,
                root: path.into(),
            },
            machine: "laptop".into(),
            create: true,
        };
        client.init(&request).unwrap().project.id
    };
    let (project, other, gone) = (init("/tmp/one"), init("/tmp/two"), init("/tmp/three"));
    let first = add(&client, project, "first");
    let second = add(&client, project, "second");
    let mut app = loaded_app(&client, project);
    let events = follow(&client);
    let run = |app: &mut App, effect| {
        crate::tui::apply(&client, app, effect, |_, _| panic!("no editor"));
        let status = app.chrome().status();
        assert!(
            !status.is_some_and(|s| s.error),
            "{:?}",
            status.map(|s| &s.text)
        );
    };

    let changes: [&dyn Fn(&App) -> Effect; 8] = [
        &|app| Effect::set_done(app, first.id, true),
        &|app| Effect::set_done(app, first.id, false),
        &|_| Effect::SetTitle(first.id, "renamed".into()),
        &|app| Effect::set_due(app, first.id, Some(day("2026-11-02"))),
        &|app| Effect::set_due(app, first.id, None),
        &|_| Effect::SetNotes(first.id, "notes".into()),
        &|_| Effect::Reorder(second.id, Anchor::Before(first.id)),
        &|app| Effect::move_to(app, first.id, other),
    ];
    for change in changes {
        let effect = change(&app);
        run(&mut app, effect);
    }
    // Adding, even twice in a row.
    app.open_view(View::Project(project));
    for title in ["one", "two"] {
        let add = Effect::Add {
            project: Some(project),
            parent: None,
            title: title.into(),
            due: None,
            labels: Vec::new(),
        };
        run(&mut app, add);
    }
    // Deleting and bringing it back, which the server announces as a creation.
    run(&mut app, Effect::Delete(second.id));
    let undo = app
        .handle_key(key(KeyCode::Char('u')))
        .expect("the delete to undo");
    run(&mut app, undo);
    // Projects too.
    run(&mut app, Effect::RenameProject(other, "renamed".into()));
    let name = app.project_name(gone).into_owned();
    run(&mut app, Effect::DeleteProject { id: gone, name });

    let sentinel = sentinel(&client, project);
    assert_eq!(next(&events), sentinel);
}

#[test]
fn a_change_from_another_client_is_highlighted_after_the_reload() {
    let client = nudod();
    let inbox = client.inbox().unwrap().id;
    let task = add(&client, inbox, "shared");
    let mut app = loaded_app(&client, inbox);
    let mut worker = PolledWorker::spawn(client.clone());
    let events = follow(&client);

    let patch = TaskPatch {
        title: Some("edited elsewhere".into()),
        ..Default::default()
    };
    let other = client.as_another_session();
    other.edit_task(&task.id.to_string(), &patch).unwrap();
    let event = next(&events);
    assert_eq!(event, task_change(&task, ChangeKind::Updated));

    on_live(&mut app, event, worker.next_generation());
    assert!(
        !app.is_highlighted(task.id),
        "not before the reload shows it"
    );
    reload(&mut worker, &mut app);
    assert!(app.is_highlighted(task.id));
    assert_eq!(app.task(task.id).unwrap().title, "edited elsewhere");
}

/// A server too old to echo sessions: it answers one `/events` with these events, as nudod
/// sent them before ADR 0026, and closes the stream.
fn old_server(events: &[api::Event]) -> String {
    let body: String = events
        .iter()
        .map(|event| {
            let data = serde_json::to_string(event).unwrap();
            format!("event: {}\ndata: {data}\n\n", event.name())
        })
        .collect();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let server = format!("http://{}", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut head = BufReader::new(stream.try_clone().unwrap());
        let mut line = String::new();
        while head.read_line(&mut line).unwrap() > 0 && line != "\r\n" {
            line.clear();
        }
        let length = body.len();
        let reply = format!(
            "HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\ncontent-length: {length}\r\n\r\n{body}"
        );
        stream.write_all(reply.as_bytes()).unwrap();
    });
    server
}

#[test]
fn a_server_without_session_ids_makes_every_event_foreign() {
    let client = nudod();
    let inbox = client.inbox().unwrap().id;
    let mut app = loaded_app(&client, inbox);
    let mut worker = PolledWorker::spawn(client.clone());

    // The TUI's own write, announced as an older server does: without a session.
    let mine = add(&client, inbox, "mine");
    let server = old_server(&[api::Event::TaskCreated { task: mine.clone() }]);
    let events = stream(server, client.session_id());
    assert_eq!(next(&events), LiveEvent::Connected);
    assert_eq!(next(&events), LiveEvent::Changed);
    let event = next(&events);
    assert_eq!(event, task_change(&mine, ChangeKind::Created));

    // The cost, until that server is upgraded: the TUI's own task is highlighted.
    on_live(&mut app, event, worker.next_generation());
    reload(&mut worker, &mut app);
    assert!(app.is_highlighted(mine.id));
}
