//! The wheel scrolls the panel under the pointer and never moves the selection or the
//! highlight; a click leaves the list where it is; keys and jumps bring the selection back
//! into sight (ADR 0036).

use nudo_core::model::TaskId;
use ratatui::crossterm::event::MouseEventKind;

use super::*;
use crate::tui::app::DetailItem;

/// Room for the sidebar and the detail beside the list, and few lines.
const WIDE: (u16, u16) = (127, 12);
/// Room for the list alone.
const NARROW: (u16, u16) = (50, 12);

/// The standard fixture plus thirty tasks with no date in `nudo`, so that the list scrolls.
fn long_list(size: (u16, u16)) -> Fixture {
    let mut f = Fixture::standard().with_size(size.0, size.1).build();
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.extend((0..30).map(|n| task(&format!("filler {n:02}"), f.nudo, None, None)));
    tasks.last_mut().unwrap().labels = vec![label("work", "336699", f.nudo)];
    set_tasks(&mut f.app, tasks);
    f.screen();
    f
}

/// A spot inside the list, as the last frame drew it.
fn in_list(app: &App) -> (u16, u16) {
    let inner = app.frame_map().list.as_ref().expect("a list").rows.inner;
    (inner.x + 4, inner.y + 1)
}

/// A spot inside the open task, as the last frame drew it.
fn in_detail(app: &App) -> (u16, u16) {
    let detail = app.frame_map().detail.as_ref().expect("an open task").area;
    (detail.x + 2, detail.y + 2)
}

/// `notches` turns of the wheel at `at`, down or up; the effect of the last one.
fn wheel(app: &mut App, at: (u16, u16), down: bool, notches: usize) -> Option<Effect> {
    let kind = if down {
        MouseEventKind::ScrollDown
    } else {
        MouseEventKind::ScrollUp
    };
    let mut effect = None;
    for _ in 0..notches {
        effect = app.handle_mouse(mouse(kind, at), Instant::now());
    }
    effect
}

/// The rows the list showed in the last frame, top to bottom.
fn rows_shown(app: &App) -> Vec<usize> {
    let lines = &app.frame_map().list.as_ref().expect("a list").rows.lines;
    lines.iter().flatten().copied().collect()
}

/// The list scrolled three notches down from the top, with the selection off screen.
fn scrolled(size: (u16, u16)) -> Fixture {
    let mut f = long_list(size);
    let at = in_list(&f.app);
    wheel(&mut f.app, at, true, 3);
    f.screen();
    assert_eq!(f.app.scroll().list, 9);
    assert!(!rows_shown(&f.app).contains(&f.app.list().selected()));
    f
}

#[test]
fn the_wheel_over_the_list_scrolls_it_and_leaves_the_selection_and_the_open_task() {
    let mut f = long_list(WIDE);
    f.press(KeyCode::Right);
    f.press(KeyCode::Left);
    let (selected, open) = (f.app.list().selected(), f.app.detail().task());
    assert!(open.is_some());
    f.screen();
    let at = in_list(&f.app);
    assert_eq!(wheel(&mut f.app, at, true, 2), None);
    f.screen();
    assert_eq!(f.app.scroll().list, 6, "three lines a notch");
    assert_eq!(f.app.list().selected(), selected);
    assert_eq!(f.app.detail().task(), open);
    assert_eq!(f.app.focus(), Focus::List);

    wheel(&mut f.app, at, false, 1);
    f.screen();
    assert_eq!(f.app.scroll().list, 3);
    wheel(&mut f.app, at, false, 5);
    f.screen();
    assert_eq!(f.app.scroll().list, 0, "and no further up than the top");
}

#[test]
fn a_scrolled_list_stays_where_it_is_with_the_selection_off_screen() {
    let mut f = scrolled(WIDE);
    for _ in 0..3 {
        f.screen();
        assert_eq!(f.app.scroll().list, 9);
    }
    // Past the end, the next frame stops it at the last screen.
    let at = in_list(&f.app);
    wheel(&mut f.app, at, true, 100);
    f.screen();
    let last = f.app.scroll().list;
    assert!(last < 300, "capped: {last}");
    assert_eq!(rows_shown(&f.app).last(), Some(&(f.app.rows().len() - 1)));
}

#[test]
fn a_reload_leaves_a_scrolled_list_where_it_is() {
    let mut f = scrolled(WIDE);
    let tasks = f.app.data().tasks().to_vec();
    set_tasks(&mut f.app, tasks);
    f.screen();
    assert_eq!(f.app.scroll().list, 9);
    assert!(f.app.scroll().list_free);
}

#[test]
fn a_click_on_the_first_line_shown_does_not_scroll_and_a_double_click_opens_it() {
    let mut f = scrolled(NARROW);
    let inner = f.app.frame_map().list.as_ref().expect("a list").rows.inner;
    let at = (inner.x + 6, inner.y);
    let row = rows_shown(&f.app)[0];
    let Row::Task { id, .. } = f.app.rows()[row] else {
        panic!("a task on the first line");
    };
    let now = Instant::now();
    click_at(&mut f.app, at, now);
    f.screen();
    assert_eq!(
        f.app.scroll().list,
        9,
        "the clicked row is in sight already"
    );
    assert_eq!(f.app.list().selected(), row);

    click_at(&mut f.app, at, now + Duration::from_millis(100));
    assert_eq!(f.app.focus(), Focus::Detail);
    assert_eq!(f.app.detail().task(), Some(id));
}

#[test]
fn a_click_on_a_scrolled_list_selects_the_row_and_leaves_the_list_where_it_is() {
    let mut f = scrolled(WIDE);
    let inner = f.app.frame_map().list.as_ref().expect("a list").rows.inner;
    let at = (inner.x + 6, inner.y + 3);
    let row = f.app.frame_map().list.as_ref().unwrap().rows.lines[3].expect("a row");
    click(&mut f.app, at);
    f.screen();
    assert_eq!(f.app.list().selected(), row);
    assert_eq!(f.app.scroll().list, 9);
}

#[test]
fn a_movement_key_brings_the_list_back_to_the_selection() {
    for code in [KeyCode::Down, KeyCode::Down, KeyCode::Home] {
        let mut f = scrolled(WIDE);
        f.press(code);
        f.screen();
        assert!(!f.app.scroll().list_free, "{code:?}");
        assert!(
            rows_shown(&f.app).contains(&f.app.list().selected()),
            "{code:?}"
        );
    }
}

#[test]
fn another_view_completed_filter_label_filter_or_search_follows_the_selection_again() {
    let follows = |f: &mut Fixture, what: &str| {
        f.screen();
        assert!(!f.app.scroll().list_free, "{what}");
        assert!(
            rows_shown(&f.app).contains(&f.app.list().selected()),
            "{what}"
        );
    };
    let mut f = scrolled(WIDE);
    f.press(KeyCode::Char('c'));
    follows(&mut f, "completed");

    let mut f = scrolled(WIDE);
    f.app.set_label_filter(&["work".into()]);
    follows(&mut f, "label filter");
    let at = in_list(&f.app);
    wheel(&mut f.app, at, true, 1);
    f.app.clear_label_filter();
    follows(&mut f, "label filter cleared");

    let mut f = scrolled(WIDE);
    f.app.open_view(View::Project(f.other));
    follows(&mut f, "view");

    let mut f = scrolled(WIDE);
    search(&mut f, "filler");
    let titles: Vec<String> = (0..30).map(|n| format!("filler {n:02}")).collect();
    let titles: Vec<&str> = titles.iter().map(String::as_str).collect();
    found(&mut f.app, &titles);
    follows(&mut f, "search");
}

#[test]
fn a_search_repeated_after_a_write_leaves_a_scrolled_list_where_it_is() {
    let mut f = long_list(WIDE);
    searched_for(&mut f, "filler");
    let titles: Vec<String> = (0..30).map(|n| format!("filler {n:02}")).collect();
    let titles: Vec<&str> = titles.iter().map(String::as_str).collect();
    found(&mut f.app, &titles);
    f.screen();
    let at = in_list(&f.app);
    wheel(&mut f.app, at, true, 2);
    f.screen();
    let top = f.app.scroll().list;
    assert!(top > 0);

    // The same search, answered again, as after a write.
    found(&mut f.app, &titles);
    f.screen();
    assert_eq!(f.app.scroll().list, top);
    assert!(f.app.scroll().list_free);
}

#[test]
fn the_wheel_near_the_end_asks_for_the_next_page_with_the_selection_at_the_top() {
    let mut f = Fixture::standard()
        .with_size(WIDE.0, WIDE.1)
        .with_done(CompletedFilter::All)
        .build();
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.extend((0..30).map(|n| task(&format!("filler {n:02}"), f.nudo, None, None)));
    set_tasks(&mut f.app, tasks);
    set_older(&mut f.app, older(40, &[(f.nudo, 40)]));
    f.press(KeyCode::Home);
    f.screen();
    let at = in_list(&f.app);
    assert_eq!(wheel(&mut f.app, at, true, 1), None, "far from the end");
    let mut asked = false;
    for _ in 0..20 {
        f.screen();
        if wheel(&mut f.app, at, true, 1) == Some(Effect::Reload) {
            asked = true;
            break;
        }
    }
    assert!(asked, "the rows on screen got near the end");
    assert_eq!(f.app.list().selected(), 0);
}

/// `due today` open beside the list, with five more subtasks and long notes below them.
fn long_task() -> (Fixture, Vec<TaskId>) {
    let mut f = Fixture::standard().with_size(127, 16).build();
    let mut tasks = f.app.data().tasks().to_vec();
    let open = tasks.iter_mut().find(|t| t.id == f.today).unwrap();
    open.notes_md = (0..20)
        .map(|n| format!("line {n}"))
        .collect::<Vec<_>>()
        .join("\n\n");
    let subtasks: Vec<Task> = (0..5)
        .map(|n| task(&format!("step {n}"), f.nudo, None, Some(f.today)))
        .collect();
    let ids = subtasks.iter().map(|t| t.id).collect();
    tasks.extend(subtasks);
    set_tasks(&mut f.app, tasks);
    select(&mut f.app, f.today);
    f.press(KeyCode::Right);
    f.press(KeyCode::Left);
    f.screen();
    (f, ids)
}

#[test]
fn the_wheel_over_the_open_task_scrolls_its_text_and_leaves_the_highlight() {
    let (mut f, _) = long_task();
    f.focus(Focus::Detail);
    f.press(KeyCode::Down);
    let highlighted = f.app.detail().item();
    assert!(matches!(highlighted, Some(DetailItem::Subtask(_))));
    f.screen();
    let (scroll, at) = (f.app.detail_scroll().unwrap(), in_detail(&f.app));
    assert_eq!(wheel(&mut f.app, at, true, 1), None);
    assert_eq!(f.app.detail_scroll(), Some(scroll + 3));
    assert_eq!(f.app.detail().item(), highlighted);
    assert_eq!(f.app.focus(), Focus::Detail);
    f.screen();
    assert_eq!(
        f.app.detail_scroll(),
        Some(scroll + 3),
        "no reveal after it"
    );
    wheel(&mut f.app, at, false, 10);
    assert_eq!(f.app.detail_scroll(), Some(0));
}

#[test]
fn the_wheel_over_a_closed_task_does_nothing() {
    let (mut f, _) = long_task();
    let at = in_detail(&f.app);
    f.focus(Focus::Detail);
    f.press(KeyCode::Esc);
    assert_eq!(f.app.detail_scroll(), None);
    let selected = f.app.list().selected();
    assert_eq!(wheel(&mut f.app, at, true, 1), None);
    assert_eq!(f.app.detail_scroll(), None);
    assert_eq!(f.app.list().selected(), selected);
}

#[test]
fn a_highlighted_subtask_scrolled_away_comes_back_into_sight_with_the_arrows() {
    let (mut f, ids) = long_task();
    f.focus(Focus::Detail);
    f.press(KeyCode::Down);
    f.screen();
    let at = in_detail(&f.app);
    // Down to the notes, the subtasks out of sight above them.
    wheel(&mut f.app, at, true, 20);
    f.screen();
    let shown = |app: &App| {
        let lines = &app.frame_map().detail_items().unwrap().lines;
        lines.iter().flatten().copied().collect::<Vec<_>>()
    };
    let next = DetailItem::Subtask(ids[0]);
    assert!(!shown(&f.app).contains(&next), "scrolled away");

    f.press(KeyCode::Down);
    assert_eq!(f.app.detail().item(), Some(next));
    f.screen();
    assert!(shown(&f.app).contains(&next), "back in sight");
}
