use std::time::{Duration, Instant};

use nudo_core::api::Anchor;
use nudo_core::model::StageId;

use super::*;
use crate::error::Error;
use crate::tui::app::REORDER_DEBOUNCE;
use crate::tui::runtime::write;

fn press(app: &mut App, c: char) -> Option<Effect> {
    app.handle_key(key(KeyCode::Char(c)))
}

/// The write the presses so far end in, once the keys have stopped for long enough.
fn saved(app: &mut App) -> Option<Effect> {
    app.reorder_due(Instant::now() + REORDER_DEBOUNCE)
}

/// The titles of these tasks, as the list shows them.
fn order(app: &App, ids: &[TaskId]) -> Vec<String> {
    let shown: Vec<String> = ids
        .iter()
        .map(|id| app.task(*id).unwrap().title.clone())
        .collect();
    titles(app)
        .into_iter()
        .filter(|title| shown.contains(&title.trim().to_string()))
        .collect()
}

fn message(app: &App) -> Option<(&str, bool)> {
    app.chrome().status().map(|s| (s.text.as_str(), s.error))
}

/// Three tasks without a date in the starting project, and the rest of the fixture.
fn three() -> (Fixture, [TaskId; 3]) {
    let mut f = fixture();
    let mut tasks = f.app.data().tasks().to_vec();
    let extra: Vec<Task> = ["one", "two", "three"]
        .into_iter()
        .map(|t| task(t, f.nudo, None, None))
        .collect();
    let ids = [extra[0].id, extra[1].id, extra[2].id];
    tasks.extend(extra);
    set_tasks(&mut f.app, tasks);
    (f, ids)
}

#[test]
fn j_and_k_move_a_task_next_to_its_neighbour_in_the_section() {
    let (mut f, [one, two, three]) = three();
    select(&mut f.app, two);
    // No date lists them against their position: three, two, one.
    assert_eq!(press(&mut f.app, 'j'), None);
    assert_eq!(order(&f.app, &[one, two, three]), ["three", "one", "two"]);
    assert_eq!(
        saved(&mut f.app),
        Some(Effect::Reorder(two, Anchor::Before(one)))
    );
    assert_eq!(press(&mut f.app, 'k'), None);
    assert_eq!(order(&f.app, &[one, two, three]), ["three", "two", "one"]);
    assert_eq!(
        saved(&mut f.app),
        Some(Effect::Reorder(two, Anchor::After(one)))
    );
}

#[test]
fn presses_close_together_end_in_one_write_with_the_last_place() {
    let (mut f, [one, two, three]) = three();
    let someday = f
        .app
        .data()
        .tasks()
        .iter()
        .find(|t| t.title == "someday")
        .unwrap()
        .id;
    select(&mut f.app, two);
    press(&mut f.app, 'j');
    press(&mut f.app, 'j');
    assert_eq!(
        order(&f.app, &[one, two, three, someday]),
        ["three", "one", "someday", "two"]
    );
    assert_eq!(f.app.selected_task().map(|t| t.id), Some(two));
    assert_eq!(
        f.app.reorder_due(Instant::now()),
        None,
        "the keys may go on"
    );
    let wait = f.app.reorder_wait(Instant::now()).unwrap();
    assert!(wait > Duration::ZERO && wait <= REORDER_DEBOUNCE);
    assert_eq!(
        saved(&mut f.app),
        Some(Effect::Reorder(two, Anchor::Before(someday)))
    );
    assert_eq!(saved(&mut f.app), None, "a single write");
    assert!(!f.app.reorder_pending());
}

#[test]
fn a_press_after_the_write_starts_from_the_place_it_saved() {
    let (mut f, [one, two, _]) = three();
    // A completed sibling counts on the server too.
    let done = f
        .app
        .data()
        .tasks()
        .iter()
        .find(|t| t.title == "finished")
        .unwrap()
        .id;
    select(&mut f.app, two);
    press(&mut f.app, 'j');
    saved(&mut f.app).unwrap();
    assert_eq!(
        f.app.take_reorder_sent(),
        Some((two, Some(Anchor::After(one))))
    );
    press(&mut f.app, 'j');
    saved(&mut f.app).unwrap();
    assert_eq!(
        f.app.take_reorder_sent(),
        Some((two, Some(Anchor::After(done))))
    );
}

#[test]
fn a_press_on_another_task_saves_the_move_before_it_at_once() {
    let (mut f, [one, two, three]) = three();
    select(&mut f.app, two);
    press(&mut f.app, 'j');
    select(&mut f.app, three);
    press(&mut f.app, 'j');
    assert_eq!(
        f.app.reorder_due(Instant::now()),
        Some(Effect::Reorder(two, Anchor::Before(one)))
    );
    assert_eq!(f.app.reorder_due(Instant::now()), None);
    assert_eq!(
        saved(&mut f.app),
        Some(Effect::Reorder(three, Anchor::Before(one)))
    );
}

#[test]
fn a_failed_write_puts_the_task_back_and_drops_the_moves_on_top_of_it() {
    let (mut f, [one, two, three]) = three();
    select(&mut f.app, two);
    press(&mut f.app, 'j');
    let effect = saved(&mut f.app).unwrap();
    let pending = write::begin(&mut f.app, &effect);
    // One more press while the write is on its way.
    press(&mut f.app, 'j');
    assert!(f.app.reorder_pending());

    let after = write::finish(&mut f.app, &pending, Err(Error::Invalid("no".into())), true);
    assert!(after.is_none());
    assert_eq!(order(&f.app, &[one, two, three]), ["three", "two", "one"]);
    assert!(!f.app.reorder_pending());
    let status = f.app.chrome().status().unwrap();
    assert!(status.error);
    assert_eq!(status.text, "no");
    assert_eq!(f.app.selected_task().map(|t| t.id), Some(two));
}

#[test]
fn a_write_without_an_answer_leaves_the_task_for_the_reload() {
    let (mut f, [one, two, three]) = three();
    select(&mut f.app, two);
    press(&mut f.app, 'j');
    let effect = saved(&mut f.app).unwrap();
    let pending = write::begin(&mut f.app, &effect);
    let late = Error::Transport("timeout".into());
    assert!(write::finish(&mut f.app, &pending, Err(late), true).is_none());
    assert_eq!(order(&f.app, &[one, two, three]), ["three", "one", "two"]);
}

#[test]
fn a_reload_keeps_a_move_that_is_not_saved_yet() {
    let (mut f, [one, two, three]) = three();
    let server = f.app.data().tasks().to_vec();
    select(&mut f.app, two);
    press(&mut f.app, 'j');
    set_tasks(&mut f.app, server.clone());
    assert_eq!(order(&f.app, &[one, two, three]), ["three", "one", "two"]);
    assert_eq!(
        saved(&mut f.app),
        Some(Effect::Reorder(two, Anchor::Before(one)))
    );

    // Unless the server has dropped the task it went next to.
    press(&mut f.app, 'k');
    set_tasks(
        &mut f.app,
        server.into_iter().filter(|t| t.id != one).collect(),
    );
    assert!(!f.app.reorder_pending());
    assert_eq!(order(&f.app, &[two, three]), ["three", "two"]);
}

#[test]
fn leaving_the_view_saves_the_move_at_once() {
    let (mut f, [one, two, _]) = three();
    select(&mut f.app, two);
    press(&mut f.app, 'j');
    press(&mut f.app, '1');
    assert_eq!(
        f.app.reorder_due(Instant::now()),
        Some(Effect::Reorder(two, Anchor::Before(one)))
    );
}

#[test]
fn nothing_moves_past_the_edges_of_a_section() {
    let (mut f, [one, _, three]) = three();
    select(&mut f.app, three);
    press(&mut f.app, 'k');
    assert!(!f.app.reorder_pending());
    select(&mut f.app, one);
    // "someday" comes after them in the section, so the last one still has a neighbour.
    press(&mut f.app, 'j');
    assert!(saved(&mut f.app).is_some());
    assert_eq!(message(&f.app), None);
    // The only task of its section has no neighbour either.
    select(&mut f.app, f.today);
    press(&mut f.app, 'k');
    press(&mut f.app, 'j');
    assert!(!f.app.reorder_pending());
    assert_eq!(message(&f.app), None);
}

#[test]
fn the_neighbour_is_a_task_not_a_subtask() {
    let mut f = fixture();
    let other = task("today two", f.nudo, Some(TODAY), None);
    let other_id = other.id;
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.push(other);
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, f.today);
    press(&mut f.app, 'j');
    assert_eq!(
        saved(&mut f.app),
        Some(Effect::Reorder(f.today, Anchor::After(other_id)))
    );
    // Its subtask goes along with it.
    assert_eq!(
        order(&f.app, &[f.today, f.child, other_id]),
        ["today two", "due today", "  a subtask"]
    );
    press(&mut f.app, 'k');
    assert_eq!(
        saved(&mut f.app),
        Some(Effect::Reorder(f.today, Anchor::Before(other_id)))
    );
}

#[test]
fn a_highlighted_subtask_moves_among_its_siblings() {
    let mut f = fixture();
    let second = task("second subtask", f.nudo, None, Some(f.today));
    let second_id = second.id;
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.push(second);
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    assert_eq!(f.app.focus(), Focus::Detail);
    f.app.handle_key(key(KeyCode::Down));
    assert_eq!(f.app.detail_subtask().map(|t| t.id), Some(f.child));

    press(&mut f.app, 'k');
    assert!(!f.app.reorder_pending());
    press(&mut f.app, 'j');
    let subtasks: Vec<TaskId> = f.app.subtasks(f.today).iter().map(|t| t.id).collect();
    assert_eq!(subtasks, [second_id, f.child]);
    // The highlight follows it.
    assert_eq!(f.app.detail_subtask().map(|t| t.id), Some(f.child));
    assert_eq!(
        saved(&mut f.app),
        Some(Effect::Reorder(f.child, Anchor::After(second_id)))
    );
}

#[test]
fn closing_the_task_saves_the_move_of_its_subtask_at_once() {
    let mut f = fixture();
    let second = task("second subtask", f.nudo, None, Some(f.today));
    let second_id = second.id;
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.push(second);
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    f.app.handle_key(key(KeyCode::Down));
    press(&mut f.app, 'j');
    f.app.handle_key(key(KeyCode::Esc));
    assert!(!f.app.detail_open());
    assert_eq!(
        f.app.reorder_due(Instant::now()),
        Some(Effect::Reorder(f.child, Anchor::After(second_id)))
    );
}

#[test]
fn subtasks_move_in_views_that_mix_projects() {
    let mut f = fixture();
    let second = task("second subtask", f.nudo, None, Some(f.today));
    let second_id = second.id;
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.push(second);
    set_tasks(&mut f.app, tasks);
    press(&mut f.app, '3');
    assert_eq!(f.app.list().view(), View::All);
    select(&mut f.app, f.child);
    press(&mut f.app, 'j');
    assert_eq!(
        saved(&mut f.app),
        Some(Effect::Reorder(f.child, Anchor::After(second_id)))
    );
}

#[test]
fn overdue_and_upcoming_do_not_move_and_say_why() {
    let mut f = fixture();
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.push(task("late two", f.nudo, Some("2026-10-14"), None));
    tasks.push(task("next month", f.nudo, Some("2026-11-24"), None));
    set_tasks(&mut f.app, tasks);

    select(&mut f.app, f.late);
    press(&mut f.app, 'j');
    assert!(!f.app.reorder_pending());
    let (text, error) = message(&f.app).unwrap();
    assert!(text.contains("Overdue"), "{text}");
    assert!(error);

    // `K` clears the message of `J` before it says its own.
    select(&mut f.app, f.later);
    assert_eq!(press(&mut f.app, 'k'), None);
    assert!(message(&f.app).unwrap().0.contains("Upcoming"));
}

#[test]
fn the_stage_sections_of_the_factory_do_not_move_and_say_why() {
    let mut f = fixture();
    let mut tasks = f.app.data().tasks().to_vec();
    for id in [f.late, f.later] {
        tasks.iter_mut().find(|t| t.id == id).unwrap().stage = Some(StageId::IN_PROGRESS);
    }
    set_tasks(&mut f.app, tasks);
    press(&mut f.app, 'f');
    select(&mut f.app, f.late);
    assert_eq!(press(&mut f.app, 'j'), None);
    assert!(!f.app.reorder_pending());
    let (text, error) = message(&f.app).unwrap();
    assert!(text.contains("entered"), "{text}");
    assert!(error);

    select(&mut f.app, f.later);
    assert_eq!(press(&mut f.app, 'k'), None);
    assert!(!f.app.reorder_pending());
    assert!(message(&f.app).unwrap().0.contains("entered"));
}

#[test]
fn global_views_do_not_reorder_tasks_and_say_why() {
    let mut f = fixture();
    for view in ['1', '2', '3'] {
        press(&mut f.app, view);
        let id = f.app.rows().iter().find_map(|r| match r {
            Row::Task { id, depth: 0, .. } => Some(*id),
            _ => None,
        });
        select(&mut f.app, id.unwrap());
        assert_eq!(press(&mut f.app, 'j'), None);
        let (text, error) = message(&f.app).unwrap();
        assert!(text.contains("within a project"), "{text}");
        assert!(error);
    }
}

#[test]
fn completed_tasks_do_not_move() {
    let mut f = fixture_with_recent_work();
    let done = f
        .app
        .data()
        .tasks()
        .iter()
        .find(|t| t.title == "done here today")
        .unwrap()
        .id;
    select(&mut f.app, done);
    assert_eq!(press(&mut f.app, 'j'), None);
    assert!(message(&f.app).unwrap().0.contains("Completed"));
}

#[test]
fn the_keys_are_in_the_help() {
    assert!(crate::tui::shared::keymap::help_rows().any(|(keys, _)| keys == "j / k"));
}

#[test]
fn reordering_over_a_server_moves_the_task_and_keeps_it_selected() {
    use nudo_core::model::NewTask;

    use crate::client::tests::nudod;

    let client = nudod();
    let project = client
        .init(&nudo_core::api::ResolveRequest {
            identity: nudo_core::project::ProjectIdentity {
                aliases: Vec::new(),
                key: "/tmp/reorder".into(),
                name: "reorder".into(),
                kind: ProjectKind::Dir,
                root: "/tmp/reorder".into(),
            },
            machine: "laptop".into(),
            create: true,
        })
        .unwrap()
        .project;
    let ids: Vec<TaskId> = ["a", "b", "c"]
        .into_iter()
        .map(|title| {
            client
                .add_task(&NewTask {
                    project_id: project.id,
                    title: title.into(),
                    ..Default::default()
                })
                .unwrap()
                .id
        })
        .collect();

    let mut app = App::new(Some(project.id), day(TODAY), "test".into());
    crate::tui::load(&client, &mut app).unwrap();
    assert_eq!(titles(&app), ["c", "b", "a"]);
    select(&mut app, ids[2]);
    assert_eq!(press(&mut app, 'j'), None);
    assert_eq!(titles(&app), ["b", "c", "a"], "at once");
    let effect = saved(&mut app).unwrap();
    crate::tui::apply(&client, &mut app, effect, |_, _| Ok(None));
    assert_eq!(titles(&app), ["b", "c", "a"]);
    assert_eq!(app.selected_task().map(|t| t.id), Some(ids[2]));
}
