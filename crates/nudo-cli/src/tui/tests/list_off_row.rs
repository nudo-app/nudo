//! What acts on the list, from a task of the row that has no room left for it, brings it
//! into sight.

use std::collections::HashMap;

use super::nesting::{TREE, edit, nested};
use super::panels::{delete, drawn, press};
use super::*;
use crate::tui::app::select::LinkTo;
use crate::tui::shared::factory_layout::FactoryLayout;

type Ids = HashMap<&'static str, TaskId>;

/// Three tasks down, with the list off the row and no sidebar.
fn deep() -> (Fixture, Ids) {
    let (mut f, ids) = nested(TREE);
    f.app.set_sidebar(false);
    f.resize(140, 40);
    select(&mut f.app, ids["release"]);
    press(&mut f, KeyCode::Right);
    for id in ["docs", "guide"] {
        f.app.highlight_subtask(Some(ids[id]));
        press(&mut f, KeyCode::Right);
    }
    assert!(f.app.frame_map().list.is_none());
    (f, ids)
}

fn type_in(f: &mut Fixture, text: &str) {
    for c in text.chars() {
        press(f, KeyCode::Char(c));
    }
}

#[test]
fn a_search_shows_the_list_and_esc_puts_everything_back() {
    let (mut f, ids) = deep();
    let panels = ["release", "docs", "guide"];
    assert_eq!(drawn(&f), panels);
    press(&mut f, KeyCode::Char('/'));
    assert!(f.app.frame_map().list.is_some(), "open");
    type_in(&mut f, "release");
    press(&mut f, KeyCode::Down);
    assert!(f.app.frame_map().list.is_some(), "typed");
    press(&mut f, KeyCode::Esc);
    assert_eq!(f.app.focus(), Focus::Detail);
    assert_eq!(f.app.open_task().map(|t| t.id), Some(ids["guide"]));
    assert_eq!(drawn(&f), panels);
    assert_eq!(f.app.detail().path().count(), 3);
    assert!(f.app.frame_map().list.is_none());
}

#[test]
fn enter_in_a_search_opened_off_the_row_stays_in_the_list() {
    let (mut f, _) = deep();
    press(&mut f, KeyCode::Char('/'));
    press(&mut f, KeyCode::Enter);
    assert_eq!(f.app.focus(), Focus::List);
    assert!(f.app.frame_map().list.is_some());
    assert_eq!(f.app.detail().path().count(), 3, "nothing was looked for");
}

#[test]
fn a_search_with_the_list_in_sight_leaves_the_keys_where_they_are() {
    let (mut f, _) = deep();
    press(&mut f, KeyCode::Left);
    press(&mut f, KeyCode::Left);
    assert!(f.app.frame_map().list.is_some() && f.app.focus() == Focus::Detail);
    press(&mut f, KeyCode::Char('/'));
    assert_eq!(f.app.focus(), Focus::Detail);
}

#[test]
fn the_factory_view_brings_the_list_into_sight() {
    let (mut f, _) = deep();
    f.app.set_factory_layout(FactoryLayout::List);
    press(&mut f, KeyCode::Char('f'));
    assert!(f.app.list().factory());
    assert_eq!(f.app.focus(), Focus::List);
    assert!(f.app.frame_map().list.is_some());
}

#[test]
fn esc_after_the_task_was_deleted_goes_to_the_panel_on_its_left() {
    let (mut f, ids) = deep();
    press(&mut f, KeyCode::Char('/'));
    delete(&mut f, &ids, &["guide", "chapter", "section"]);
    press(&mut f, KeyCode::Esc);
    assert_eq!(f.app.focus(), Focus::Detail);
    assert_eq!(f.app.open_task().map(|t| t.id), Some(ids["docs"]));
}

#[test]
fn esc_after_the_task_was_moved_takes_off_the_panels_no_longer_above_it() {
    let (mut f, ids) = deep();
    press(&mut f, KeyCode::Char('/'));
    edit(&mut f.app, ids["guide"], |t| t.parent_id = None);
    f.screen();
    press(&mut f, KeyCode::Esc);
    assert_eq!(drawn(&f), ["guide"]);
    assert_eq!(f.app.detail().path().count(), 1);
}

#[test]
fn esc_links_what_was_written_while_searching() {
    let (mut f, ids) = deep();
    press(&mut f, KeyCode::Char('/'));
    edit(&mut f.app, ids["guide"], |t| {
        t.notes_md = "see 000100".into();
    });
    f.screen();
    press(&mut f, KeyCode::Esc);
    let map = f.app.frame_map();
    let links = &map.text_of(ids["guide"]).expect("the guide").links;
    assert!(links.iter().any(|l| l.to == LinkTo::Task(ids["release"])));
}
