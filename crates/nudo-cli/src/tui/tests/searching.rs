//! Search over every task of the view on the server: open ones whatever `c` shows, and
//! completed ones as `c` shows them in the list.

use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::{Duration, Instant};

use chrono::Utc;

use super::*;
use crate::client::tests::nudod;
use crate::error::Error;
use crate::tui::app::{REORDER_DEBOUNCE, SEARCH_DEBOUNCE};
use crate::tui::runtime::worker::{Request, Response};
use nudo_core::model::NewTask;

/// Not loaded, as an older completed task isn't while `c` hides it.
fn old_done(title: &str, project: ProjectId) -> Task {
    let mut task = task(title, project, None, None);
    task.completed_at = Some(local_noon("2026-01-15"));
    task
}

/// The fixture listing every completed task, so that the old ones a search finds show.
fn fixture_all() -> Fixture {
    Fixture::standard().with_done(CompletedFilter::All).build()
}

fn searches(requests: &Receiver<Request>) -> Vec<Search> {
    requests
        .try_iter()
        .filter_map(|request| match request {
            Request::Search(search) => Some(search),
            _ => None,
        })
        .collect()
}

#[test]
fn completed_results_show_as_c_shows_completed_tasks() {
    use CompletedFilter::{All, Hidden, Recent, Today};

    for (done, expected) in [
        (Today, &["report today"][..]),
        (Recent, &["report today", "report yesterday"]),
        (All, &["report today", "report yesterday", "old report"]),
        (Hidden, &[]),
    ] {
        let mut f = Fixture::standard().with_done(done).build();
        let mut today = task("report today", f.nudo, None, None);
        today.completed_at = Some(local_noon(TODAY));
        let mut yesterday = task("report yesterday", f.nudo, None, None);
        yesterday.completed_at = Some(local_noon("2026-10-18"));
        let old = old_done("old report", f.nudo);
        search(&mut f, "report");
        found_tasks(&mut f.app, vec![today, yesterday, old]);
        assert_eq!(titles(&f.app), expected, "{done:?}");
    }
}

#[test]
fn completed_tasks_show_in_upcoming() {
    let mut f = fixture_all();
    f.app.handle_key(key(KeyCode::Char('2')));
    assert_eq!(f.app.list().view(), View::Upcoming);
    search(&mut f, "fin");
    found(&mut f.app, &["finished", "tomorrow thing"]);
    assert_eq!(titles(&f.app), ["tomorrow thing", "finished"]);
}

#[test]
fn open_tasks_must_belong_to_the_view() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('1')));
    assert_eq!(f.app.list().view(), View::Today);
    search(&mut f, "e");
    found(
        &mut f.app,
        &["someday", "next week", "due today", "tomorrow thing"],
    );
    assert_eq!(titles(&f.app), ["due today"]);
}

#[test]
fn a_project_view_leaves_out_other_projects() {
    let mut f = fixture_all();
    let other = old_done("other project", f.other);
    let mine = old_done("my project", f.nudo);
    search(&mut f, "project");
    found_tasks(&mut f.app, vec![other, mine]);
    assert_eq!(titles(&f.app), ["my project"]);
}

#[test]
fn open_tasks_keep_the_ranking_and_completed_ones_go_last_the_newest_first() {
    let mut f = fixture_all();
    f.app.handle_key(key(KeyCode::Char('3')));
    let older = old_done("older", f.nudo);
    let mut newer = old_done("newer", f.nudo);
    newer.completed_at = Some(local_noon("2026-03-15"));
    let ranked = |f: &Fixture, title: &str| {
        let task = f.app.data().tasks().iter().find(|t| t.title == title);
        task.unwrap().clone()
    };
    let hits = vec![
        older,
        ranked(&f, "someday"),
        newer,
        ranked(&f, "next week"),
        ranked(&f, "late one"),
    ];
    search(&mut f, "x");
    found_tasks(&mut f.app, hits);
    assert_eq!(
        titles(&f.app),
        ["someday", "next week", "late one", "newer", "older"]
    );
    assert_eq!(
        sections(&f.app),
        [(SectionKey::CompletedResults, 2)],
        "only the completed ones have a header"
    );
    let drawn = render(&mut f.app, 80, 24);
    assert!(drawn.contains("Completed"), "{drawn}");
}

#[test]
fn a_subtask_shows_on_its_own_even_next_to_its_parent() {
    let mut f = fixture();
    search(&mut f, "a");
    found(&mut f.app, &["a subtask", "due today"]);
    assert_eq!(titles(&f.app), ["a subtask", "due today"]);
}

#[test]
fn folding_completed_does_not_hide_results() {
    let mut f = fixture_all();
    f.app.fold_section(SectionKey::Completed);
    search(&mut f, "fin");
    found(&mut f.app, &["finished"]);
    assert_eq!(titles(&f.app), ["finished"]);
}

#[test]
fn a_result_that_is_not_loaded_can_be_opened_and_acted_on() {
    let mut f = fixture_all();
    let old = old_done("old report", f.nudo);
    let id = old.id;
    search(&mut f, "report");
    found_tasks(&mut f.app, vec![old]);
    f.app.handle_key(key(KeyCode::Enter));

    assert_eq!(f.app.selected_task().map(|t| t.id), Some(id));
    assert_eq!(
        f.app.handle_key(key(KeyCode::Char('x'))),
        Some(Effect::set_done(&f.app, id, false))
    );
    f.app.handle_key(key(KeyCode::Right));
    assert_eq!(f.app.open_task().map(|t| t.id), Some(id));
}

#[test]
fn a_result_shows_what_a_reload_knows_of_it() {
    let mut f = fixture();
    search(&mut f, "someday");
    found(&mut f.app, &["someday"]);
    let mut tasks = f.app.data().tasks().to_vec();
    let task = tasks.iter_mut().find(|t| t.title == "someday").unwrap();
    task.completed_at = Some(Utc::now());
    set_tasks(&mut f.app, tasks);
    assert_eq!(
        sections(&f.app),
        [(SectionKey::CompletedResults, 1)],
        "completed before the search runs again"
    );
}

#[test]
fn subtasks_of_a_result_are_asked_for_once_per_reload() {
    let mut f = fixture_all();
    let old = old_done("old report", f.nudo);
    let id = old.id;
    let mut sub = old_done("old step", f.nudo);
    sub.parent_id = Some(id);
    search(&mut f, "report");
    found_tasks(&mut f.app, vec![old]);
    f.app.handle_key(key(KeyCode::Enter));
    assert_eq!(f.app.subtasks_wanted(), None, "nothing is open");
    f.app.handle_key(key(KeyCode::Right));
    assert_eq!(f.app.subtasks_wanted(), Some(id));

    f.app.subtasks_ended(id, Ok(vec![sub]));
    assert_eq!(f.app.subtasks_wanted(), None);
    let names: Vec<&str> = f
        .app
        .subtasks(id)
        .iter()
        .map(|t| t.title.as_str())
        .collect();
    assert_eq!(names, ["old step"]);

    let tasks = f.app.data().tasks().to_vec();
    set_tasks(&mut f.app, tasks);
    assert_eq!(f.app.subtasks_wanted(), Some(id), "they may have changed");
    assert_eq!(f.app.subtasks(id).len(), 1, "and stay until the answer");
}

/// A result open in the detail, whose subtask the app wants. Returns its id and the
/// subtask.
fn result_with_a_subtask_open(f: &mut Fixture) -> (TaskId, Task) {
    let old = old_done("old report", f.nudo);
    let id = old.id;
    let mut sub = old_done("old step", f.nudo);
    sub.parent_id = Some(id);
    search(f, "report");
    found_tasks(&mut f.app, vec![old]);
    f.app.handle_key(key(KeyCode::Enter));
    f.app.handle_key(key(KeyCode::Right));
    assert_eq!(f.app.subtasks_wanted(), Some(id));
    (id, sub)
}

#[test]
fn subtasks_of_a_result_go_through_the_worker_one_at_a_time() {
    let mut f = fixture_all();
    let (id, sub) = result_with_a_subtask_open(&mut f);
    let (mut worker, requests, responses) = fake_channels();
    worker.poll(&mut f.app);
    let asked: Vec<TaskId> = requests
        .try_iter()
        .map(|request| match request {
            Request::Subtasks(id) => id,
            _ => panic!("not the subtasks"),
        })
        .collect();
    assert_eq!(asked, [id]);
    assert!(f.app.chrome().status().is_none(), "it went");

    worker.poll(&mut f.app);
    assert!(
        matches!(requests.try_recv(), Err(TryRecvError::Empty)),
        "one at a time"
    );
    assert!(worker.pending(), "the spinner covers them");

    responses
        .send(Response::Subtasks(id, Box::new(Ok(vec![sub]))))
        .unwrap();
    assert!(worker.poll(&mut f.app));
    let names: Vec<&str> = f
        .app
        .subtasks(id)
        .iter()
        .map(|t| t.title.as_str())
        .collect();
    assert_eq!(names, ["old step"]);
    assert!(!worker.pending());
}

#[test]
fn subtasks_that_cannot_be_asked_for_say_why() {
    let mut f = fixture_all();
    result_with_a_subtask_open(&mut f);
    let (mut worker, requests, _responses) = fake_channels();
    drop(requests);
    worker.poll(&mut f.app);
    let status = f.app.chrome().status().expect("a message");
    assert!(status.error);
    assert_eq!(status.text, fl!("tui-error-worker"));
    assert_eq!(
        f.app.subtasks_wanted(),
        None,
        "asked once, whatever the answer"
    );
    assert!(!worker.pending());
}

#[test]
fn clearing_a_search_leaves_a_result_that_is_not_loaded() {
    let mut f = fixture_all();
    let old = old_done("old report", f.nudo);
    let id = old.id;
    search(&mut f, "report");
    found_tasks(&mut f.app, vec![old]);
    f.app.handle_key(key(KeyCode::Enter));
    f.app.handle_key(key(KeyCode::Right));
    assert!(f.app.detail_open());
    f.app.handle_key(key(KeyCode::Left));
    f.app.handle_key(key(KeyCode::Esc));
    f.app.handle_key(key(KeyCode::Esc));
    assert_eq!(f.app.search().filter(), "");
    assert_ne!(f.app.open_task().map(|t| t.id), Some(id));
}

#[test]
fn c_during_a_search_hides_and_shows_the_completed_results() {
    let mut f = fixture_all();
    search(&mut f, "fin");
    f.app.handle_key(key(KeyCode::Enter));
    found(&mut f.app, &["finished", "someday"]);
    assert_eq!(titles(&f.app), ["someday", "finished"]);
    f.app.handle_key(key(KeyCode::Char('c')));
    assert_eq!(f.app.list().done(), CompletedFilter::Hidden);
    assert_eq!(titles(&f.app), ["someday"], "the open ones stay");
    // Back to the old ones, the result comes back without searching again.
    for _ in 0..3 {
        f.app.handle_key(key(KeyCode::Char('c')));
    }
    assert_eq!(f.app.list().done(), CompletedFilter::All);
    assert_eq!(titles(&f.app), ["someday", "finished"]);
}

#[test]
fn c_does_not_skip_modes_because_of_a_search() {
    let mut f = fixture();
    let mut plain = fixture();
    search(&mut f, "zzz");
    f.app.handle_key(key(KeyCode::Enter));
    found(&mut f.app, &[]);
    f.app.handle_key(key(KeyCode::Char('c')));
    plain.app.handle_key(key(KeyCode::Char('c')));
    assert_eq!(f.app.list().done(), plain.app.list().done());
}

#[test]
fn reordering_a_result_says_why_it_cannot() {
    let mut f = fixture();
    search(&mut f, "e");
    found(&mut f.app, &["someday", "next week"]);
    f.app.handle_key(key(KeyCode::Enter));
    assert_eq!(f.app.handle_key(key(KeyCode::Char('j'))), None);
    assert!(f.app.chrome().status().is_some_and(|s| s.error));
}

#[test]
fn a_view_of_another_project_does_not_show_old_results() {
    let mut f = fixture();
    search(&mut f, "fin");
    f.app.handle_key(key(KeyCode::Enter));
    found(&mut f.app, &["finished"]);
    let shown = titles(&f.app);
    f.app.handle_key(key(KeyCode::Char('3')));
    assert!(f.app.search_due(Instant::now()).is_some(), "it runs again");
    assert_ne!(
        titles(&f.app),
        shown,
        "the list of the view until it answers"
    );
}

#[test]
fn an_error_keeps_the_results_and_shows_in_the_footer() {
    let mut f = fixture_all();
    search(&mut f, "fin");
    found(&mut f.app, &["finished"]);
    let search = Search::of(&f.app).unwrap();
    f.app
        .search_ended(search, Err(Error::Transport("down".into())));
    assert_eq!(titles(&f.app), ["finished"]);
    assert!(f.app.chrome().status().is_some_and(|s| s.error));
}

#[test]
fn typing_restarts_the_wait() {
    let mut f = fixture();
    search(&mut f, "a");
    let first = f.app.search().at().unwrap();
    assert!(first > Instant::now() + SEARCH_DEBOUNCE / 2);
    assert_eq!(f.app.search_due(Instant::now()), None);
    std::thread::sleep(Duration::from_millis(2));
    type_text(&mut f.app, "b");
    assert!(f.app.search().at().unwrap() > first);
}

#[test]
fn clearing_cancels_what_is_pending_with_no_request() {
    let mut f = fixture();
    search(&mut f, "a");
    f.app.handle_key(key(KeyCode::Esc));
    assert_eq!(f.app.search().at(), None);

    search(&mut f, "a");
    f.app.handle_key(key(KeyCode::Backspace));
    assert_eq!(f.app.search().at(), None);
}

#[test]
fn several_keys_make_one_request() {
    let mut f = fixture();
    let (mut worker, requests, _responses) = fake_channels();
    search(&mut f, "dock");
    worker.poll(&mut f.app);
    assert!(searches(&requests).is_empty(), "the wait has not ended");

    f.app.make_search_due();
    worker.poll(&mut f.app);
    assert_eq!(searches(&requests), [Search::of(&f.app).unwrap()]);
    worker.poll(&mut f.app);
    assert_eq!(searches(&requests), []);
}

#[test]
fn a_late_answer_to_an_old_query_is_dropped_and_the_latest_one_sent() {
    let mut f = fixture();
    let (mut worker, requests, responses) = fake_channels();
    search(&mut f, "fin");
    f.app.make_search_due();
    worker.poll(&mut f.app);
    let old = searches(&requests).remove(0);
    assert!(worker.pending(), "the spinner covers it");

    type_text(&mut f.app, "al");
    f.app.make_search_due();
    worker.poll(&mut f.app);
    assert!(searches(&requests).is_empty(), "one at a time");

    let hits = vec![f.app.data().tasks()[0].clone()];
    responses
        .send(Response::Found(old, Box::new(Ok(hits))))
        .unwrap();
    worker.poll(&mut f.app);
    assert!(!f.app.searched(), "the answer to the old query is dropped");
    assert_eq!(searches(&requests), [Search::of(&f.app).unwrap()]);
}

#[test]
fn a_reload_runs_the_search_again_and_keeps_the_selection() {
    let mut f = fixture();
    let (mut worker, requests, responses) = fake_channels();
    search(&mut f, "e");
    f.app.handle_key(key(KeyCode::Enter));
    found(&mut f.app, &["someday", "next week"]);
    f.app.handle_key(key(KeyCode::Down));
    let selected = f.app.selected_task().map(|t| t.id);

    let tasks = f.app.data().tasks().to_vec();
    set_tasks(&mut f.app, tasks);
    worker.poll(&mut f.app);
    let search = searches(&requests).remove(0);
    // The ranking changed, and the selection stays on its task.
    let hits = ["next week", "someday"].map(|title| {
        let task = f.app.data().tasks().iter().find(|t| t.title == title);
        task.unwrap().clone()
    });
    responses
        .send(Response::Found(search, Box::new(Ok(hits.to_vec()))))
        .unwrap();
    worker.poll(&mut f.app);
    assert_eq!(f.app.selected_task().map(|t| t.id), selected);
    assert_eq!(titles(&f.app), ["next week", "someday"]);
}

#[test]
fn a_real_worker_finds_a_completed_task_and_its_subtasks() {
    let client = nudod();
    let project = client.inbox().unwrap();
    let add = |title: &str, parent| {
        client
            .add_task(&NewTask {
                stage: None,
                id: None,
                project_id: project.id,
                parent_id: parent,
                title: title.into(),
                notes_md: String::new(),
                due_date: None,
                due_time: None,
                labels: Vec::new(),
            })
            .unwrap()
    };
    let parent = add("renew the passport", None);
    let child = add("book an appointment", Some(parent.id));
    client.complete(child.id, None).unwrap();
    client.complete(parent.id, None).unwrap();

    let mut app = App::new(Some(project.id), day(TODAY), "test".into());
    let mut worker = PolledWorker::spawn(client);
    let wait = |worker: &mut PolledWorker, app: &mut App, done: &dyn Fn(&App) -> bool| {
        let deadline = Instant::now() + Duration::from_secs(5);
        while !done(app) && Instant::now() < deadline {
            worker.poll(app);
            std::thread::sleep(Duration::from_millis(5));
        }
    };

    worker.reload();
    wait(&mut worker, &mut app, &|app| !app.data().tasks().is_empty());

    app.handle_key(key(KeyCode::Char('s')));
    type_text(&mut app, "PASSPO");
    app.make_search_due();
    wait(&mut worker, &mut app, &|app| app.searched());
    assert_eq!(titles(&app), ["renew the passport"]);

    app.handle_key(key(KeyCode::Enter));
    app.handle_key(key(KeyCode::Right));
    wait(&mut worker, &mut app, &|app| {
        !app.subtasks(parent.id).is_empty()
    });
    let names: Vec<&str> = app
        .subtasks(parent.id)
        .iter()
        .map(|t| t.title.as_str())
        .collect();
    assert_eq!(names, ["book an appointment"]);
}

#[test]
fn a_search_due_behind_one_on_its_way_does_not_keep_the_loop_awake() {
    let mut f = fixture();
    let (mut worker, requests, responses) = fake_channels();
    search(&mut f, "fin");
    f.app.make_search_due();
    worker.poll(&mut f.app);
    let old = searches(&requests).remove(0);
    assert_eq!(worker.search_wait(&f.app, Instant::now()), None);

    type_text(&mut f.app, "al");
    f.app.make_search_due();
    worker.poll(&mut f.app);
    assert_eq!(
        worker.search_wait(&f.app, Instant::now()),
        None,
        "nothing can go out until the answer comes, and that wakes the loop"
    );

    responses
        .send(Response::Found(old, Box::new(Ok(Vec::new()))))
        .unwrap();
    worker.poll(&mut f.app);
    assert_eq!(searches(&requests).len(), 1);
    type_text(&mut f.app, "l");
    assert!(
        worker.search_wait(&f.app, Instant::now()).is_none(),
        "still one on its way"
    );
}

#[test]
fn a_search_waiting_for_typing_to_stop_sets_the_wake_up() {
    let mut f = fixture();
    let (worker, _requests, _responses) = fake_channels();
    search(&mut f, "fin");
    let wait = worker.search_wait(&f.app, Instant::now()).unwrap();
    assert!(wait > Duration::ZERO && wait <= SEARCH_DEBOUNCE);
}

#[test]
fn reordering_a_subtask_from_the_results_says_why_it_cannot() {
    let mut f = fixture();
    let parent = f.today;
    let sibling = task("another subtask", f.nudo, None, Some(parent));
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.push(sibling);
    set_tasks(&mut f.app, tasks);
    search(&mut f, "subtask");
    found(&mut f.app, &["a subtask", "another subtask"]);
    f.app.handle_key(key(KeyCode::Enter));
    assert_eq!(f.app.handle_key(key(KeyCode::Char('j'))), None);
    assert!(f.app.chrome().status().is_some_and(|s| s.error));
}

#[test]
fn subtasks_still_reorder_under_their_parent_in_the_detail() {
    let mut f = fixture();
    let parent = f.today;
    let sibling = task("another subtask", f.nudo, None, Some(parent));
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.push(sibling.clone());
    set_tasks(&mut f.app, tasks);
    search(&mut f, "due");
    found(&mut f.app, &["due today"]);
    f.app.handle_key(key(KeyCode::Enter));
    f.app.handle_key(key(KeyCode::Right));
    f.app.handle_key(key(KeyCode::Down));
    let moved = f.app.detail_subtask().unwrap().id;
    assert_eq!(f.app.handle_key(key(KeyCode::Char('j'))), None);
    let subtasks: Vec<TaskId> = f.app.subtasks(parent).iter().map(|t| t.id).collect();
    assert_eq!(subtasks.last(), Some(&moved), "it moves at once");
    assert_eq!(
        f.app.reorder_due(Instant::now() + REORDER_DEBOUNCE),
        Some(Effect::Reorder(
            moved,
            nudo_core::api::Anchor::After(sibling.id)
        ))
    );
}

#[test]
fn a_subtask_known_only_through_the_search_moves_at_once() {
    let mut f = fixture_all();
    let parent = old_done("old parent", f.nudo);
    let a = task("first step", f.nudo, None, Some(parent.id));
    let b = task("second step", f.nudo, None, Some(parent.id));
    search(&mut f, "old parent");
    found_tasks(&mut f.app, vec![parent.clone()]);
    f.app.handle_key(key(KeyCode::Enter));
    f.app.handle_key(key(KeyCode::Right));
    assert_eq!(f.app.subtasks_wanted(), Some(parent.id));
    f.app
        .subtasks_ended(parent.id, Ok(vec![a.clone(), b.clone()]));
    f.app.handle_key(key(KeyCode::Down));
    assert_eq!(f.app.detail_subtask().map(|t| t.id), Some(a.id));

    f.app.handle_key(key(KeyCode::Char('j')));
    let order =
        |app: &App| -> Vec<TaskId> { app.subtasks(parent.id).iter().map(|t| t.id).collect() };
    assert_eq!(order(&f.app), [b.id, a.id]);
    // The subtasks come again in the order of the server, and the move stays on top.
    f.app
        .subtasks_ended(parent.id, Ok(vec![a.clone(), b.clone()]));
    assert_eq!(order(&f.app), [b.id, a.id]);
    assert_eq!(
        f.app.reorder_due(Instant::now() + REORDER_DEBOUNCE),
        Some(Effect::Reorder(a.id, nudo_core::api::Anchor::After(b.id)))
    );
}

#[test]
fn a_task_open_from_the_results_cannot_be_reordered() {
    let mut f = fixture();
    search(&mut f, "e");
    found(&mut f.app, &["someday", "next week"]);
    f.app.handle_key(key(KeyCode::Enter));
    f.app.handle_key(key(KeyCode::Right));
    assert_eq!(f.app.focus(), Focus::Detail);
    assert_eq!(f.app.handle_key(key(KeyCode::Char('j'))), None);
    assert!(f.app.chrome().status().is_some_and(|s| s.error));
}

#[test]
fn a_reload_takes_out_a_result_that_is_gone() {
    let mut f = fixture();
    search(&mut f, "someday");
    found(&mut f.app, &["someday"]);
    let tasks = f.app.data().tasks().iter().filter(|t| t.title != "someday");
    let tasks: Vec<Task> = tasks.cloned().collect();
    set_tasks(&mut f.app, tasks);
    assert_eq!(titles(&f.app), Vec::<String>::new());
}

#[test]
fn a_reload_keeps_older_results_it_does_not_bring() {
    let mut f = fixture_all();
    let old = old_done("old report", f.nudo);
    search(&mut f, "report");
    found_tasks(&mut f.app, vec![old]);
    let tasks = f.app.data().tasks().to_vec();
    set_tasks(&mut f.app, tasks);
    assert_eq!(titles(&f.app), ["old report"]);
}

#[test]
fn a_filter_of_spaces_is_no_search() {
    let mut f = fixture();
    set_older(&mut f.app, older(250, &[(f.nudo, 240)]));
    f.app.handle_key(key(KeyCode::Char('c')));
    f.app.handle_key(key(KeyCode::Char('c')));
    assert_eq!(f.app.list().done(), CompletedFilter::All);
    search(&mut f, " ");
    f.app.handle_key(key(KeyCode::Enter));
    assert!(!f.app.hint_context().filtered, "nothing to clear");
    let header = render(&mut f.app, 80, 24);
    assert!(!header.contains("/ "), "{header}");
    assert_eq!(
        f.app.handle_key(key(KeyCode::Down)),
        Some(Effect::Reload),
        "older pages still load"
    );
}

#[test]
fn a_subtask_open_from_the_results_cannot_be_reordered() {
    let mut f = fixture();
    let sibling = task("another subtask", f.nudo, None, Some(f.today));
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.push(sibling);
    set_tasks(&mut f.app, tasks);
    search(&mut f, "subtask");
    found(&mut f.app, &["a subtask", "another subtask"]);
    f.app.handle_key(key(KeyCode::Enter));
    f.app.handle_key(key(KeyCode::Right));
    assert_eq!(f.app.focus(), Focus::Detail);
    assert_eq!(f.app.handle_key(key(KeyCode::Char('j'))), None);
    assert!(f.app.chrome().status().is_some_and(|s| s.error));
}

#[test]
fn a_result_newer_than_the_last_reload_shows() {
    let mut f = fixture();
    let new = task("docker compose", f.nudo, None, None);
    let mut done_elsewhere = task("docker image", f.nudo, None, None);
    done_elsewhere.completed_at = Some(Utc::now());
    search(&mut f, "docker");
    found_tasks(&mut f.app, vec![new, done_elsewhere]);
    assert_eq!(titles(&f.app), ["docker compose", "docker image"]);
}

#[test]
fn a_reload_that_brings_less_keeps_older_results() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('c')));
    f.app.handle_key(key(KeyCode::Char('c')));
    assert_eq!(f.app.list().done(), CompletedFilter::All);
    let old = old_done("old report", f.nudo);
    let id = old.id;
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.push(old);
    set_tasks(&mut f.app, tasks);
    search(&mut f, "report");
    f.app.handle_key(key(KeyCode::Enter));
    found(&mut f.app, &["old report"]);

    // The next reload brings it no longer, as when it falls off the pages loaded.
    let tasks = f.app.data().tasks().iter().filter(|t| t.id != id);
    let tasks: Vec<Task> = tasks.cloned().collect();
    set_tasks(&mut f.app, tasks);
    assert_eq!(titles(&f.app), ["old report"]);
}

#[test]
fn midnight_keeps_a_result_that_reloads_stop_bringing() {
    let mut f = fixture_all();
    let mut task = task("recent report", f.nudo, None, None);
    task.completed_at = Some(local_noon("2026-10-18"));
    let id = task.id;
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.push(task);
    set_tasks(&mut f.app, tasks);
    search(&mut f, "report");
    f.app.handle_key(key(KeyCode::Enter));
    found(&mut f.app, &["recent report"]);

    f.app.set_today(day("2026-10-20"));
    let tasks = f.app.data().tasks().iter().filter(|t| t.id != id);
    let tasks: Vec<Task> = tasks.cloned().collect();
    set_tasks(&mut f.app, tasks);
    assert_eq!(titles(&f.app), ["recent report"]);
}

#[test]
fn a_task_added_during_a_search_is_selected_when_the_search_finds_it() {
    let mut f = fixture();
    search(&mut f, "e");
    f.app.handle_key(key(KeyCode::Enter));
    found(&mut f.app, &["someday", "next week"]);
    f.app.handle_key(key(KeyCode::Down));

    let new = task("e task", f.nudo, None, None);
    let id = new.id;
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.push(new);
    set_tasks(&mut f.app, tasks);
    f.app.select_added(id);
    found(&mut f.app, &["someday", "next week", "e task"]);
    assert_eq!(f.app.selected_task().map(|t| t.id), Some(id));
}

/// A search for `docker c` in flight, and «docker compose» added before it answers.
fn written_before_the_first_answer() -> (Fixture, TaskId) {
    let mut f = fixture();
    search(&mut f, "e");
    f.app.handle_key(key(KeyCode::Enter));
    found(&mut f.app, &["someday", "next week"]);
    f.app.handle_key(key(KeyCode::Char('s')));
    type_text(&mut f.app, " c");
    f.app.search_sent();

    let new = task("e c task", f.nudo, None, None);
    let id = new.id;
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.push(new);
    set_tasks(&mut f.app, tasks);
    f.app.select_added(id);
    (f, id)
}

#[test]
fn a_task_written_before_the_first_answer_of_a_new_query_is_selected() {
    let (mut f, id) = written_before_the_first_answer();
    found(&mut f.app, &["someday", "next week", "e c task"]);
    assert_eq!(f.app.selected_task().map(|t| t.id), Some(id));
}

#[test]
fn a_new_query_without_the_written_task_selects_the_first_result() {
    let (mut f, id) = written_before_the_first_answer();
    found(&mut f.app, &["someday", "next week"]);
    assert_ne!(f.app.selected_task().map(|t| t.id), Some(id));
    assert_eq!(
        f.app.selected_task().map(|t| t.title.as_str()),
        Some("someday")
    );

    // It no longer waits: a later match is not a reason to jump.
    found(&mut f.app, &["someday", "next week", "e c task"]);
    assert_eq!(
        f.app.selected_task().map(|t| t.title.as_str()),
        Some("someday")
    );
}

#[test]
fn an_empty_view_says_no_task_matches_while_the_search_waits() {
    let mut f = fixture();
    set_tasks(&mut f.app, Vec::new());
    search(&mut f, "zzz");
    let shown = render(&mut f.app, 80, 24);
    assert!(shown.contains(&fl!("tui-empty-search")));
    assert!(!shown.contains(&fl!("tui-empty-list")));
}

#[test]
fn the_empty_search_message_is_centered_in_the_list() {
    let mut f = fixture();
    set_tasks(&mut f.app, Vec::new());
    search(&mut f, "zzz");
    let shown = render(&mut f.app, 80, 24);
    let message = fl!("tui-empty-search");
    let (row, line) = shown
        .lines()
        .enumerate()
        .find(|(_, line)| line.contains(&message))
        .expect("the message shows");
    // Vertically in the middle of the screen, and not against the list's left edge.
    assert!((9..=14).contains(&row), "row {row}");
    let at = line
        .chars()
        .take_while(|c| !message.starts_with(*c))
        .count();
    assert!(at > 3, "column {at}");
}

#[test]
fn a_task_the_search_does_not_find_leaves_the_selection_alone() {
    let mut f = fixture();
    search(&mut f, "e");
    f.app.handle_key(key(KeyCode::Enter));
    found(&mut f.app, &["someday", "next week"]);
    f.app.handle_key(key(KeyCode::Down));
    let selected = f.app.selected_task().map(|t| t.id);

    let new = task("other", f.nudo, None, None);
    let id = new.id;
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.push(new);
    set_tasks(&mut f.app, tasks);
    f.app.select_added(id);
    found(&mut f.app, &["someday", "next week"]);
    assert_eq!(f.app.selected_task().map(|t| t.id), selected);

    // It no longer waits: a later match is not a reason to jump.
    found(&mut f.app, &["someday", "next week", "other"]);
    assert_eq!(f.app.selected_task().map(|t| t.id), selected);
}

#[test]
fn a_key_takes_back_the_selection_from_a_task_on_its_way() {
    let mut f = fixture();
    search(&mut f, "e");
    f.app.handle_key(key(KeyCode::Enter));
    found(&mut f.app, &["someday", "next week"]);

    let new = task("e task", f.nudo, None, None);
    let id = new.id;
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.push(new);
    set_tasks(&mut f.app, tasks);
    f.app.select_added(id);
    f.app.handle_key(key(KeyCode::Down));
    let selected = f.app.selected_task().map(|t| t.id);
    found(&mut f.app, &["someday", "next week", "e task"]);
    assert_eq!(f.app.selected_task().map(|t| t.id), selected);
}

#[test]
fn subtasks_that_arrive_after_clearing_the_search_are_kept_and_asked_once() {
    let mut f = fixture();
    search(&mut f, "due");
    f.app.handle_key(key(KeyCode::Enter));
    found(&mut f.app, &["due today"]);
    f.app.handle_key(key(KeyCode::Right));
    assert_eq!(f.app.subtasks_wanted(), Some(f.today));

    f.app.handle_key(key(KeyCode::Left));
    f.app.handle_key(key(KeyCode::Esc));
    f.app.handle_key(key(KeyCode::Esc));
    assert_eq!(f.app.search().filter(), "");
    let mut sub = task("late step", f.nudo, None, Some(f.today));
    sub.completed_at = Some(local_noon("2026-10-01"));
    f.app.subtasks_ended(f.today, Ok(vec![sub]));
    assert!(
        f.app
            .subtasks(f.today)
            .iter()
            .any(|t| t.title == "late step")
    );
    assert_eq!(f.app.subtasks_wanted(), None, "it came once this reload");

    search(&mut f, "due");
    f.app.handle_key(key(KeyCode::Enter));
    found(&mut f.app, &["due today"]);
    f.app.handle_key(key(KeyCode::Right));
    assert_eq!(f.app.subtasks_wanted(), None);
}

#[test]
fn the_old_subtasks_of_an_open_task_are_fetched_once_per_reload() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    set_older(&mut f.app, older(0, &[]));
    assert_eq!(f.app.subtasks_wanted(), None, "nothing old is completed");

    set_older(&mut f.app, older(2, &[(f.nudo, 2)]));
    assert_eq!(f.app.subtasks_wanted(), Some(f.today));
    let mut sub = task("old step", f.nudo, None, Some(f.today));
    sub.completed_at = Some(local_noon("2026-10-01"));
    f.app.subtasks_ended(f.today, Ok(vec![sub]));
    assert_eq!(f.app.subtasks_wanted(), None);
    assert!(
        f.app
            .subtasks(f.today)
            .iter()
            .any(|t| t.title == "old step")
    );

    let tasks = f.app.data().tasks().to_vec();
    set_tasks(&mut f.app, tasks);
    assert_eq!(f.app.subtasks_wanted(), Some(f.today), "asked again");
}

#[test]
fn a_fetched_subtask_the_server_no_longer_has_does_not_stay() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    set_older(&mut f.app, older(1, &[(f.nudo, 1)]));
    let child = task("fetched step", f.nudo, None, Some(f.today));
    let mut old = task("old step", f.nudo, None, Some(f.today));
    old.completed_at = Some(local_noon("2026-10-01"));
    assert_eq!(f.app.subtasks_wanted(), Some(f.today));
    f.app.subtasks_ended(f.today, Ok(vec![child.clone(), old]));

    // Both are gone from the server and no old task is left to count.
    let tasks = f.app.data().tasks().to_vec();
    set_tasks(&mut f.app, tasks);
    set_older(&mut f.app, older(0, &[]));
    assert_eq!(f.app.subtasks_wanted(), Some(f.today));
    f.app.subtasks_ended(f.today, Ok(Vec::new()));
    let titles: Vec<String> = (f.app.subtasks(f.today).iter())
        .map(|t| t.title.clone())
        .collect();
    assert_eq!(titles, ["a subtask"]);
    assert!(f.app.task(child.id).is_none());
    assert_eq!(f.app.subtasks_wanted(), None);
}

#[test]
fn the_subtasks_of_a_subtask_are_fetched_too() {
    let mut f = fixture();
    set_older(&mut f.app, older(2, &[(f.nudo, 2)]));
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    f.app.handle_key(key(KeyCode::Down));
    f.app.handle_key(key(KeyCode::Right));
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.child));
    assert_eq!(f.app.subtasks_wanted(), Some(f.child));
}

#[test]
fn up_and_down_in_the_open_search_move_through_the_results() {
    let mut f = fixture();
    search(&mut f, "e");
    found(&mut f.app, &["someday", "next week"]);
    assert_eq!(selected_title(&f.app).as_deref(), Some("someday"));
    // The search box stays open with its text, and its cursor where it was.
    f.app.handle_key(key(KeyCode::Down));
    assert_eq!(selected_title(&f.app).as_deref(), Some("next week"));
    f.app.handle_key(key(KeyCode::Up));
    assert_eq!(selected_title(&f.app).as_deref(), Some("someday"));
    match f.app.modal() {
        Modal::Input(input) => {
            assert_eq!(input.kind, InputKind::Search);
            assert_eq!((input.field.text(), input.field.cursor()), ("e", 1));
        }
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn the_search_is_typed_in_the_header_with_a_faint_word_while_empty() {
    let mut f = fixture();
    f.press(KeyCode::Char('s'));
    let mut terminal = Terminal::new(TestBackend::new(100, 20)).unwrap();
    draw(&mut terminal, &mut f.app);
    let screen = render(&mut f.app, 100, 20);
    let header = screen.lines().next().unwrap();
    assert!(
        header.contains(&format!("/{}", fl!("tui-hint-search"))),
        "{screen}"
    );
    // The cursor waits right after the slash, in the header.
    let at = header.find('/').unwrap();
    let cursor = terminal.get_cursor_position().unwrap();
    assert_eq!(
        (cursor.x, cursor.y),
        (u16::try_from(header[..at].chars().count() + 1).unwrap(), 0)
    );
    type_text(&mut f.app, "late");
    let screen = render(&mut f.app, 100, 20);
    let header = screen.lines().next().unwrap();
    assert!(header.contains("/late"), "{screen}");
    assert!(!header.contains(&fl!("tui-hint-search")), "{screen}");
    // The footer has no input: it tells the keys of the search, not those of the list,
    // which all type into it.
    let footer: Vec<&str> = screen.lines().skip_while(|l| !l.starts_with('▄')).collect();
    assert!(footer.len() > 1, "{screen}");
    let footer = footer.concat();
    assert!(!footer.contains("late"), "{screen}");
    assert!(
        footer.contains("enter keep") && footer.contains("results"),
        "{screen}"
    );
    assert!(!footer.contains("? help"), "{screen}");
    // Once it is left, the list's hints are back.
    f.app.handle_key(key(KeyCode::Enter));
    let screen = render(&mut f.app, 100, 20);
    assert!(screen.contains("? help"), "{screen}");
}

#[test]
fn a_click_leaves_the_search_input_keeping_the_search_and_then_acts() {
    let mut f = fixture();
    let s = render(&mut f.app, 100, 20);
    let at = spot(&s, "next week");
    f.press(KeyCode::Char('s'));
    type_text(&mut f.app, "e");
    found(&mut f.app, &["someday", "next week"]);
    assert!(crate::tui::runtime::event_loop::wants_mouse(&f.app));
    let s = render(&mut f.app, 100, 20);
    let at_hit = spot(&s, "next week");
    assert_ne!(at, at_hit);
    click(&mut f.app, at_hit);
    assert_eq!(*f.app.modal(), Modal::None);
    assert_eq!(f.app.search().filter(), "e");
    assert_eq!(selected_title(&f.app).as_deref(), Some("next week"));
}

#[test]
fn the_wheel_scrolls_the_list_under_the_search_input() {
    let mut f = Fixture::standard().with_size(100, 12).build();
    f.press(KeyCode::Char('s'));
    let s = render(&mut f.app, 100, 12);
    let at = spot(&s, "Overdue");
    for _ in 0..3 {
        f.app
            .handle_mouse(mouse(MouseEventKind::ScrollDown, at), Instant::now());
    }
    assert!(f.app.scroll().list > 0);
    assert!(matches!(f.app.modal(), Modal::Input(i) if i.kind == InputKind::Search));
}

#[test]
fn the_header_s_search_reopens_the_input_and_its_cross_clears_it() {
    use crate::tui::app::frame_map::HeaderButton;

    let mut f = fixture();
    searched_for(&mut f, "late");
    found(&mut f.app, &["late one"]);
    render(&mut f.app, 100, 20);
    let button = |app: &App, which: HeaderButton| {
        let (area, _) = app
            .frame_map()
            .header
            .iter()
            .find(|(area, b)| *b == which && area.y == 0)
            .unwrap_or_else(|| panic!("no {which:?}"));
        (area.x, area.y)
    };
    let search = button(&f.app, HeaderButton::Search);
    assert_eq!(click(&mut f.app, search), None);
    assert!(matches!(f.app.modal(), Modal::Input(i) if i.field.text() == "late"));
    f.press(KeyCode::Enter);
    render(&mut f.app, 100, 20);
    let clear = button(&f.app, HeaderButton::ClearSearch);
    assert_eq!(click(&mut f.app, clear), None);
    assert_eq!(f.app.search().filter(), "");
    assert!(!f.app.search_active());
}

/// The `✕` clears the search as `esc` does: the task the search had selected stays
/// selected, rather than the first one.
#[test]
fn the_search_s_cross_keeps_the_selection_as_esc_does() {
    use crate::tui::app::frame_map::HeaderButton;

    for by_click in [false, true] {
        let mut f = fixture();
        searched_for(&mut f, "next");
        found(&mut f.app, &["next week"]);
        assert_eq!(selected_title(&f.app).as_deref(), Some("next week"));
        render(&mut f.app, 100, 20);
        if by_click {
            let (area, _) = *(f.app.frame_map().header.iter())
                .find(|(_, b)| *b == HeaderButton::ClearSearch)
                .expect("the cross is drawn");
            assert_eq!(click(&mut f.app, (area.x, area.y)), None);
        } else {
            f.press(KeyCode::Esc);
        }
        assert_eq!(f.app.search().filter(), "", "by click: {by_click}");
        assert_eq!(
            selected_title(&f.app).as_deref(),
            Some("next week"),
            "by click: {by_click}"
        );
    }
}
