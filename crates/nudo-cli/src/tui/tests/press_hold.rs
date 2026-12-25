//! While the button of the mouse is down the columns stay where they were, and they follow
//! the focus once it is up.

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
    assert!(f.app.scroll_dragging());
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
