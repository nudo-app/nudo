//! While the button of the mouse is down the columns stay where they were, and they follow
//! the focus once it is up.

use std::collections::HashMap;

use super::labels_editing::spot_in;
use super::nesting::{TREE, nested};
use super::panels::{drawn, move_under, press};
use super::scrollbar_drag::{bar, on_track};
use super::*;
use crate::tui::app::frame_map::ScrollPanel;
use crate::tui::app::select::LinkTo;

/// An event of the mouse and the frame after it, as the event loop does.
fn event(f: &mut Fixture, kind: MouseEventKind, at: (u16, u16), now: Instant) {
    f.app.handle_mouse(mouse(kind, at), now);
    f.screen();
}

fn down(f: &mut Fixture, at: (u16, u16)) {
    event(
        f,
        MouseEventKind::Down(MouseButton::Left),
        at,
        Instant::now(),
    );
}

fn up(f: &mut Fixture, at: (u16, u16)) {
    event(f, MouseEventKind::Up(MouseButton::Left), at, Instant::now());
}

fn drag_to(f: &mut Fixture, at: (u16, u16)) {
    event(
        f,
        MouseEventKind::Drag(MouseButton::Left),
        at,
        Instant::now(),
    );
}

/// The first task of the fixture, with `notes`, open beside the list of a hidden sidebar
/// shown by `←`, in a terminal `width` columns wide.
fn peeked(width: u16, notes: &str) -> Fixture {
    let mut f = Fixture::standard().with_size(width, 60).build();
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.iter_mut().find(|t| t.id == f.today).unwrap().notes_md = notes.to_owned();
    tasks.extend((0..80).map(|n| task(&format!("filler {n:02}"), f.nudo, None, None)));
    set_tasks(&mut f.app, tasks);
    f.app.set_sidebar(false);
    select(&mut f.app, f.today);
    f.screen();
    press(&mut f, KeyCode::Right);
    press(&mut f, KeyCode::Left);
    press(&mut f, KeyCode::Left);
    assert!(f.app.frame_map().sidebar.is_some());
    f
}

/// The cell of `word` in the notes of the open task.
fn word_cell(f: &mut Fixture, word: &str) -> (u16, u16) {
    let screen = f.screen();
    let area = f.app.frame_map().details[0].area;
    spot_in(&screen, word, area.x..area.right())
}

#[test]
fn a_link_of_a_panel_that_moves_is_followed() {
    let (mut f, ids) = nested(TREE);
    f.app.set_sidebar(false);
    f.resize(140, 60);
    select(&mut f.app, ids["release"]);
    press(&mut f, KeyCode::Right);
    for id in ["docs", "guide", "chapter", "section"] {
        f.app.highlight_subtask(Some(ids[id]));
        press(&mut f, KeyCode::Right);
    }
    let (back, _) = f.app.frame_map().nav.unwrap();
    down(&mut f, (back.x, back.y));
    up(&mut f, (back.x, back.y));

    // The parent of the last panel on screen: pressing it gives that panel the keys, and
    // the row would move.
    let map = f.app.frame_map();
    let text = map.text_of(ids["docs"]).expect("the panel of docs");
    let link = (text.links.iter()).find(|l| l.to == LinkTo::Task(ids["release"]));
    let piece = link.expect("a link to the parent").first();
    let x = text.inner.x + u16::try_from(piece.from).unwrap();
    let y = text.inner.y + u16::try_from(piece.row).unwrap();
    down(&mut f, (x, y));
    up(&mut f, (x, y));
    assert_eq!(f.app.open_task().map(|t| t.id), Some(ids["release"]));
}

#[test]
fn a_drag_from_a_peeked_sidebar_selects_what_it_goes_over() {
    let mut f = peeked(200, "alpha beta gamma");
    let (x, y) = word_cell(&mut f, "alpha");
    down(&mut f, (x, y));
    drag_to(&mut f, (x + 4, y));
    up(&mut f, (x + 4, y));
    assert_eq!(f.app.take_clipboard().as_deref(), Some("alpha"));
    assert!(
        f.app.frame_map().sidebar.is_none(),
        "it moved on letting go"
    );
}

#[test]
fn a_double_click_from_a_peeked_sidebar_selects_the_word() {
    let mut f = peeked(200, "alpha beta gamma");
    let at = word_cell(&mut f, "beta");
    let now = Instant::now();
    for later in [0, 100] {
        let now = now + Duration::from_millis(later);
        event(&mut f, MouseEventKind::Down(MouseButton::Left), at, now);
        event(&mut f, MouseEventKind::Up(MouseButton::Left), at, now);
    }
    assert_eq!(f.app.take_clipboard().as_deref(), Some("beta"));
}

#[test]
fn a_double_click_on_a_row_of_the_list_from_a_peeked_sidebar_stays_on_it() {
    let mut f = peeked(150, "");
    let list = f.app.frame_map().list.as_ref().unwrap().rows.area;
    let (at, selected) = ((list.right() - 5, list.y + 3), f.app.list().selected());
    let now = Instant::now();
    event(&mut f, MouseEventKind::Down(MouseButton::Left), at, now);
    event(&mut f, MouseEventKind::Up(MouseButton::Left), at, now);
    let clicked = f.app.list().selected();
    assert_ne!(clicked, selected);
    // The list has moved: the cell is now past its right edge.
    assert!(!(f.app.frame_map().list.as_ref().unwrap().rows.area).contains(at.into()));
    let now = now + Duration::from_millis(100);
    event(&mut f, MouseEventKind::Down(MouseButton::Left), at, now);
    event(&mut f, MouseEventKind::Up(MouseButton::Left), at, now);
    assert_eq!(f.app.focus(), Focus::List);
    assert_eq!(f.app.list().selected(), clicked);
}

#[test]
fn a_scrollbar_held_stays_under_the_pointer() {
    let mut f = peeked(150, "");
    let held = bar(&f.app, ScrollPanel::List);
    let at = on_track(held, 3);
    down(&mut f, at);
    assert_eq!(bar(&f.app, ScrollPanel::List).track, held.track);
    drag_to(&mut f, (at.0, at.1 + 3));
    assert!(f.app.dragging().is_some());
    up(&mut f, (at.0, at.1 + 3));
    assert_ne!(bar(&f.app, ScrollPanel::List).track, held.track);
}

#[test]
fn a_press_with_no_release_holds_nothing_after_a_key_or_a_new_width() {
    for resize in [false, true] {
        let mut f = peeked(150, "alpha");
        let at = word_cell(&mut f, "alpha");
        down(&mut f, at);
        assert!(f.app.frame_map().sidebar.is_some(), "held");
        if resize {
            f.resize(160, 60);
            f.screen();
            f.resize(150, 60);
            f.screen();
        } else {
            press(&mut f, KeyCode::Down);
        }
        assert!(f.app.frame_map().sidebar.is_none(), "{resize}");
    }
}

#[test]
fn a_click_from_a_peeked_sidebar_opens_the_task_when_there_is_room_once_it_goes() {
    // Room for the list and a task over the whole width, not beside the sidebar.
    let mut f = Fixture::standard().with_size(120, 24).build();
    f.app.set_sidebar(false);
    select(&mut f.app, f.today);
    f.screen();
    press(&mut f, KeyCode::Left);
    let list = f.app.frame_map().list.as_ref().unwrap().rows.area;
    let selected = f.app.list().selected();
    let at = (list.x + 8, list.y + 3);
    down(&mut f, at);
    up(&mut f, at);
    assert_ne!(f.app.list().selected(), selected);
    assert_eq!(f.app.focus(), Focus::List);
    assert_eq!(f.app.frame_map().details.len(), 1);
}

/// A press and its release at `at`, at `now`.
fn click_and_release(f: &mut Fixture, at: (u16, u16), now: Instant) {
    event(f, MouseEventKind::Down(MouseButton::Left), at, now);
    event(f, MouseEventKind::Up(MouseButton::Left), at, now);
}

fn double(f: &mut Fixture, at: (u16, u16)) {
    let now = Instant::now();
    click_and_release(f, at, now);
    click_and_release(f, at, now + Duration::from_millis(100));
}

#[test]
fn a_double_click_on_the_word_of_a_scrolled_panel_that_moves_selects_it() {
    let notes: String = (0..120)
        .map(|n| format!("word{n:03} {}\n\n", "lorem ipsum dolor sit amet ".repeat(2)))
        .collect();
    let mut f = peeked(150, &notes);
    f.app.set_detail_scroll(usize::MAX / 2);
    let at = word_cell(&mut f, "word115");
    double(&mut f, at);
    assert_eq!(f.app.take_clipboard().as_deref(), Some("word115"));
}

#[test]
fn a_double_click_on_a_fold_marker_folds_and_unfolds_though_the_list_moves() {
    for width in [150, 200] {
        let mut f = peeked(width, "");
        let mut tasks = f.app.data().tasks().to_vec();
        tasks.push(task("a step", f.nudo, None, Some(f.today)));
        set_tasks(&mut f.app, tasks);
        let screen = f.screen();
        let title = f.app.task(f.today).unwrap().title.clone();
        let list = f.app.frame_map().list.as_ref().unwrap().rows.area;
        let (_, y) = spot_in(&screen, &title, list.x..list.right());
        // The marker sits at the right end of the row.
        let at = (list.right() - 2, y);
        let rows = f.app.rows().len();
        let now = Instant::now();
        click_and_release(&mut f, at, now);
        assert_ne!(f.app.rows().len(), rows, "{width}: folded");
        click_and_release(&mut f, at, now + Duration::from_millis(100));
        assert_eq!(f.app.rows().len(), rows, "{width}: unfolded");
    }
}

#[test]
fn a_panel_closed_on_the_left_while_the_button_is_down_does_not_move_the_row() {
    let (mut f, ids) = nested(TREE);
    f.app.set_sidebar(false);
    f.resize(140, 40);
    select(&mut f.app, ids["release"]);
    press(&mut f, KeyCode::Right);
    for id in ["docs", "guide", "chapter", "section"] {
        f.app.highlight_subtask(Some(ids[id]));
        press(&mut f, KeyCode::Right);
    }
    let shown = ["guide", "chapter", "section"];
    assert_eq!(drawn(&f), shown);
    let title = f.app.frame_map().details[0].area;
    down(&mut f, (title.x + 2, title.y + 1));
    // Another client takes `docs` off the way: the panel on the left of the row goes.
    move_under(&mut f, &ids, "guide", "release");
    assert_eq!(drawn(&f), shown);
}

const LONG: &str = "alpha01 bravo02 charlie03 delta04 echo05 foxtrot06 golf07 hotel08 india09";

/// The list and the tasks down to `WAY[levels - 1]` in their panels, in a terminal `width`
/// columns wide, with `extra` tasks of no parent after the tree.
fn row(width: u16, levels: usize, extra: &[&str]) -> (Fixture, HashMap<&'static str, TaskId>) {
    let (mut f, ids) = nested(TREE);
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.extend(extra.iter().map(|title| task(title, f.nudo, None, None)));
    tasks.push(task("yankee88", f.nudo, None, Some(ids["release"])));
    set_tasks(&mut f.app, tasks);
    f.app.set_sidebar(false);
    f.resize(width, 40);
    select(&mut f.app, ids["release"]);
    press(&mut f, KeyCode::Right);
    for id in &["docs", "guide"][..levels - 1] {
        f.app.highlight_subtask(Some(ids[id]));
        press(&mut f, KeyCode::Right);
    }
    (f, ids)
}

/// Drags over `word` as it is on screen within `columns`, with a frame after each event.
fn drag_over(f: &mut Fixture, word: &str, columns: std::ops::Range<u16>) {
    let screen = f.screen();
    let (x, y) = spot_in(&screen, word, columns);
    let end = x + u16::try_from(word.len()).unwrap() - 1;
    down(f, (x, y));
    drag_to(f, (end, y));
    up(f, (end, y));
}

#[test]
fn a_drag_over_a_wrapped_title_of_the_list_holds_while_panels_close() {
    let (mut f, _) = row(140, 2, &[LONG]);
    let list = f.app.frame_map().list.as_ref().unwrap().rows.area;
    drag_over(&mut f, "hotel08", list.x..list.right());
    assert_eq!(f.app.take_clipboard().as_deref(), Some("hotel08"));
}

#[test]
fn a_double_click_below_wrapped_titles_stays_on_its_row_while_panels_close() {
    // The newest is at the top. Those above the target take two lines beside two panels,
    // and one beside one.
    let titles = [
        "below one",
        "below two",
        "target",
        "alpha01 bravo02 charlie03 delta04 echo05 golf07",
        "alpha11 bravo12 charlie13 delta14 echo15 golf17",
    ];
    let (mut f, _) = row(140, 2, &titles);
    let screen = f.screen();
    let list = f.app.frame_map().list.as_ref().unwrap().rows.area;
    let at = spot_in(&screen, "target", list.x..list.right());
    double(&mut f, at);
    let selected = f.app.selected_task().map(|t| t.title.as_str());
    assert_eq!(selected, Some("target"));
    assert_eq!(f.app.focus(), Focus::List);
}

#[test]
fn a_double_click_on_a_fold_marker_folds_and_unfolds_while_a_panel_closes() {
    let (mut f, _) = row(140, 2, &[]);
    let screen = f.screen();
    let list = f.app.frame_map().list.as_ref().unwrap().rows.area;
    let (_, y) = spot_in(&screen, "release", list.x..list.right());
    let at = (list.right() - 2, y);
    let rows = f.app.rows().len();
    let now = Instant::now();
    click_and_release(&mut f, at, now);
    assert_ne!(f.app.rows().len(), rows, "folded");
    click_and_release(&mut f, at, now + Duration::from_millis(100));
    assert_eq!(f.app.rows().len(), rows, "unfolded");
}

#[test]
fn a_drag_in_the_first_of_three_panels_holds_while_the_others_close() {
    let (mut f, ids) = row(185, 3, &[]);
    let first = f.app.frame_map().details[0].area;
    drag_over(&mut f, "yankee88", first.x..first.right());
    assert_eq!(f.app.take_clipboard().as_deref(), Some("yankee88"));
    assert_eq!(f.app.open_task().map(|t| t.id), Some(ids["release"]));
}

#[test]
fn a_new_width_between_two_clicks_brings_no_old_frame_back() {
    let mut f = peeked(150, "alpha");
    let at = word_cell(&mut f, "alpha");
    let now = Instant::now();
    click_and_release(&mut f, at, now);
    f.resize(160, 60);
    f.screen();
    let again = mouse(MouseEventKind::Down(MouseButton::Left), at);
    let later = now + Duration::from_millis(100);
    f.app.handle_mouse(again, later);
    assert_eq!(f.app.frame_map().columns.width, 160);
}

fn wheel_down(f: &mut Fixture, at: (u16, u16), notches: usize) {
    for _ in 0..notches {
        event(f, MouseEventKind::ScrollDown, at, Instant::now());
    }
}

/// Where the list scrolled to, how, and whether the selected row is on screen.
fn list_place(f: &Fixture) -> (usize, bool, bool) {
    let scroll = f.app.scroll();
    let selected = Some(f.app.list().selected());
    let lines = &f.app.frame_map().list.as_ref().unwrap().rows.lines;
    let seen = lines.contains(&selected);
    (scroll.list, scroll.list_free, seen)
}

#[test]
fn a_double_click_on_a_view_brings_no_old_list_scroll_back() {
    let mut f = Fixture::standard().with_size(200, 30).build();
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.extend((0..90).map(|n| task(&format!("filler {n:02}"), f.nudo, None, None)));
    set_tasks(&mut f.app, tasks);
    f.screen();
    let list = f.app.frame_map().list.as_ref().unwrap().rows.area;
    wheel_down(&mut f, (list.x + 2, list.y + 2), 12);
    let screen = f.screen();
    let row = spot_in(&screen, "filler", list.x..list.right());
    click_and_release(&mut f, row, Instant::now());
    let screen = f.screen();
    let all = spot_in(&screen, "All", 0..32);
    double(&mut f, all);
    assert_eq!(list_place(&f), (0, false, true));
}

/// `release` and `docs` open, its notes linking to a task off their way, and the list
/// scrolled by the wheel; with where the link is.
fn linking_notes() -> (Fixture, (u16, u16)) {
    let (mut f, ids) = nested(TREE);
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.extend((0..90).map(|n| task(&format!("filler {n:02}"), f.nudo, None, None)));
    let far = ids["other root"].to_string();
    let docs = tasks.iter_mut().find(|t| t.id == ids["docs"]).unwrap();
    docs.notes_md = format!("see {}", &far[far.len() - 6..]);
    set_tasks(&mut f.app, tasks);
    f.app.set_sidebar(false);
    f.resize(220, 40);
    select(&mut f.app, ids["release"]);
    press(&mut f, KeyCode::Right);
    f.app.highlight_subtask(Some(ids["docs"]));
    press(&mut f, KeyCode::Right);
    let list = f.app.frame_map().list.as_ref().unwrap().rows.area;
    wheel_down(&mut f, (list.x + 2, list.y + 2), 1);
    let map = f.app.frame_map();
    let text = map.text_of(ids["docs"]).expect("the panel of docs");
    let to = LinkTo::Task(ids["other root"]);
    let piece = text
        .links
        .iter()
        .find(|l| l.to == to)
        .expect("a link")
        .first();
    let x = text.inner.x + u16::try_from(piece.from).unwrap();
    let y = text.inner.y + u16::try_from(piece.row).unwrap();
    (f, (x, y))
}

#[test]
fn a_double_click_on_a_link_off_the_way_brings_no_old_list_scroll_back() {
    let (mut once, at) = linking_notes();
    click_and_release(&mut once, at, Instant::now());
    let (mut twice, at) = linking_notes();
    double(&mut twice, at);
    assert!(list_place(&once).2, "the task followed to is in sight");
    assert_eq!(list_place(&twice), list_place(&once));
}

/// The titles wrap once a task opens beside the list, which then scrolls to keep the row
/// clicked in sight: the second click is still on it.
#[test]
fn a_double_click_on_a_row_of_a_scrolled_list_stays_on_it() {
    let scrolled = || {
        let mut f = Fixture::standard().with_size(200, 30).build();
        let mut tasks = f.app.data().tasks().to_vec();
        let long = "word ".repeat(30);
        tasks.extend((0..90).map(|n| task(&format!("filler {n:02} {long}"), f.nudo, None, None)));
        set_tasks(&mut f.app, tasks);
        f.screen();
        let list = f.app.frame_map().list.as_ref().unwrap().rows.area;
        wheel_down(&mut f, (list.x + 2, list.y + 2), 5);
        f.screen();
        let rows = &f.app.frame_map().list.as_ref().unwrap().rows;
        let low = (rows.lines.iter()).rposition(Option::is_some).unwrap();
        let at = (list.x + 6, list.y + u16::try_from(low).unwrap());
        (f, at)
    };
    let (mut once, at) = scrolled();
    click_and_release(&mut once, at, Instant::now());
    let (mut twice, at) = scrolled();
    double(&mut twice, at);
    assert_eq!(twice.app.list().selected(), once.app.list().selected());
    assert_eq!(list_place(&twice), list_place(&once));
}
