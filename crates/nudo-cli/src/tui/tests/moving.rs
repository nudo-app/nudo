use super::*;
use crate::tui::runtime::effect::Loaded;

fn open_move(app: &mut App, id: TaskId) {
    select(app, id);
    assert_eq!(app.handle_key(key(KeyCode::Char('m'))), None);
}

fn targets(app: &App) -> Vec<String> {
    match app.modal() {
        Modal::Pick(picker) => picker.matches().into_iter().map(|(_, name)| name).collect(),
        modal => panic!("not choosing a project: {modal:?}"),
    }
}

const HAS_SUBTASKS: &str = "Has subtasks, so it cannot go under another task";

fn note(app: &App) -> Option<String> {
    match app.modal() {
        Modal::Pick(picker) => picker.note().map(str::to_string),
        modal => panic!("not choosing a project: {modal:?}"),
    }
}

#[test]
fn m_offers_the_parents_and_then_the_other_projects_in_sidebar_order() {
    let mut f = fixture();
    open_move(&mut f.app, f.late);
    assert_eq!(
        targets(&f.app),
        [
            "Under: due today",
            "Under: next week",
            "Under: someday",
            "Project: Inbox",
            "Project: other"
        ]
    );
    assert_eq!(f.app.handle_key(key(KeyCode::Esc)), None);
    assert_eq!(*f.app.modal(), Modal::None);
}

#[test]
fn enter_moves_the_task_to_the_chosen_project() {
    let mut f = fixture();
    open_move(&mut f.app, f.late);
    f.app.handle_key(key(KeyCode::End));
    assert_eq!(
        f.app.handle_key(key(KeyCode::Enter)),
        Some(Effect::move_to(&f.app, f.late, f.other))
    );
    assert_eq!(*f.app.modal(), Modal::None);
}

#[test]
fn j_and_k_are_typed_into_the_filter() {
    let mut f = fixture();
    open_move(&mut f.app, f.late);
    f.app.handle_key(key(KeyCode::Char('j')));
    f.app.handle_key(key(KeyCode::Char('k')));
    assert_eq!(targets(&f.app), Vec::<String>::new());
    assert_eq!(f.app.handle_key(key(KeyCode::Enter)), None);
    f.app.handle_key(key(KeyCode::Backspace));
    f.app.handle_key(key(KeyCode::Backspace));
    for c in "ther".chars() {
        f.app.handle_key(key(KeyCode::Char(c)));
    }
    assert_eq!(targets(&f.app), ["Project: other"]);
    assert_eq!(
        f.app.handle_key(key(KeyCode::Enter)),
        Some(Effect::move_to(&f.app, f.late, f.other))
    );
}

#[test]
fn the_arrows_stop_at_both_ends_of_the_destinations() {
    let mut f = fixture();
    open_move(&mut f.app, f.late);
    f.app.handle_key(key(KeyCode::Up));
    f.app.handle_key(key(KeyCode::Tab));
    assert_eq!(
        f.app.handle_key(key(KeyCode::Enter)),
        Some(Effect::reparent(&f.app, f.late, Some(f.today)))
    );

    open_move(&mut f.app, f.late);
    f.app.handle_key(key(KeyCode::End));
    f.app.handle_key(key(KeyCode::Down));
    assert_eq!(
        f.app.handle_key(key(KeyCode::Enter)),
        Some(Effect::move_to(&f.app, f.late, f.other))
    );
}

#[test]
fn a_subtask_offers_no_parent_and_the_other_parents_but_no_project() {
    let mut f = fixture();
    open_move(&mut f.app, f.child);
    assert_eq!(
        targets(&f.app),
        [
            "No parent task",
            "Under: late one",
            "Under: next week",
            "Under: someday"
        ]
    );
}

#[test]
fn a_subtask_goes_to_the_top_level_or_under_another_task() {
    let mut f = fixture();
    open_move(&mut f.app, f.child);
    assert_eq!(
        f.app.handle_key(key(KeyCode::Enter)),
        Some(Effect::reparent(&f.app, f.child, None))
    );
    open_move(&mut f.app, f.child);
    f.app.handle_key(key(KeyCode::Down));
    assert_eq!(
        f.app.handle_key(key(KeyCode::Enter)),
        Some(Effect::reparent(&f.app, f.child, Some(f.late)))
    );
}

#[test]
fn m_in_the_open_task_acts_on_the_highlighted_subtask() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    f.app.handle_key(key(KeyCode::Down));
    assert_eq!(f.app.detail_subtask().map(|t| t.id), Some(f.child));
    f.app.handle_key(key(KeyCode::Char('m')));
    assert_eq!(targets(&f.app)[0], "No parent task");
    assert_eq!(
        f.app.handle_key(key(KeyCode::Enter)),
        Some(Effect::reparent(&f.app, f.child, None))
    );
}

#[test]
fn a_parent_renamed_or_gone_while_the_popup_is_open_shows_as_it_is() {
    let mut f = fixture();
    open_move(&mut f.app, f.late);
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.iter_mut().find(|t| t.id == f.today).unwrap().title = "renamed".into();
    tasks.retain(|t| t.title != "someday");
    Loaded::of(f.app.data().projects().to_vec(), tasks).apply(&mut f.app);
    assert_eq!(targets(&f.app)[0], "Under: renamed");
    assert_eq!(targets(&f.app)[1], "Under: next week");
    // The task that went is named by its short id.
    assert!(
        targets(&f.app)
            .iter()
            .any(|t| t.starts_with("Under: ") && t.len() == 7 + 6),
        "{:?}",
        targets(&f.app)
    );
}

#[test]
fn unfolding_the_subtasks_of_a_parent_only_changes_a_folded_one() {
    let mut f = fixture();
    f.app.toggle_subtasks(f.today);
    assert!(f.app.list().folded().contains(&f.today));
    f.app.unfold_subtasks(f.today);
    assert!(f.app.list().folded().is_empty());
    // Nothing folded: nothing changes.
    f.app.unfold_subtasks(f.today);
    assert!(f.app.list().folded().is_empty());
}

#[test]
fn a_task_with_subtasks_offers_only_projects() {
    let mut f = fixture();
    open_move(&mut f.app, f.today);
    assert_eq!(targets(&f.app), ["Project: Inbox", "Project: other"]);
    assert_eq!(note(&f.app), Some(HAS_SUBTASKS.to_string()));
}

#[test]
fn a_task_without_subtasks_has_no_note() {
    let mut f = fixture();
    open_move(&mut f.app, f.late);
    assert_eq!(note(&f.app), None);
}

#[test]
fn a_completed_subtask_still_keeps_its_parent_from_going_under_a_task() {
    let mut f = fixture();
    let inbox = project("Inbox", ProjectKind::Inbox);
    let other = project("other", ProjectKind::Dir);
    let parent = task("parent", other.project.id, None, None);
    let mut child = task("done child", other.project.id, None, Some(parent.id));
    child.completed_at = Some(local_noon("2026-10-01"));
    let sibling = task("sibling", other.project.id, None, None);
    let id = parent.id;
    Loaded::of(vec![inbox, other], vec![parent, child, sibling]).apply(&mut f.app);
    f.app.open_view(View::All);
    open_move(&mut f.app, id);
    assert_eq!(targets(&f.app), ["Project: Inbox"]);
    assert_eq!(note(&f.app), Some(HAS_SUBTASKS.to_string()));
}

#[test]
fn the_typed_filter_keeps_the_groups_together() {
    let mut f = fixture();
    open_move(&mut f.app, f.late);
    // Every row has an `o`; the order is by group first, as with nothing typed.
    f.app.handle_key(key(KeyCode::Char('o')));
    assert_eq!(
        targets(&f.app),
        [
            "Under: someday",
            "Under: due today",
            "Project: other",
            "Project: Inbox"
        ]
    );
    // The prefix is part of what is matched.
    f.app.handle_key(key(KeyCode::Backspace));
    for c in "roj".chars() {
        f.app.handle_key(key(KeyCode::Char(c)));
    }
    assert_eq!(targets(&f.app), ["Project: Inbox", "Project: other"]);
}

#[test]
fn a_task_with_nowhere_to_go_says_so() {
    let mut f = fixture();
    let inbox = project("Inbox", ProjectKind::Inbox);
    let alone = task("alone", inbox.project.id, None, None);
    let id = alone.id;
    Loaded::of(vec![inbox], vec![alone]).apply(&mut f.app);
    f.app.open_view(View::All);
    select(&mut f.app, id);
    assert_eq!(f.app.handle_key(key(KeyCode::Char('m'))), None);
    assert_eq!(*f.app.modal(), Modal::None);
    let status = f.app.chrome().status().unwrap();
    assert!(status.error);
    assert_eq!(status.text, "There is nowhere to move it to");
}

#[test]
fn a_section_header_and_the_sidebar_have_nothing_to_move() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Home));
    f.app.handle_key(key(KeyCode::Char('m')));
    assert_eq!(*f.app.modal(), Modal::None);

    select(&mut f.app, f.late);
    f.app.handle_key(key(KeyCode::Left));
    assert_eq!(f.app.focus(), Focus::Sidebar);
    f.app.handle_key(key(KeyCode::Char('m')));
    assert_eq!(*f.app.modal(), Modal::None);
}

#[test]
fn the_open_task_moves_too() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    assert_eq!(f.app.focus(), Focus::Detail);
    f.app.handle_key(key(KeyCode::Char('m')));
    assert_eq!(targets(&f.app), ["Project: Inbox", "Project: other"]);
}

#[test]
fn the_popup_shows_the_task_and_the_selected_project_in_a_short_window() {
    let mut f = fixture();
    let many: Vec<_> = (0..20)
        .map(|i| project(&format!("project {i:02}"), ProjectKind::Dir))
        .collect();
    edit_projects(&mut f.app, |projects| projects.extend(many));
    open_move(&mut f.app, f.late);
    f.app.handle_key(key(KeyCode::End));

    let screen = render(&mut f.app, 80, 12);

    assert!(screen.contains("Move “late one”"), "{screen}");
    assert!(screen.contains("project 19"), "{screen}");
    assert!(!screen.contains("project 02"), "{screen}");
    assert!(screen.contains("enter move   esc cancel"), "{screen}");
}

#[test]
fn a_typed_filter_narrows_where_the_task_goes() {
    let mut f = fixture();
    open_move(&mut f.app, f.late);
    for c in "oth".chars() {
        f.app.handle_key(key(KeyCode::Char(c)));
    }
    assert_eq!(targets(&f.app), ["Project: other"]);
    assert_eq!(
        f.app.handle_key(key(KeyCode::Enter)),
        Some(Effect::move_to(&f.app, f.late, f.other))
    );
}
