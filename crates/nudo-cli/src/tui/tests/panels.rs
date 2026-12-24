//! Several details beside the list: one more for each step down the tree, while they fit.

use std::collections::HashMap;

use super::nesting::{TREE, edit, nested, with_tree};
use super::screens::{assert_screen, standard};
use super::*;
use crate::tui::app::DetailItem;

pub(super) type Ids = HashMap<&'static str, TaskId>;

/// `release` open with the keys on it, in a terminal `width` columns wide without the
/// sidebar.
pub(super) fn open_release(width: u16) -> (Fixture, Ids) {
    let (mut f, ids) = nested(TREE);
    f.app.set_sidebar(false);
    f.resize(width, 40);
    select(&mut f.app, ids["release"]);
    press(&mut f, KeyCode::Right);
    (f, ids)
}

/// A key and the frame after it, as the event loop does.
pub(super) fn press(f: &mut Fixture, code: KeyCode) {
    f.press(code);
    f.screen();
}

/// Highlights `title` in the open task, as the arrows would, and opens it.
pub(super) fn down_to(f: &mut Fixture, ids: &Ids, title: &str) {
    f.app.choose_item(Some(DetailItem::Subtask(ids[title])));
    press(f, KeyCode::Right);
    assert_eq!(open(f), Some(title));
}

pub(super) fn open(f: &Fixture) -> Option<&str> {
    f.app.open_task().map(|t| t.title.as_str())
}

pub(super) fn highlighted(f: &Fixture) -> Option<&str> {
    f.app.detail_subtask().map(|t| t.title.as_str())
}

/// The tasks of the panels of the last frame, left to right.
pub(super) fn drawn(f: &Fixture) -> Vec<&str> {
    let details = f.app.frame_map().details.iter();
    details
        .map(|drawn| f.app.task(drawn.task).unwrap().title.as_str())
        .collect()
}

/// The tasks of the panels, on screen or not.
fn panels(f: &Fixture) -> Vec<&str> {
    let path = f.app.detail().path();
    path.map(|id| f.app.task(id).map_or("gone", |t| t.title.as_str()))
        .collect()
}

#[test]
fn going_down_four_levels_with_room_for_two_shows_the_last_two() {
    let (mut f, ids) = open_release(140);
    assert_eq!(drawn(&f), ["release"]);
    let way = ["release", "docs", "guide", "chapter", "section"];
    for at in 1..way.len() {
        down_to(&mut f, &ids, way[at]);
        assert_eq!(drawn(&f), way[at - 1..=at]);
    }
    for at in (1..way.len()).rev() {
        press(&mut f, KeyCode::Left);
        let above = at - 1;
        assert_eq!(
            (open(&f), highlighted(&f)),
            (Some(way[above]), Some(way[at]))
        );
        assert_eq!(drawn(&f), way[above.saturating_sub(1)..=above]);
        assert_eq!(f.app.focus(), Focus::Detail);
    }
    press(&mut f, KeyCode::Left);
    assert_eq!(f.app.focus(), Focus::List);
    assert_eq!(drawn(&f), ["release"]);
}

#[test]
fn right_on_the_task_open_beside_only_moves_the_keys_to_it() {
    let (mut f, ids) = open_release(185);
    down_to(&mut f, &ids, "docs");
    down_to(&mut f, &ids, "guide");
    f.app.set_detail_scroll(3);
    f.app.focus_panel(ids["docs"]);
    assert_eq!(panels(&f), ["release", "docs", "guide"]);

    // With its subtask highlighted.
    f.app.highlight_subtask(Some(ids["guide"]));
    press(&mut f, KeyCode::Right);
    assert_eq!(open(&f), Some("guide"));
    assert_eq!(drawn(&f), ["release", "docs", "guide"]);
    assert_eq!(selected_title(&f.app).as_deref(), Some("guide"));

    // And with nothing highlighted.
    f.app.focus_panel(ids["release"]);
    f.app.highlight_subtask(None);
    press(&mut f, KeyCode::Right);
    assert_eq!(open(&f), Some("docs"));
    assert_eq!(panels(&f), ["release", "docs", "guide"]);
}

#[test]
fn left_from_a_panel_in_the_middle_closes_it_and_those_on_its_right() {
    let (mut f, ids) = open_release(185);
    down_to(&mut f, &ids, "docs");
    down_to(&mut f, &ids, "guide");
    f.app.focus_panel(ids["docs"]);
    f.screen();
    press(&mut f, KeyCode::Left);
    assert_eq!(panels(&f), ["release"]);
    assert_eq!((open(&f), highlighted(&f)), (Some("release"), Some("docs")));
}

#[test]
fn highlighting_another_subtask_closes_the_panels_on_the_right() {
    let (mut f, ids) = open_release(185);
    down_to(&mut f, &ids, "docs");
    down_to(&mut f, &ids, "guide");
    f.app.focus_panel(ids["release"]);
    f.screen();
    f.app.highlight_subtask(None);
    // ↓ from nothing lands on `docs`, which is what is open beside it.
    press(&mut f, KeyCode::Down);
    assert_eq!(highlighted(&f), Some("docs"));
    assert_eq!(panels(&f), ["release", "docs", "guide"]);
    press(&mut f, KeyCode::Down);
    assert_eq!(highlighted(&f), Some("guide"));
    assert_eq!(panels(&f), ["release"]);
}

#[test]
fn moving_in_the_list_leaves_one_panel() {
    let (mut f, ids) = open_release(185);
    down_to(&mut f, &ids, "docs");
    f.app.focus_panel(ids["release"]);
    f.app.set_focus(Focus::List);
    f.screen();
    assert_eq!(panels(&f), ["release", "docs"]);
    // Onto a task that is on the way: it is opened alone all the same.
    press(&mut f, KeyCode::Down);
    assert_eq!(selected_title(&f.app).as_deref(), Some("docs"));
    assert_eq!(panels(&f), ["docs"]);
}

#[test]
fn a_reload_that_changes_nothing_keeps_every_panel() {
    let (mut f, ids) = open_release(185);
    // `chapter` and `section` are too deep for a row: they are open alone.
    down_to(&mut f, &ids, "guide");
    down_to(&mut f, &ids, "chapter");
    down_to(&mut f, &ids, "section");
    let reload = |f: &mut Fixture| {
        let tasks = f.app.data().tasks().to_vec();
        set_tasks(&mut f.app, tasks);
        f.screen();
    };
    reload(&mut f);
    assert_eq!(panels(&f), ["release", "guide", "chapter", "section"]);
    assert_eq!(open(&f), Some("section"));
    f.app.focus_panel(ids["chapter"]);
    reload(&mut f);
    assert_eq!(panels(&f), ["release", "guide", "chapter", "section"]);
    assert_eq!(open(&f), Some("chapter"));
}

#[test]
fn narrowing_the_terminal_keeps_the_panel_with_the_keys_and_widening_brings_the_rest() {
    let (mut f, ids) = open_release(185);
    down_to(&mut f, &ids, "docs");
    down_to(&mut f, &ids, "guide");
    f.app.focus_panel(ids["docs"]);
    for (width, shown) in [
        (185, &["release", "docs", "guide"][..]),
        (140, &["docs", "guide"]),
        (100, &["docs"]),
        (60, &["docs"]),
        (185, &["release", "docs", "guide"]),
    ] {
        f.resize(width, 40);
        f.screen();
        assert_eq!(drawn(&f), shown, "{width}");
    }
    assert_eq!(open(&f), Some("docs"));
}

#[test]
fn coming_from_the_list_forgets_only_the_origins_off_screen() {
    let (mut f, ids) = open_release(140);
    down_to(&mut f, &ids, "docs");
    down_to(&mut f, &ids, "guide");
    f.app.set_focus(Focus::List);
    press(&mut f, KeyCode::Right);
    assert_eq!(panels(&f), ["docs", "guide"]);
}

#[test]
fn the_draft_of_a_subtask_is_only_in_the_panel_with_the_keys() {
    let (mut f, ids) = open_release(185);
    down_to(&mut f, &ids, "docs");
    press(&mut f, KeyCode::Char('a'));
    type_text(&mut f.app, "brand new");
    let screen = f.screen();
    assert_eq!(screen.matches("brand new").count(), 1, "{screen}");
}

#[test]
fn two_and_three_details_beside_the_list() {
    let (mut f, ids) = with_tree(standard(140, 30), TREE);
    f.app.set_sidebar(false);
    select(&mut f.app, ids["release"]);
    press(&mut f, KeyCode::Right);
    down_to(&mut f, &ids, "docs");
    assert_screen(
        "panels_two",
        "two details, the subtask open on the right marked faintly in the one without the keys",
        &mut f,
    );
    f.resize(185, 30);
    f.screen();
    down_to(&mut f, &ids, "guide");
    assert_screen("panels_three", "three details", &mut f);
}

#[test]
fn a_task_moved_elsewhere_keeps_the_panels_still_above_it() {
    let (mut f, ids) = open_release(185);
    down_to(&mut f, &ids, "docs");
    down_to(&mut f, &ids, "guide");
    let release = ids["release"];
    edit(&mut f.app, ids["guide"], |t| t.parent_id = Some(release));
    f.screen();
    press(&mut f, KeyCode::Left);
    assert_eq!(open(&f), Some("release"));
}
