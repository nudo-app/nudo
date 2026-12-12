//! A subtask the list does not show, opened in the detail alone from its parent's.

use super::*;

/// The fixture with "due today" open and an old completed subtask, "old step", that only
/// its subtasks fetched, highlighted. Returns the subtask's id.
fn with_old_step(f: &mut Fixture) -> TaskId {
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    set_older(&mut f.app, older(1, &[(f.nudo, 1)]));
    let mut step = task("old step", f.nudo, None, Some(f.today));
    step.completed_at = Some(local_noon("2026-01-10"));
    let id = step.id;
    f.app.subtasks_ended(f.today, Ok(vec![step]));
    f.app.highlight_subtask(Some(id));
    id
}

#[test]
fn right_on_a_subtask_only_its_parent_fetched_opens_it_alone() {
    let mut f = fixture();
    let step = with_old_step(&mut f);
    f.app.handle_key(key(KeyCode::Right));
    assert_eq!(f.app.open_task().map(|t| t.id), Some(step));
    assert_eq!(f.app.selected_task().map(|t| t.id), Some(f.today));
    assert!(f.app.chrome().status().is_none());
}

#[test]
fn after_a_reload_the_subtask_opened_alone_is_fetched_again_and_goes_when_gone() {
    let mut f = fixture();
    let step = with_old_step(&mut f);
    f.app.handle_key(key(KeyCode::Right));
    let tasks = f.app.data().tasks().to_vec();
    set_tasks(&mut f.app, tasks);
    assert_eq!(f.app.open_task().map(|t| t.id), Some(step));
    // Its parent's subtasks bring what was written to it.
    assert_eq!(f.app.subtasks_wanted(), Some(f.today));
    let mut renamed = f.app.open_task().unwrap().clone();
    renamed.title = "old step, renamed".into();
    f.app.subtasks_ended(f.today, Ok(vec![renamed]));
    assert_eq!(
        f.app.open_task().map(|t| t.title.as_str()),
        Some("old step, renamed")
    );

    let tasks = f.app.data().tasks().to_vec();
    set_tasks(&mut f.app, tasks);
    f.app.subtasks_ended(f.today, Ok(vec![]));
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.today));
}

#[test]
fn a_subtask_opened_alone_that_the_list_comes_to_show_is_selected() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('1')));
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.iter_mut().find(|t| t.id == f.child).unwrap().due_date = Some(day("2026-10-24"));
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    f.app.handle_key(key(KeyCode::Down));
    f.app.handle_key(key(KeyCode::Right));
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.child));

    let mut tasks = f.app.data().tasks().to_vec();
    tasks.iter_mut().find(|t| t.id == f.child).unwrap().due_date = Some(day("2026-10-19"));
    set_tasks(&mut f.app, tasks);
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.child));
    assert_eq!(f.app.selected_task().map(|t| t.id), Some(f.child));
}

#[test]
fn once_the_keys_go_to_the_list_the_detail_follows_the_selection_again() {
    let mut f = fixture();
    let step = with_old_step(&mut f);
    f.app.handle_key(key(KeyCode::Right));
    assert_eq!(f.app.open_task().map(|t| t.id), Some(step));
    f.focus(Focus::List);
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.today));
}

#[test]
fn a_task_opened_alone_that_is_no_relative_of_the_selection_is_kept() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    let other = f
        .app
        .data()
        .tasks()
        .iter()
        .find(|t| t.title == "other today");
    let other = other.unwrap().id;
    f.app.open_unlisted(other);
    let tasks = f.app.data().tasks().to_vec();
    set_tasks(&mut f.app, tasks);
    assert_eq!(f.app.open_task().map(|t| t.id), Some(other));
    assert_eq!(f.app.selected_task().map(|t| t.id), Some(f.today));
}
