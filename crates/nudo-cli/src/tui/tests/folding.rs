//! Folding the subtasks of a task: `space`, and a click on the `⏵`/`⏷` marker left of it.

use crate::tui::app::Subtasks;

use super::*;

/// Room for the sidebar, and for the detail beside the list.
const WIDE: (u16, u16) = (127, 20);
const NARROW: (u16, u16) = (50, 20);

/// The fixture in a window too narrow for the sidebar's column.
fn narrow() -> Fixture {
    Fixture::standard().with_size(NARROW.0, NARROW.1).build()
}

fn screen(app: &mut App, (width, height): (u16, u16)) -> String {
    render(app, width, height)
}

fn fold(f: &mut Fixture) -> Option<Effect> {
    f.press(KeyCode::Char(' '))
}

fn folded(f: &Fixture) -> bool {
    f.app.list().folded().contains(&f.today)
}

/// Where the marker of "due today" is: two columns left of its check.
fn marker(s: &str) -> (u16, u16) {
    fold_marker(s, "○ due today")
}

#[test]
fn space_on_a_task_folds_and_unfolds_its_subtasks() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    let before = sections(&f.app);
    assert_eq!(fold(&mut f), None);
    assert!(folded(&f));
    assert!(!titles(&f.app).contains(&"  a subtask".to_string()));
    assert_eq!(
        sections(&f.app),
        before,
        "the headers still count the subtask"
    );
    assert_eq!(selected_title(&f.app).as_deref(), Some("due today"));

    fold(&mut f);
    assert!(!folded(&f));
    assert!(titles(&f.app).contains(&"  a subtask".to_string()));
}

#[test]
fn space_on_a_subtask_does_nothing() {
    let mut f = fixture();
    select(&mut f.app, f.child);
    let rows = f.app.rows().to_vec();
    fold(&mut f);
    assert!(!folded(&f));
    assert_eq!(f.app.rows(), rows);
    assert_eq!(selected_title(&f.app).as_deref(), Some("a subtask"));
}

#[test]
fn space_on_a_header_folds_its_section() {
    let mut f = fixture();
    select(&mut f.app, f.late);
    f.press(KeyCode::Up);
    assert_eq!(selected_section(&f.app), Some(SectionKey::Overdue));
    fold(&mut f);
    assert!(!titles(&f.app).contains(&"late one".to_string()));
    assert!(f.app.list().folded().is_empty());
}

#[test]
fn space_on_a_task_without_subtasks_or_in_the_sidebar_does_nothing() {
    let mut f = fixture();
    select(&mut f.app, f.late);
    let rows = f.app.rows().to_vec();
    fold(&mut f);
    assert_eq!(f.app.rows(), rows);

    select(&mut f.app, f.today);
    f.focus(Focus::Sidebar);
    fold(&mut f);
    assert!(!folded(&f));
}

#[test]
fn space_in_the_open_task_folds_its_subtasks_and_not_those_of_its_parent() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.focus(Focus::Detail);
    fold(&mut f);
    assert!(folded(&f));
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.today));

    let mut f = fixture();
    select(&mut f.app, f.child);
    f.focus(Focus::Detail);
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.child));
    fold(&mut f);
    assert!(!folded(&f));
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.child));
}

#[test]
fn the_marker_shows_whether_the_subtasks_are_folded() {
    let mut f = fixture();
    let s = screen(&mut f.app, WIDE);
    // Up while the subtasks show, at the end of the task's line; none without them.
    let row = |s: &str, title: &str| s.lines().find(|l| l.contains(title)).unwrap().to_string();
    assert!(row(&s, "○ due today").contains('⏶'), "{s}");
    assert!(s.contains("○ a subtask"), "{s}");
    assert!(!row(&s, "○ late one").contains(['⏶', '⏷']), "{s}");
    select(&mut f.app, f.today);
    fold(&mut f);
    let s = screen(&mut f.app, WIDE);
    assert!(row(&s, "○ due today").contains('⏷'), "{s}");
    assert!(!s.contains("○ a subtask"), "{s}");
}

#[test]
fn a_click_on_the_marker_folds_without_opening_the_task() {
    let mut f = fixture();
    let s = screen(&mut f.app, WIDE);
    assert_eq!(click(&mut f.app, marker(&s)), None);
    assert!(folded(&f));
    assert_eq!(selected_title(&f.app).as_deref(), Some("due today"));
    assert_eq!(f.app.open_task(), None);
    assert_eq!(f.app.focus(), Focus::List);

    // Two quick clicks fold and unfold: no double click opens it.
    let s = screen(&mut f.app, WIDE);
    double_click(&mut f.app, marker(&s));
    assert!(folded(&f));
    assert_eq!(f.app.open_task(), None);
    assert_eq!(f.app.focus(), Focus::List);
}

#[test]
fn a_click_left_of_a_task_without_subtasks_only_selects_it() {
    let mut f = narrow();
    let s = screen(&mut f.app, NARROW);
    let (x, y) = spot(&s, "○ next week");
    click(&mut f.app, (x - 2, y));
    assert_eq!(selected_title(&f.app).as_deref(), Some("next week"));
    assert!(f.app.list().folded().is_empty());
}

#[test]
fn clicks_on_the_title_still_select_and_open() {
    let mut f = fixture();
    let s = screen(&mut f.app, WIDE);
    click(&mut f.app, spot(&s, "due today"));
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.today));
    assert!(!folded(&f));

    let mut f = narrow();
    let s = screen(&mut f.app, NARROW);
    double_click(&mut f.app, spot(&s, "due today"));
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.today));
    assert_eq!(f.app.focus(), Focus::Detail);
    assert!(!folded(&f));
}

#[test]
fn opening_a_folded_subtask_unfolds_its_parent() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    fold(&mut f);
    f.focus(Focus::Detail);
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.today));
    f.press(KeyCode::Down);
    f.press(KeyCode::Right);
    assert!(!folded(&f));
    assert_eq!(selected_title(&f.app).as_deref(), Some("a subtask"));
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.child));
}

#[test]
fn search_results_have_no_marker() {
    let mut f = fixture();
    searched_for(&mut f, "due");
    found(&mut f.app, &["due today", "a subtask"]);
    assert_eq!(titles(&f.app), ["due today", "a subtask"]);
    let marked = f.app.rows().iter().any(|r| {
        matches!(
            r,
            Row::Task {
                subtasks: Subtasks::Shown | Subtasks::Folded,
                ..
            }
        )
    });
    assert!(!marked);
}
