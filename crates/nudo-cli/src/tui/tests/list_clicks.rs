//! Clicks on the lines between the tasks of the list: the gap belongs to the task below,
//! but the half lines around the selected task are its own.

use nudo_core::config::Density;

use super::*;

const WIDE: (u16, u16) = (50, 30);

fn drawn(density: Density) -> (Fixture, String) {
    let mut f = fixture();
    f.app.set_density(density);
    let s = render(&mut f.app, WIDE.0, WIDE.1);
    (f, s)
}

/// The column of `title`, and the lines above and below it.
fn around(s: &str, title: &str) -> (u16, u16, u16) {
    let (x, y) = spot(s, title);
    (x, y - 1, y + 1)
}

#[test]
fn a_click_on_the_line_above_a_task_selects_it() {
    let (mut f, s) = drawn(Density::Comfortable);
    let (x, above, _) = around(&s, "due today");
    click(&mut f.app, (x, above));
    assert_eq!(selected_title(&f.app).as_deref(), Some("due today"));

    // The tree line above a subtask is part of it, unless it is the selected parent's.
    let (mut f, s) = drawn(Density::Comfortable);
    let (x, above, _) = around(&s, "a subtask");
    click(&mut f.app, (x, above));
    assert_eq!(selected_title(&f.app).as_deref(), Some("a subtask"));
}

#[test]
fn a_click_on_the_line_below_the_selected_task_keeps_it() {
    let (mut f, s) = drawn(Density::Comfortable);
    assert_eq!(selected_title(&f.app).as_deref(), Some("late one"));
    let (x, _, below) = around(&s, "late one");
    click(&mut f.app, (x, below));
    assert_eq!(selected_title(&f.app).as_deref(), Some("late one"));
    // Not the task below it, though the gap would be that one's.
    assert_ne!(selected_title(&f.app).as_deref(), Some("due today"));
}

#[test]
fn a_click_on_the_half_line_below_the_last_task_selects_it() {
    let (mut f, s) = drawn(Density::Comfortable);
    click(&mut f.app, spot(&s, "someday"));
    let s = render(&mut f.app, WIDE.0, WIDE.1);
    let (x, _, below) = around(&s, "someday");
    assert!(
        s.lines().nth(usize::from(below)).unwrap().contains('▀'),
        "{s}"
    );
    // A double click on it opens the task: the line is not ignored.
    double_click(&mut f.app, (x, below));
    assert_eq!(
        f.app.open_task().map(|t| t.title.clone()).as_deref(),
        Some("someday")
    );
}

#[test]
fn a_click_on_the_blank_before_a_section_selects_nothing() {
    for density in [Density::Comfortable, Density::Compact] {
        let (mut f, s) = drawn(density);
        click(&mut f.app, spot(&s, "next week"));
        let s = render(&mut f.app, WIDE.0, WIDE.1);
        let (x, _, _) = around(&s, "next week");
        let (_, header) = spot(&s, "No date");
        click(&mut f.app, (x, header - 1));
        assert_eq!(selected_title(&f.app).as_deref(), Some("next week"));
    }
}

#[test]
fn the_fold_marker_still_folds_in_the_comfortable_density() {
    let (mut f, s) = drawn(Density::Comfortable);
    click(&mut f.app, fold_marker(&s, "○ due today"));
    assert!(f.app.list().folded().contains(&f.today));
}

#[test]
fn a_click_on_the_gap_above_a_parent_does_not_fold_it() {
    let (mut f, s) = drawn(Density::Comfortable);
    let (x, y) = fold_marker(&s, "○ due today");
    click(&mut f.app, (x, y - 1));
    assert_eq!(selected_title(&f.app).as_deref(), Some("due today"));
    assert!(f.app.list().folded().is_empty());
}

#[test]
fn a_double_click_on_the_line_above_a_task_opens_it() {
    let (mut f, s) = drawn(Density::Comfortable);
    let (x, above, _) = around(&s, "next week");
    double_click(&mut f.app, (x, above));
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.later));
}

#[test]
fn a_parent_with_a_pill_on_its_line_keeps_it_before_the_fold_marker() {
    let mut f = fixture();
    f.app.set_density(Density::Comfortable);
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.push(task("its subtask", f.nudo, None, Some(f.later)));
    set_tasks(&mut f.app, tasks);
    let s = render(&mut f.app, WIDE.0, WIDE.1);
    let row = s.lines().find(|l| l.contains("○ next week")).unwrap();
    assert!(row.contains("◷ Sat"), "{s}");
    assert!(
        row.find("◷ Sat") < row.find('⏶'),
        "the pill, then the marker:\n{s}"
    );
    let (x, _) = fold_marker(&s, "○ next week");
    assert_eq!(x, WIDE.0 - 2, "{s}");
}
