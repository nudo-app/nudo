//! The dashboard's settings tab: its rows, its keys and what it saves (ADR 0087).

use nudo_core::config::Source;

use super::screens::{assert_screen, standard};
use super::*;
use crate::tui::shared::settings::{Entry, Setting, Snapshot};

fn entry(value: &str, source: Source) -> Entry {
    Entry {
        value: value.into(),
        source,
    }
}

fn snapshot() -> Snapshot {
    Snapshot {
        editable: true,
        theme: entry("default", Source::Default),
        density: entry("compact", Source::File),
        icons: entry("true", Source::Default),
        themes: vec!["default".into(), "mono".into(), "paper".into()],
    }
}

/// The 80x24 fixture with the settings tab open on `snapshot`.
fn opened(snapshot: Snapshot) -> Fixture {
    let mut f = standard(80, 24);
    f.press(KeyCode::Char('p'));
    f.press(KeyCode::Char('4'));
    f.app.set_settings(snapshot);
    f
}

fn save(key: &'static str, value: &str) -> Effect {
    Effect::SaveSetting {
        key,
        value: value.into(),
    }
}

#[test]
fn the_tab_shows_the_rows_with_their_values_and_sources() {
    let mut f = opened(snapshot());
    assert_screen(
        "dashboard_settings",
        "the settings tab at 80x24 with the theme row focused",
        &mut f,
    );
}

#[test]
fn the_icons_row_shows_a_sample_of_the_glyphs() {
    let mut f = opened(snapshot());
    f.press(KeyCode::Char('j'));
    f.press(KeyCode::Down);
    assert_eq!(f.app.dashboard().setting(), Setting::Icons);
    assert_screen(
        "dashboard_settings_icons",
        "the settings tab with the icons row focused: its help and a glyph sample",
        &mut f,
    );
}

#[test]
fn arrows_and_jk_move_the_focus_and_stop_at_the_ends() {
    let mut f = opened(snapshot());
    assert_eq!(f.app.dashboard().setting(), Setting::Theme);
    f.press(KeyCode::Up);
    assert_eq!(f.app.dashboard().setting(), Setting::Theme);
    f.press(KeyCode::Char('j'));
    assert_eq!(f.app.dashboard().setting(), Setting::Density);
    f.press(KeyCode::Down);
    f.press(KeyCode::Down);
    assert_eq!(f.app.dashboard().setting(), Setting::Icons);
    f.press(KeyCode::Char('k'));
    assert_eq!(f.app.dashboard().setting(), Setting::Density);
}

#[test]
fn right_and_left_save_the_next_and_the_previous_theme() {
    let mut f = opened(snapshot());
    assert_eq!(f.press(KeyCode::Right), Some(save("tui.theme", "mono")));
    assert_eq!(f.press(KeyCode::Char('l')), Some(save("tui.theme", "mono")));
    assert_eq!(f.press(KeyCode::Enter), Some(save("tui.theme", "mono")));
    assert_eq!(f.press(KeyCode::Char(' ')), Some(save("tui.theme", "mono")));
    assert_eq!(f.press(KeyCode::Left), Some(save("tui.theme", "paper")));
    assert_eq!(
        f.press(KeyCode::Char('h')),
        Some(save("tui.theme", "paper"))
    );
}

#[test]
fn density_and_icons_save_the_other_value() {
    let mut f = opened(snapshot());
    f.press(KeyCode::Down);
    assert_eq!(
        f.press(KeyCode::Right),
        Some(save("tui.density", "comfortable"))
    );
    f.press(KeyCode::Down);
    assert_eq!(f.press(KeyCode::Enter), Some(save("tui.icons", "false")));
}

#[test]
fn nothing_changes_on_screen_before_the_reload() {
    let mut f = opened(snapshot());
    f.press(KeyCode::Right);
    assert_eq!(f.app.dashboard().settings(), &snapshot());
}

#[test]
fn a_row_fixed_by_the_environment_saves_nothing_and_says_why() {
    let mut fixed = snapshot();
    fixed.theme = entry("default", Source::Env);
    let mut f = opened(fixed);
    assert_eq!(f.press(KeyCode::Right), None);
    let status = f.app.chrome().status().expect("a message");
    assert!(status.text.contains("NUDO_TUI_THEME"), "{}", status.text);
    assert!(f.screen().contains("fixed by NUDO_TUI_THEME"));
}

#[test]
fn without_a_config_file_nothing_can_be_edited() {
    let mut none = snapshot();
    none.editable = false;
    let mut f = opened(none);
    assert_eq!(f.press(KeyCode::Right), None);
    assert!(f.screen().contains("no config file path"));
}

#[test]
fn the_settings_that_arrive_replace_the_ones_shown() {
    let mut f = opened(snapshot());
    let mut next = snapshot();
    next.theme = entry("mono", Source::File);
    f.app.set_settings(next);
    assert!(f.screen().contains("mono"));
    assert_eq!(f.press(KeyCode::Right), Some(save("tui.theme", "paper")));
}

#[test]
fn the_footer_lists_the_tabs_own_keys_only_on_this_tab() {
    let mut f = opened(snapshot());
    assert!(f.screen().contains("move"));
    f.press(KeyCode::Char('1'));
    assert!(!f.screen().contains("move"));
}

#[test]
fn a_theme_that_does_not_load_is_refused_before_anything_is_written() {
    let err = crate::tui::runtime::settings::save("tui.theme", "no-such-theme").unwrap_err();
    assert_eq!(err.code(), "config");
}

#[test]
fn icons_turn_off_with_the_settings_that_arrive() {
    let mut f = opened(snapshot());
    assert!(!f.app.chrome().icons());
    f.app.set_icons(true);
    assert!(f.app.chrome().icons());
    f.app.set_icons(false);
    assert!(!f.app.chrome().icons());
}
