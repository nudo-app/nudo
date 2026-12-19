//! A click with a modifier extends the range of marked tasks to the row clicked.

use super::*;

/// `nudo` with four top-level tasks due next week, `alpha` to `delta` from the top of the list.
fn flat() -> (Fixture, [TaskId; 4]) {
    let mut f = fixture();
    let mut tasks: Vec<Task> = (f.app.data().tasks().iter())
        .filter(|t| t.project_id != f.nudo)
        .cloned()
        .collect();
    let mut mine: Vec<Task> = ["alpha", "bravo", "charlie", "delta"]
        .into_iter()
        .map(|title| task(title, f.nudo, Some("2026-10-24"), None))
        .collect();
    for (position, task) in (1..).zip(mine.iter_mut()) {
        task.position = f64::from(position);
    }
    let ids: Vec<TaskId> = mine.iter().map(|t| t.id).collect();
    tasks.extend(mine);
    set_tasks(&mut f.app, tasks);
    assert_eq!(titles(&f.app), ["alpha", "bravo", "charlie", "delta"]);
    (f, ids.try_into().unwrap())
}

fn names(app: &App) -> Vec<String> {
    (app.marked().iter())
        .map(|id| app.task(*id).unwrap().title.clone())
        .collect()
}

fn on(app: &App) -> String {
    app.selected_task().unwrap().title.clone()
}

fn click_with(app: &mut App, at: (u16, u16), modifiers: KeyModifiers) {
    let mut event = mouse(MouseEventKind::Down(MouseButton::Left), at);
    event.modifiers = modifiers;
    assert_eq!(app.handle_mouse(event, Instant::now()), None);
}

#[test]
fn a_click_with_any_modifier_extends_the_range() {
    for modifiers in [
        KeyModifiers::SHIFT,
        KeyModifiers::ALT,
        KeyModifiers::CONTROL,
        KeyModifiers::SHIFT | KeyModifiers::ALT,
    ] {
        let (mut f, [a, ..]) = flat();
        select(&mut f.app, a);
        let screen = f.screen();
        click_with(&mut f.app, spot(&screen, "charlie"), modifiers);
        assert_eq!(
            names(&f.app),
            ["alpha", "bravo", "charlie"],
            "{modifiers:?}"
        );
        assert_eq!(on(&f.app), "charlie");
        // The anchor stays: a click above it turns the range around, and one on the
        // anchor's neighbour shrinks it.
        click_with(&mut f.app, spot(&screen, "bravo"), modifiers);
        assert_eq!(names(&f.app), ["alpha", "bravo"], "{modifiers:?}");
        assert_eq!(on(&f.app), "bravo");
    }
}

#[test]
fn a_click_with_a_modifier_above_the_anchor_marks_upwards_and_opens_nothing() {
    let (mut f, [_, _, c, _]) = flat();
    select(&mut f.app, c);
    let screen = f.screen();
    click_with(&mut f.app, spot(&screen, "alpha"), KeyModifiers::SHIFT);
    assert_eq!(names(&f.app), ["alpha", "bravo", "charlie"]);
    assert_eq!(on(&f.app), "alpha");
    assert_eq!(f.app.focus(), Focus::List);
}

#[test]
fn a_click_with_a_modifier_on_a_task_that_does_not_fit_changes_nothing() {
    let mut f = fixture();
    let n = f.nudo;
    let (p1, p2) = (
        task("p1", n, Some("2026-10-24"), None),
        task("p2", n, Some("2026-10-24"), None),
    );
    let subs: Vec<Task> = [("s1", p1.id), ("s2", p1.id), ("s3", p2.id)]
        .into_iter()
        .map(|(title, parent)| task(title, n, Some("2026-10-24"), Some(parent)))
        .collect();
    let mut tasks = vec![p1.clone(), p2.clone()];
    tasks.extend(subs.clone());
    for (position, task) in (1..).zip(tasks.iter_mut()) {
        task.position = f64::from(position);
    }
    set_tasks(&mut f.app, tasks);
    assert_eq!(titles(&f.app), ["p1", "  s1", "  s2", "p2", "  s3"]);

    // Another level and another parent: the selection stays and nothing is marked.
    select(&mut f.app, subs[0].id);
    let screen = f.screen();
    click_with(&mut f.app, spot(&screen, "p2"), KeyModifiers::SHIFT);
    click_with(&mut f.app, spot(&screen, "s3"), KeyModifiers::ALT);
    assert_eq!(f.app.marked(), []);
    assert_eq!(on(&f.app), "s1");

    // A sibling does.
    click_with(&mut f.app, spot(&screen, "s2"), KeyModifiers::CONTROL);
    assert_eq!(names(&f.app), ["s1", "s2"]);
}

#[test]
fn a_plain_click_clears_it() {
    let (mut f, [a, ..]) = flat();
    select(&mut f.app, a);
    let screen = f.screen();
    click_with(&mut f.app, spot(&screen, "charlie"), KeyModifiers::SHIFT);
    assert_eq!(names(&f.app), ["alpha", "bravo", "charlie"]);
    click_with(&mut f.app, spot(&screen, "delta"), KeyModifiers::NONE);
    assert_eq!(f.app.marked(), []);
    assert_eq!(on(&f.app), "delta");
}

#[test]
fn a_click_with_a_modifier_in_another_section_changes_nothing() {
    let mut f = fixture();
    // `late one` is overdue and `due today` is today's: two sections.
    select(&mut f.app, f.late);
    let screen = f.screen();
    click_with(&mut f.app, spot(&screen, "due today"), KeyModifiers::SHIFT);
    assert_eq!(f.app.marked(), []);
    assert_eq!(on(&f.app), "late one");
}
