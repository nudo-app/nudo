//! Clicks on the lines between the subtasks in the detail, which follow the list's rule
//! (`gap_owner`): the gap belongs to the subtask below, but the half lines around the
//! highlighted one are its own.

use nudo_core::config::Density;

use super::*;

const WIDE: (u16, u16) = (120, 30);

/// The column where the detail starts at that size, beside the list.
const DETAIL_LEFT: usize = 78;

/// The detail of `due today`, open, with two more subtasks after `a subtask`.
fn drawn(density: Density) -> (Fixture, String) {
    let mut f = fixture();
    f.app.set_density(density);
    let mut tasks = f.app.data().tasks().to_vec();
    for (title, position) in [("second sub", 2.0), ("third sub", 3.0)] {
        let mut sub = task(title, f.nudo, None, Some(f.today));
        sub.position = position;
        tasks.push(sub);
    }
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    let s = render(&mut f.app, WIDE.0, WIDE.1);
    (f, s)
}

/// Highlights the `n`th subtask with the arrows, as a click on it twice in a row would open it.
fn highlight(f: &mut Fixture, n: usize) {
    for _ in 0..n {
        f.app.handle_key(key(KeyCode::Down));
    }
}

fn highlighted(f: &Fixture) -> Option<String> {
    f.app.detail_subtask().map(|t| t.title.clone())
}

/// Where `title` is in the detail, the right panel, as (column, row): the list shows the
/// subtasks too.
fn in_detail(s: &str, title: &str) -> (u16, u16) {
    let wanted: Vec<char> = title.chars().collect();
    s.lines()
        .enumerate()
        .find_map(|(row, line)| {
            let chars: Vec<char> = line.chars().collect();
            let col = (DETAIL_LEFT..chars.len()).find(|&c| chars[c..].starts_with(&wanted))?;
            Some((col.try_into().unwrap(), row.try_into().unwrap()))
        })
        .unwrap_or_else(|| panic!("no {title} in the detail:\n{s}"))
}

/// The column of `title` in the detail, and the lines above and below it.
fn around(s: &str, title: &str) -> (u16, u16, u16) {
    let (x, y) = in_detail(s, title);
    (x, y - 1, y + 1)
}

#[test]
fn a_click_on_the_gap_above_a_subtask_highlights_it() {
    let (mut f, s) = drawn(Density::Comfortable);
    let (x, above, _) = around(&s, "second sub");
    click(&mut f.app, (x, above));
    assert_eq!(highlighted(&f).as_deref(), Some("second sub"));

    // Also the first one's, under the header.
    let (mut f, s) = drawn(Density::Comfortable);
    let (x, above, _) = around(&s, "a subtask");
    click(&mut f.app, (x, above));
    assert_eq!(highlighted(&f).as_deref(), Some("a subtask"));
}

#[test]
fn a_click_on_the_line_below_the_highlighted_subtask_keeps_it() {
    let (mut f, _) = drawn(Density::Comfortable);
    highlight(&mut f, 2);
    let s = render(&mut f.app, WIDE.0, WIDE.1);
    assert_eq!(highlighted(&f).as_deref(), Some("second sub"));
    let (x, _, below) = around(&s, "second sub");
    assert!(
        s.lines().nth(usize::from(below)).unwrap().contains('▀'),
        "{s}"
    );
    click(&mut f.app, (x, below));
    // Not the subtask below it, though the gap would be that one's.
    assert_eq!(highlighted(&f).as_deref(), Some("second sub"));
}

#[test]
fn a_click_on_the_half_line_below_the_last_subtask_keeps_it() {
    let (mut f, _) = drawn(Density::Comfortable);
    highlight(&mut f, 3);
    let s = render(&mut f.app, WIDE.0, WIDE.1);
    let (x, _, below) = around(&s, "third sub");
    assert!(
        s.lines().nth(usize::from(below)).unwrap().contains('▀'),
        "{s}"
    );
    click(&mut f.app, (x, below));
    assert_eq!(highlighted(&f).as_deref(), Some("third sub"));
}

#[test]
fn a_click_on_the_line_under_the_last_subtask_selects_nothing_when_it_is_not_highlighted() {
    let (mut f, s) = drawn(Density::Comfortable);
    highlight(&mut f, 1);
    assert_eq!(highlighted(&f).as_deref(), Some("a subtask"));
    let (x, _, below) = around(&s, "third sub");
    click(&mut f.app, (x, below));
    assert_eq!(highlighted(&f), None);
}

#[test]
fn a_double_click_on_the_gap_above_a_subtask_opens_it() {
    let (mut f, s) = drawn(Density::Comfortable);
    let (x, above, _) = around(&s, "third sub");
    double_click(&mut f.app, (x, above));
    assert_eq!(
        f.app.open_task().map(|t| t.title.clone()).as_deref(),
        Some("third sub")
    );
}

#[test]
fn the_compact_density_has_no_gaps_to_click() {
    let (mut f, s) = drawn(Density::Compact);
    let (x, above, _) = around(&s, "second sub");
    // The line above is the title of the subtask before it.
    click(&mut f.app, (x, above));
    assert_eq!(highlighted(&f).as_deref(), Some("a subtask"));
}
