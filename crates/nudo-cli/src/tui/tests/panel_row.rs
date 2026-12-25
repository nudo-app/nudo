//! The list as the first column of the row of panels: it leaves the screen with the columns
//! that do not fit and comes back as ← goes through them.

use std::collections::HashMap;

use super::nesting::{TREE, nested};
use super::panels::{drawn, press};
use super::screens::assert_screen;
use super::*;
use crate::tui::app::frame_map::Nav;

type Ids = HashMap<&'static str, TaskId>;

const WAY: [&str; 5] = ["release", "docs", "guide", "chapter", "section"];

/// The list alone, with `release` selected, in a terminal `width` columns wide.
fn row(width: u16, sidebar: bool) -> (Fixture, Ids) {
    let (mut f, ids) = nested(TREE);
    f.app.set_sidebar(sidebar);
    f.resize(width, 40);
    select(&mut f.app, ids["release"]);
    f.screen();
    (f, ids)
}

/// `→` down the way to `WAY[at]`, the first one from the list.
fn go_right(f: &mut Fixture, ids: &Ids, at: usize) {
    if at > 0 {
        f.app.highlight_subtask(Some(ids[WAY[at]]));
    }
    press(f, KeyCode::Right);
    assert_eq!(f.app.open_task().map(|t| t.id), Some(ids[WAY[at]]));
}

fn list_shown(f: &Fixture) -> bool {
    f.app.frame_map().list.is_some()
}

#[test]
fn the_list_leaves_when_a_column_does_not_fit_and_comes_back_one_left_at_a_time() {
    // Columns for two and for four, with the sidebar's column and without it.
    for (width, sidebar, fit) in [
        (120, false, 2),
        (152, true, 2),
        (185, false, 4),
        (217, true, 4),
    ] {
        let (mut f, ids) = row(width, sidebar);
        for at in 0..WAY.len() {
            go_right(&mut f, &ids, at);
            let columns = at + 2;
            let case = format!("{width} {sidebar} at {}", WAY[at]);
            assert_eq!(list_shown(&f), columns <= fit, "{case}");
            let shown = if columns <= fit { at + 1 } else { fit };
            assert_eq!(drawn(&f), WAY[at + 1 - shown..=at], "{case}");
            assert_eq!(f.app.frame_map().sidebar.is_some(), sidebar, "{case}");
        }
        for at in (0..WAY.len() - 1).rev() {
            press(&mut f, KeyCode::Left);
            let case = format!("{width} {sidebar} back at {}", WAY[at]);
            assert_eq!(
                f.app.open_task().map(|t| t.id),
                Some(ids[WAY[at]]),
                "{case}"
            );
            assert_eq!(list_shown(&f), at + 2 <= fit, "{case}");
            assert!(drawn(&f).contains(&WAY[at]), "{case}");
        }
        press(&mut f, KeyCode::Left);
        assert_eq!(f.app.focus(), Focus::List);
        assert!(list_shown(&f), "{width} {sidebar}");
    }
}

#[test]
fn the_button_of_the_first_panel_goes_to_the_list_and_the_way_stays() {
    let (mut f, ids) = row(140, false);
    for at in 0..WAY.len() {
        go_right(&mut f, &ids, at);
    }
    let (button, nav) = f.app.frame_map().nav.expect("a way back");
    assert_eq!(nav, Nav::List);
    assert_eq!(button.y, f.app.frame_map().details[0].area.y);
    assert!(
        f.app.frame_map().details[0]
            .area
            .contains((button.x, button.y).into())
    );

    click(&mut f.app, (button.x, button.y));
    f.screen();
    assert_eq!(f.app.focus(), Focus::List);
    assert!(list_shown(&f));
    assert_eq!(drawn(&f), WAY[0..2]);
    assert_eq!(f.app.detail().path().count(), WAY.len());

    // Back in, the whole way is there to go through again.
    for task in WAY {
        press(&mut f, KeyCode::Right);
        assert_eq!(f.app.open_task().map(|t| t.id), Some(ids[task]));
    }
    assert_eq!(f.app.detail().path().count(), WAY.len());
    assert!(!list_shown(&f));
}

#[test]
fn a_click_where_the_list_was_acts_on_the_panel_there() {
    let (mut f, ids) = row(140, false);
    f.screen();
    let at = f.app.frame_map().list.as_ref().expect("the list").rows.area;
    for at in 0..3 {
        go_right(&mut f, &ids, at);
    }
    let map = f.app.frame_map();
    assert!(map.list.is_none() && map.header.iter().all(|(a, _)| a.y == 0));
    click(&mut f.app, (at.x + 2, at.y + 1));
    f.screen();
    assert_eq!(f.app.focus(), Focus::Detail);
    assert_eq!(f.app.open_task().map(|t| t.id), Some(ids["release"]));
}

#[test]
fn the_row_without_the_list() {
    let (mut f, ids) = row(140, false);
    for at in 0..3 {
        go_right(&mut f, &ids, at);
    }
    assert_screen(
        "panel_row",
        "three details with the list off screen",
        &mut f,
    );
}
