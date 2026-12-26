//! Choosing the layout of the factory view: the popup of `F` and the button of the list.

use nudo_core::model::StageDef;
use ratatui::crossterm::event::KeyCode;

use super::*;
use crate::tui::app::frame_map::HeaderButton;
use crate::tui::app::{Modal, View};
use crate::tui::components::picker::{Destination, Picker};
use crate::tui::shared::factory_layout::FactoryLayout;

fn status(f: &Fixture) -> &str {
    f.app.chrome().status().map_or("", |s| s.text.as_str())
}

fn popup(f: &Fixture) -> &Picker {
    match f.app.modal() {
        Modal::Pick(picker) => picker,
        other => panic!("no popup: {other:?}"),
    }
}

fn no_popup(f: &Fixture) -> bool {
    !matches!(f.app.modal(), Modal::Pick(_))
}

fn layout(f: &Fixture) -> FactoryLayout {
    f.app.list().factory_layout()
}

/// Where the button `which` was drawn last.
fn button(f: &Fixture, which: HeaderButton) -> Option<(u16, u16)> {
    (f.app.frame_map().header.iter())
        .find(|(_, b)| *b == which)
        .map(|(rect, _)| (rect.x, rect.y))
}

#[test]
fn shift_f_opens_on_the_layout_in_use_and_enter_applies_it_and_turns_the_factory_on() {
    let mut f = fixture();
    assert_eq!(f.press(KeyCode::Char('F')), None);
    assert_eq!(
        popup(&f).selected(),
        Some(Destination::FactoryLayout(FactoryLayout::Auto))
    );
    f.press(KeyCode::Down);
    f.press(KeyCode::Down);
    assert_eq!(f.press(KeyCode::Enter), None);
    assert!(no_popup(&f));
    assert_eq!(layout(&f), FactoryLayout::Kanban);
    assert!(f.app.list().factory());
    assert_eq!(status(&f), "Factory view: kanban");
    f.screen();
    assert!(f.app.frame_map().board.is_some());

    // It opens again on the new one, and the list is one step up.
    f.press(KeyCode::Char('F'));
    assert_eq!(
        popup(&f).selected(),
        Some(Destination::FactoryLayout(FactoryLayout::Kanban))
    );
    f.press(KeyCode::Up);
    f.press(KeyCode::Enter);
    assert_eq!(layout(&f), FactoryLayout::List);
    assert!(f.app.list().factory(), "it stays on");
    f.screen();
    assert!(f.app.frame_map().board.is_none());
}

#[test]
fn escape_changes_nothing() {
    let mut f = fixture();
    f.press(KeyCode::Char('F'));
    f.press(KeyCode::Down);
    f.press(KeyCode::Esc);
    assert!(no_popup(&f));
    assert_eq!(layout(&f), FactoryLayout::Auto);
    assert!(!f.app.list().factory_wanted());
}

#[test]
fn choosing_a_layout_ends_the_search() {
    let mut f = fixture();
    f.app.set_filter("a".into());
    f.press(KeyCode::Char('F'));
    assert_eq!(f.app.search().filter(), "a", "not until one is chosen");
    f.press(KeyCode::Enter);
    assert!(f.app.list().factory());
    assert_eq!(f.app.search().filter(), "");
}

#[test]
fn without_a_factory_shift_f_says_what_f_says() {
    let mut f = fixture();
    for view in [View::Today, View::Upcoming, View::All] {
        f.app.open_view(view);
        f.press(KeyCode::Char('F'));
        assert!(no_popup(&f), "{view:?}");
        assert!(status(&f).contains("per project"), "{view:?}");
    }
    set_stages(&mut f.app, &[("nudo", StageDef::MANDATORY.to_vec())]);
    f.app.open_view(View::Project(f.nudo));
    f.press(KeyCode::Char('F'));
    assert!(no_popup(&f));
    assert!(status(&f).contains("p › 4 Factory"));
}

#[test]
fn a_factory_removed_under_the_popup_leaves_the_layout_as_it_was() {
    let mut f = fixture();
    f.press(KeyCode::Char('F'));
    f.press(KeyCode::Down);
    set_stages(&mut f.app, &[("nudo", StageDef::MANDATORY.to_vec())]);
    // The names stay after new data.
    assert!(f.screen().contains("kanban"));
    f.press(KeyCode::Enter);
    assert_eq!(layout(&f), FactoryLayout::Auto);
    assert!(!f.app.list().factory_wanted());
    assert!(status(&f).contains("p › 4 Factory"));
}

#[test]
fn the_button_comes_with_the_factory_names_the_layout_and_opens_the_popup() {
    let mut f = Fixture::standard().with_size(120, 24).build();
    f.screen();
    assert_eq!(button(&f, HeaderButton::FactoryLayout), None);
    f.press(KeyCode::Char('f'));
    for (choice, name) in [
        (FactoryLayout::Auto, " auto "),
        (FactoryLayout::List, " list "),
        (FactoryLayout::Kanban, " kanban "),
    ] {
        f.app.set_factory_layout(choice);
        assert!(f.screen().contains(name), "{choice:?}");
        assert!(button(&f, HeaderButton::FactoryLayout).is_some());
    }
    let spot = button(&f, HeaderButton::FactoryLayout).expect("the button");
    assert_eq!(click(&mut f.app, spot), None);
    assert_eq!(
        popup(&f).selected(),
        Some(Destination::FactoryLayout(FactoryLayout::Kanban))
    );
    f.press(KeyCode::Esc);

    f.press(KeyCode::Char('f'));
    f.screen();
    assert_eq!(button(&f, HeaderButton::FactoryLayout), None);
}

#[test]
fn with_icons_the_button_keeps_the_name_beside_its_icon() {
    let mut f = Fixture::standard().with_icons().with_size(120, 24).build();
    f.press(KeyCode::Char('f'));
    let screen = f.screen();
    assert!(screen.contains("\u{f0db} auto [F]"), "{screen}");
}
