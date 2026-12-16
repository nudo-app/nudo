//! The dashboard's settings tab: its rows, its keys and what it saves (ADR 0087).

use nudo_core::config::Source;

use super::screens::{assert_screen, standard};
use super::*;
use crate::error::Error;
use crate::tui::app::{DashboardTab, InputKind, Modal};
use crate::tui::components::picker::Destination;
use crate::tui::runtime::write;
use crate::tui::shared::settings::{Entry, RemoteRow, Setting, Snapshot, ThemeChoice};

fn entry(value: &str, source: Source) -> Entry {
    Entry {
        value: value.into(),
        source,
    }
}

pub(super) fn snapshot() -> Snapshot {
    Snapshot {
        editable: true,
        theme: entry("default", Source::Default),
        density: entry("compact", Source::File),
        background: entry("terminal", Source::Default),
        icons: entry("", Source::Default),
        icons_detected: true,
        key_hints: entry("true", Source::Default),
        top_margin: entry("", Source::Default),
        top_margin_detected: false,
        lang: entry("", Source::Default),
        server: entry("http://127.0.0.1:8443", Source::Default),
        server_local: true,
        remotes: Vec::new(),
        backup_enabled: entry("true", Source::Default),
        backup_dir: entry("", Source::Default),
        author: entry("", Source::Default),
        author_default: "Ada Lovelace".into(),
        autostart: entry("true", Source::Default),
        backup_keep: entry("10", Source::Default),
        backup_days: entry("30", Source::Default),
        backup_delay: entry("300", Source::Default),
        themes: vec!["default".into(), "mono".into(), "paper".into()],
    }
}

/// The 80x30 fixture with the settings tab open on `snapshot`.
fn opened(snapshot: Snapshot) -> Fixture {
    let mut f = standard(80, 30);
    f.press(KeyCode::Char('p'));
    f.press(KeyCode::Char('1'));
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
    focus(&mut f, Setting::Theme);
    assert_screen(
        "dashboard_settings",
        "the settings tab at 80x30 with the theme row focused",
        &mut f,
    );
}

#[test]
fn the_theme_row_shows_a_preview_of_the_theme() {
    let mut f = standard(80, 42);
    f.press(KeyCode::Char('p'));
    f.press(KeyCode::Char('1'));
    f.app.set_settings(snapshot());
    focus(&mut f, Setting::Theme);
    assert_screen(
        "dashboard_settings_theme_preview",
        "the settings tab at 80x42 with the theme row focused: its help and the preview",
        &mut f,
    );
}

#[test]
fn the_preview_shows_only_with_room_and_only_for_the_theme_row() {
    let sample = "A task due today";
    let mut f = standard(80, 42);
    f.press(KeyCode::Char('p'));
    f.press(KeyCode::Char('1'));
    f.app.set_settings(snapshot());
    focus(&mut f, Setting::Theme);
    assert!(f.screen().contains(sample));
    f.press(KeyCode::Down);
    assert_eq!(f.app.dashboard().setting(), Setting::Background);
    assert!(!f.screen().contains(sample));
    // With the help in place, the 28 rows of the terminal leave the preview 3.
    let mut small = standard(80, 28);
    small.press(KeyCode::Char('p'));
    small.press(KeyCode::Char('1'));
    small.app.set_settings(snapshot());
    focus(&mut small, Setting::Theme);
    assert!(small.screen().contains("The colours of the TUI."));
    assert!(!small.screen().contains("A normal task"));
}

/// The settings tab with `value` in the Background row, for a terminal `theme` draws on.
fn background_row(value: &str, theme: crate::tui::shared::theme::Theme, loaded: &str) -> Fixture {
    use nudo_core::config::Background;
    let mut snapshot = snapshot();
    snapshot.background = entry(value, Source::File);
    let mut f = opened(snapshot);
    let loaded = crate::theme::load(None, crate::theme::Source::Name(loaded)).unwrap();
    let ground = Background::parse(value).unwrap();
    f.app
        .set_theme(crate::tui::shared::theme::Theme::for_terminal(
            theme, &loaded, ground,
        ));
    focus(&mut f, Setting::Background);
    f
}

#[test]
fn the_background_row_says_why_the_themes_cannot_be_painted() {
    use crate::tui::shared::theme::Theme;
    let (no_truecolor, no_own) = (
        fl!("tui-settings-background-no-truecolor-note"),
        fl!("tui-settings-background-no-own-note"),
    );
    // Without 24-bit colour, even a theme with a background of its own is not painted.
    let mut f = background_row("theme", Theme::new(false, false), "catppuccin-mocha");
    assert!(f.screen().contains(&no_truecolor), "{}", f.screen());
    assert!(f.screen().contains("The background the TUI is drawn on"));
    // With it, a theme that has none is not either.
    let mut f = background_row("theme", Theme::new(false, true), "mono");
    assert!(f.screen().contains(&no_own), "{}", f.screen());
    assert!(!f.screen().contains(&no_truecolor));
    // Painted: no note. And with the terminal's background asked for, none either.
    let mut f = background_row("theme", Theme::new(false, true), "catppuccin-mocha");
    assert!(!f.screen().contains(&no_own) && !f.screen().contains(&no_truecolor));
    assert!(f.screen().contains(&fl!("tui-settings-background-theme")));
    let mut f = background_row("terminal", Theme::new(false, false), "default");
    assert!(!f.screen().contains(&no_own) && !f.screen().contains(&no_truecolor));
    assert!(
        f.screen()
            .contains(&fl!("tui-settings-background-terminal"))
    );
}

#[test]
fn the_background_row_steps_between_the_two_and_saves_like_the_theme() {
    let mut f = opened(snapshot());
    focus(&mut f, Setting::Background);
    assert_eq!(
        f.press(KeyCode::Right),
        Some(save("tui.background", "theme"))
    );
}

#[test]
fn the_icons_row_shows_a_sample_of_the_glyphs() {
    let mut f = opened(snapshot());
    assert_eq!(f.app.dashboard().setting(), Setting::Icons);
    assert_screen(
        "dashboard_settings_icons",
        "the settings tab with the icons row focused: its help and a glyph sample",
        &mut f,
    );
}

#[test]
fn the_arrows_move_the_focus_and_stop_at_the_ends_and_j_k_do_not() {
    let mut f = opened(snapshot());
    assert_eq!(f.app.dashboard().setting(), Setting::Icons);
    f.press(KeyCode::Up);
    assert_eq!(f.app.dashboard().setting(), Setting::Icons);
    f.press(KeyCode::Char('j'));
    assert_eq!(f.app.dashboard().setting(), Setting::Icons);
    f.press(KeyCode::Down);
    assert_eq!(f.app.dashboard().setting(), Setting::Theme);
    f.press(KeyCode::Down);
    for _ in 0..Setting::ALL.len() {
        f.press(KeyCode::Down);
    }
    assert_eq!(f.app.dashboard().setting(), Setting::Autostart);
    f.press(KeyCode::Char('k'));
    assert_eq!(f.app.dashboard().setting(), Setting::Autostart);
    f.press(KeyCode::Up);
    assert_eq!(f.app.dashboard().setting(), Setting::BackupDelay);
}

#[test]
fn right_and_left_save_the_next_and_the_previous_theme_and_h_l_do_not() {
    let mut f = opened(snapshot());
    focus(&mut f, Setting::Theme);
    assert_eq!(f.press(KeyCode::Right), Some(save("tui.theme", "mono")));
    assert_eq!(f.press(KeyCode::Char('l')), None);
    assert_eq!(f.press(KeyCode::Char(' ')), Some(save("tui.theme", "mono")));
    assert_eq!(f.press(KeyCode::Left), Some(save("tui.theme", "paper")));
    assert_eq!(f.press(KeyCode::Char('h')), None);
}

/// The snapshot with three themes that load, the first in use, to preview them: the default
/// one, which follows the terminal, a dark one and a light one.
fn themed() -> Snapshot {
    let choice = |name: &str| ThemeChoice {
        name: name.into(),
        loaded: Some(crate::theme::load(None, crate::theme::Source::Name(name)).unwrap()),
    };
    Snapshot {
        themes: ["default", "catppuccin-mocha", "catppuccin-latte"]
            .map(choice)
            .into(),
        ..snapshot()
    }
}

/// The settings tab on the Theme row of `snapshot`, with the list of themes open.
fn picking(snapshot: Snapshot) -> Fixture {
    let mut f = standard(80, 42);
    f.press(KeyCode::Char('p'));
    f.press(KeyCode::Char('1'));
    f.app.set_settings(snapshot);
    focus(&mut f, Setting::Theme);
    assert_eq!(f.press(KeyCode::Enter), None);
    assert!(matches!(f.app.modal(), Modal::Pick(p) if p.previews()));
    f
}

#[test]
fn enter_on_the_theme_row_opens_the_list_on_the_theme_in_use_with_a_mark_for_its_mode() {
    let mut f = picking(themed());
    let screen = f.screen();
    assert!(screen.contains("◐ default"), "{screen}");
    assert!(screen.contains("◐ catppuccin-mocha"), "{screen}");
    assert!(screen.contains("◑ catppuccin-latte"), "{screen}");
    assert!(screen.contains(&fl!("tui-picker-theme-note")), "{screen}");
    let Modal::Pick(picker) = f.app.modal() else {
        panic!("a picker");
    };
    assert_eq!(picker.selected(), Some(Destination::Theme(0)));
    assert!(!f.app.modal().dims_behind());
    // The arrows still step through the values, so that the keys did not change.
    f.press(KeyCode::Esc);
    assert_eq!(
        f.press(KeyCode::Right),
        Some(save("tui.theme", "catppuccin-mocha"))
    );
}

#[test]
fn the_list_of_themes_leaves_the_preview_in_sight_and_lit() {
    let mut f = picking(themed());
    let screen = f.screen();
    assert!(screen.contains("A task due today"), "{screen}");
    assert_screen(
        "dashboard_settings_theme_picker",
        "the list of themes over the settings tab at 80x42, with the preview below it",
        &mut f,
    );
}

#[test]
fn moving_through_the_themes_previews_each_and_esc_puts_the_original_back() {
    let mut f = picking(themed());
    assert!(f.app.chrome().preview().is_none());
    f.press(KeyCode::Down);
    assert!(f.app.take_retheme());
    let mocha = crate::theme::load(None, crate::theme::Source::Name("catppuccin-mocha")).unwrap();
    assert_eq!(f.app.chrome().preview(), Some(&mocha));
    // Moving off and on again, and typing, preview what is selected.
    f.press(KeyCode::Up);
    assert!(f.app.chrome().preview().is_some_and(|l| l != &mocha));
    for c in "latte".chars() {
        f.press(KeyCode::Char(c));
    }
    let latte = crate::theme::load(None, crate::theme::Source::Name("catppuccin-latte")).unwrap();
    assert_eq!(f.app.chrome().preview(), Some(&latte));
    f.app.take_retheme();
    assert_eq!(f.press(KeyCode::Esc), None);
    assert!(matches!(f.app.modal(), Modal::None));
    assert!(f.app.chrome().preview().is_none());
    assert!(f.app.take_retheme());
    assert_eq!(f.app.dashboard().settings().theme.value, "default");
}

#[test]
fn enter_saves_the_theme_selected_and_the_one_in_use_saves_nothing() {
    let mut f = picking(themed());
    f.press(KeyCode::Down);
    f.press(KeyCode::Down);
    assert_eq!(
        f.press(KeyCode::Enter),
        Some(save("tui.theme", "catppuccin-latte"))
    );
    assert!(matches!(f.app.modal(), Modal::None));
    // It stays drawn until the reload of the config brings it.
    assert!(f.app.chrome().preview().is_some());
    let mut reloaded = themed();
    reloaded.theme = entry("catppuccin-latte", Source::File);
    f.app.set_settings(reloaded);
    assert!(f.app.chrome().preview().is_none());

    let mut f = picking(themed());
    assert_eq!(f.press(KeyCode::Enter), None);
    assert!(matches!(f.app.modal(), Modal::None));
    assert!(f.app.chrome().preview().is_none());
}

#[test]
fn the_list_of_themes_filters_as_one_types() {
    let mut f = picking(themed());
    for c in "lat".chars() {
        f.press(KeyCode::Char(c));
    }
    let Modal::Pick(picker) = f.app.modal() else {
        panic!("a picker");
    };
    assert_eq!(
        picker.matches(),
        [(Destination::Theme(2), "◑ catppuccin-latte".to_string())]
    );
    f.press(KeyCode::Char('z'));
    let Modal::Pick(picker) = f.app.modal() else {
        panic!("a picker");
    };
    assert_eq!(picker.selected(), None);
    assert!(f.app.chrome().preview().is_none());
}

fn themed_without_mocha() -> Snapshot {
    let mut fewer = themed();
    fewer.themes.remove(1);
    fewer
}

#[test]
fn a_reload_with_the_list_open_keeps_the_preview_and_names_the_themes_again() {
    let mut f = picking(themed());
    f.press(KeyCode::Down);
    let before = f.app.chrome().preview().cloned();
    assert!(before.is_some());
    // The themes folder changed: the dark theme is gone from the list.
    f.app.set_settings(themed_without_mocha());
    // The selection is on the theme that took its place, and that one is previewed.
    let latte = crate::theme::load(None, crate::theme::Source::Name("catppuccin-latte")).unwrap();
    assert_eq!(f.app.chrome().preview(), Some(&latte));
    // A reload that changes nothing keeps it.
    f.app.set_settings(themed_without_mocha());
    assert_eq!(f.app.chrome().preview(), Some(&latte));
    assert!(matches!(f.app.modal(), Modal::Pick(_)));
    assert!(f.screen().contains("◑ catppuccin-latte"));
}

#[test]
fn a_theme_fixed_by_the_environment_does_not_open_the_list() {
    let mut fixed = themed();
    fixed.theme = entry("default", Source::Env);
    let mut f = opened(fixed);
    focus(&mut f, Setting::Theme);
    assert_eq!(f.press(KeyCode::Enter), None);
    assert!(matches!(f.app.modal(), Modal::None));
    assert!(f.app.chrome().status().is_some());
}

#[test]
fn density_and_icons_save_the_other_value() {
    let mut f = opened(snapshot());
    assert_eq!(f.press(KeyCode::Enter), Some(save("tui.icons", "true")));
    assert_eq!(f.press(KeyCode::Left), Some(save("tui.icons", "false")));
    focus(&mut f, Setting::Density);
    assert_eq!(
        f.press(KeyCode::Right),
        Some(save("tui.density", "comfortable"))
    );
}

#[test]
fn icons_go_back_to_automatic_and_say_what_was_detected() {
    let mut set = snapshot();
    set.icons = entry("false", Source::File);
    let mut f = opened(set);
    assert_eq!(f.press(KeyCode::Right), Some(save("tui.icons", "")));
    let mut auto = snapshot();
    auto.icons_detected = false;
    let mut f = opened(auto);
    assert!(f.screen().contains("Automatic (off)"), "{}", f.screen());
    let mut f = opened(snapshot());
    assert!(f.screen().contains("Automatic (on)"));
}

#[test]
fn icons_fixed_by_the_environment_have_no_automatic() {
    let mut fixed = snapshot();
    fixed.icons = entry("true", Source::Env);
    let mut f = opened(fixed);
    assert_eq!(f.press(KeyCode::Right), None);
    assert!(f.screen().contains("fixed by NUDO_TUI_ICONS"));
}

#[test]
fn the_top_margin_goes_from_automatic_to_on_to_off_and_back() {
    let mut f = opened(snapshot());
    focus(&mut f, Setting::TopMargin);
    assert!(f.screen().contains("Top margin"));
    assert!(f.screen().contains("Automatic (off)"), "{}", f.screen());
    assert!(f.screen().contains("Warp"), "its help says where it is on");
    assert_eq!(
        f.press(KeyCode::Right),
        Some(save("tui.top_margin", "true"))
    );
    assert_eq!(
        f.press(KeyCode::Left),
        Some(save("tui.top_margin", "false"))
    );
    let mut set = snapshot();
    set.top_margin = entry("false", Source::File);
    let mut f = opened(set);
    focus(&mut f, Setting::TopMargin);
    assert_eq!(f.press(KeyCode::Right), Some(save("tui.top_margin", "")));
    let mut warp = snapshot();
    warp.top_margin_detected = true;
    let mut f = opened(warp);
    focus(&mut f, Setting::TopMargin);
    assert!(f.screen().contains("Automatic (on)"));
}

#[test]
fn a_top_margin_fixed_by_the_environment_has_no_automatic() {
    let mut fixed = snapshot();
    fixed.top_margin = entry("true", Source::Env);
    let mut f = opened(fixed);
    focus(&mut f, Setting::TopMargin);
    assert_eq!(f.press(KeyCode::Right), None);
    assert!(f.screen().contains("fixed by NUDO_TUI_TOP_MARGIN"));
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
    focus(&mut f, Setting::Theme);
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
    focus(&mut f, Setting::Theme);
    assert_eq!(f.press(KeyCode::Right), Some(save("tui.theme", "paper")));
}

#[test]
fn the_footer_lists_the_tabs_own_keys_only_on_this_tab() {
    let mut f = opened(snapshot());
    assert!(f.screen().contains("navigate"));
    f.press(KeyCode::Char('2'));
    assert!(!f.screen().contains("navigate"));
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

/// Presses `down` until `setting` has the focus.
fn focus(f: &mut Fixture, setting: Setting) {
    for _ in 0..Setting::ALL.len() {
        if f.app.dashboard().setting() == setting {
            return;
        }
        f.press(KeyCode::Down);
    }
    assert_eq!(f.app.dashboard().setting(), setting);
}

#[test]
fn key_hints_save_the_other_value() {
    let mut f = opened(snapshot());
    focus(&mut f, Setting::KeyHints);
    assert_eq!(
        f.press(KeyCode::Char(' ')),
        Some(save("tui.key_hints", "false"))
    );
}

#[test]
fn a_toggle_fixed_by_the_environment_saves_nothing() {
    let mut fixed = snapshot();
    fixed.key_hints = entry("true", Source::Env);
    let mut f = opened(fixed);
    focus(&mut f, Setting::KeyHints);
    assert_eq!(f.press(KeyCode::Char(' ')), None);
    let status = f.app.chrome().status().expect("a message");
    assert!(
        status.text.contains("NUDO_TUI_KEY_HINTS"),
        "{}",
        status.text
    );
}

#[test]
fn the_toggles_apply_to_the_app_and_only_the_main_footer_loses_its_hints() {
    let mut f = opened(snapshot());
    assert!(f.screen().contains("navigate"));
    f.app.set_key_hints(false);
    assert!(!f.app.chrome().key_hints());
    assert!(
        f.screen().contains("navigate"),
        "the dashboard keeps its keys"
    );
    f.press(KeyCode::Char('p'));
    assert!(!f.screen().contains("navigate"), "no footer hints");
}

#[test]
fn the_toggles_show_their_help_when_focused() {
    let mut f = opened(snapshot());
    focus(&mut f, Setting::KeyHints);
    assert!(f.screen().contains("Shows at the bottom the keys"));
}

fn open_server_input(f: &mut Fixture) {
    focus(f, Setting::Server);
    assert_eq!(f.press(KeyCode::Enter), None);
}

fn server_input(f: &Fixture) -> Option<&crate::tui::app::Input> {
    match f.app.modal() {
        Modal::Input(input) if input.kind == InputKind::ServerUrl => Some(input),
        _ => None,
    }
}

#[test]
fn enter_on_the_server_row_opens_an_input_with_the_url() {
    let mut f = opened(snapshot());
    open_server_input(&mut f);
    assert_eq!(
        server_input(&f).unwrap().field.text(),
        "http://127.0.0.1:8443"
    );
    assert!(f.screen().contains("Server URL"));
}

#[test]
fn the_other_keys_do_not_open_it_nor_save_anything() {
    let mut f = opened(snapshot());
    focus(&mut f, Setting::Server);
    for code in [
        KeyCode::Right,
        KeyCode::Left,
        KeyCode::Char(' '),
        KeyCode::Char('l'),
    ] {
        assert_eq!(f.press(code), None);
        assert!(server_input(&f).is_none());
    }
}

#[test]
fn confirming_the_input_sends_the_trimmed_url_and_an_empty_one_sends_nothing() {
    let mut f = opened(snapshot());
    open_server_input(&mut f);
    for _ in 0..30 {
        f.press(KeyCode::Backspace);
    }
    assert_eq!(f.press(KeyCode::Enter), None);
    assert!(server_input(&f).is_none(), "an empty input only closes");
    open_server_input(&mut f);
    for _ in 0..30 {
        f.press(KeyCode::Backspace);
    }
    for c in "  http://example.org:9000/ ".chars() {
        f.press(KeyCode::Char(c));
    }
    assert_eq!(
        f.press(KeyCode::Enter),
        Some(Effect::SaveServer {
            url: "http://example.org:9000/".into()
        })
    );
    assert!(
        server_input(&f).is_none(),
        "the input closes while it is checked"
    );
}

#[test]
fn esc_closes_the_input_and_sends_nothing() {
    let mut f = opened(snapshot());
    open_server_input(&mut f);
    assert_eq!(f.press(KeyCode::Esc), None);
    assert!(server_input(&f).is_none());
}

#[test]
fn a_server_that_is_refused_reopens_the_input_as_typed_with_the_reason() {
    let mut f = opened(snapshot());
    let effect = Effect::SaveServer {
        url: "http://nope:1".into(),
    };
    let pending = write::begin(&mut f.app, &effect);
    let why = Err(Error::Unreachable(
        "nothing answers at http://nope:1".into(),
    ));
    assert!(write::finish(&mut f.app, &pending, why, effect.writes()).is_none());
    assert_eq!(server_input(&f).unwrap().field.text(), "http://nope:1");
    let status = f.app.chrome().status().expect("the reason");
    assert!(status.error);
    assert!(status.text.contains("nothing answers"), "{}", status.text);
}

#[test]
fn a_server_that_passes_says_it_applies_on_restart() {
    let mut f = opened(snapshot());
    let effect = Effect::SaveServer {
        url: "http://ok:1".into(),
    };
    let pending = write::begin(&mut f.app, &effect);
    let done = Ok(crate::tui::runtime::effect::EffectResult {
        feedback: Some(crate::tui::runtime::effect::Feedback::ServerSaved),
        ..Default::default()
    });
    assert!(write::finish(&mut f.app, &pending, done, effect.writes()).is_none());
    assert!(server_input(&f).is_none());
    let status = f.app.chrome().status().expect("a message");
    assert!(!status.error);
    assert!(status.text.contains("restart nudo"), "{}", status.text);
}

#[test]
fn a_server_fixed_by_the_environment_or_without_a_file_opens_no_input() {
    let mut fixed = snapshot();
    fixed.server = entry("http://127.0.0.1:8443", Source::Env);
    let mut f = opened(fixed);
    open_server_input(&mut f);
    assert!(server_input(&f).is_none());
    let status = f.app.chrome().status().expect("a message");
    assert!(status.text.contains("NUDO_SERVER"), "{}", status.text);

    let mut none = snapshot();
    none.editable = false;
    let mut f = opened(none);
    open_server_input(&mut f);
    assert!(server_input(&f).is_none());
}

#[test]
fn the_server_row_shows_local_or_the_url_and_its_help() {
    let mut f = opened(snapshot());
    assert!(!f.screen().contains("http://127.0.0.1:8443"));
    focus(&mut f, Setting::Server);
    let screen = f.screen();
    assert!(screen.contains("‹ Local ›"), "{screen}");
    assert!(screen.contains("checked before it is saved"), "{screen}");
    f.app.set_settings(Snapshot {
        server: entry("https://host.example:7878", Source::File),
        server_local: false,
        remotes: vec![remote("https://host.example:7878", true)],
        ..snapshot()
    });
    assert!(f.screen().contains("https://host.example:7878"));
}

fn backup_input(f: &Fixture) -> Option<&crate::tui::app::Input> {
    match f.app.modal() {
        Modal::Input(input) if input.kind == InputKind::BackupDir => Some(input),
        _ => None,
    }
}

fn type_text(f: &mut Fixture, text: &str) {
    for _ in 0..40 {
        f.press(KeyCode::Backspace);
    }
    for c in text.chars() {
        f.press(KeyCode::Char(c));
    }
}

#[test]
fn enter_on_the_backups_row_of_a_local_server_opens_an_input_with_the_folder() {
    let mut snap = snapshot();
    snap.backup_dir = entry("~/nudo-backups", Source::File);
    let mut f = opened(snap);
    f.app.set_server_is_local(true);
    focus(&mut f, Setting::BackupDir);
    assert!(f.screen().contains("~/nudo-backups"));
    assert!(f.screen().contains("Empty goes back to backups/"));
    assert_eq!(f.press(KeyCode::Enter), None);
    assert_eq!(backup_input(&f).unwrap().field.text(), "~/nudo-backups");
    assert!(f.screen().contains("Backups folder"));
}

#[test]
fn the_backups_input_sends_what_was_typed_and_an_empty_text_too() {
    let mut f = opened(snapshot());
    f.app.set_server_is_local(true);
    focus(&mut f, Setting::BackupDir);
    f.press(KeyCode::Enter);
    type_text(&mut f, " /var/backups ");
    assert_eq!(
        f.press(KeyCode::Enter),
        Some(Effect::SaveBackupDir {
            dir: "/var/backups".into()
        })
    );
    f.press(KeyCode::Enter);
    type_text(&mut f, "");
    assert_eq!(
        f.press(KeyCode::Enter),
        Some(Effect::SaveBackupDir { dir: String::new() }),
        "an empty text goes back to the default"
    );
}

#[test]
fn the_unset_backups_row_shows_the_default() {
    let mut f = opened(snapshot());
    f.app.set_server_is_local(true);
    assert!(f.screen().contains("backups/ next to the database"));
}

#[test]
fn a_backups_folder_that_is_refused_reopens_the_input_with_the_reason() {
    let mut f = opened(snapshot());
    let effect = Effect::SaveBackupDir {
        dir: "relative/x".into(),
    };
    let pending = write::begin(&mut f.app, &effect);
    let why = Err(Error::Config("relative/x is not an absolute path.".into()));
    assert!(write::finish(&mut f.app, &pending, why, effect.writes()).is_none());
    assert_eq!(backup_input(&f).unwrap().field.text(), "relative/x");
    let status = f.app.chrome().status().expect("the reason");
    assert!(status.error);
    assert!(status.text.contains("absolute"), "{}", status.text);
}

#[test]
fn a_saved_backups_folder_says_what_happened_to_the_local_server() {
    use crate::autostart::Applied;
    use crate::tui::runtime::effect::{EffectResult, Feedback};
    for (applied, expected) in [
        (Applied::Restarted, "restarted"),
        (Applied::RestartYourself, "restart the local nudod yourself"),
        (Applied::NotRunning, "apply when nudod starts"),
    ] {
        let mut f = opened(snapshot());
        let effect = Effect::SaveBackupDir { dir: "/x".into() };
        let pending = write::begin(&mut f.app, &effect);
        let done = Ok(EffectResult {
            feedback: Some(Feedback::ServerRestarted(applied)),
            ..Default::default()
        });
        assert!(write::finish(&mut f.app, &pending, done, effect.writes()).is_none());
        assert!(backup_input(&f).is_none());
        let status = f.app.chrome().status().expect("a message");
        assert!(!status.error);
        assert!(status.text.contains(expected), "{}", status.text);
    }
}

const A: &str = "https://a.test:7878";
const B: &str = "https://b.test:7878";

fn remote(url: &str, paired: bool) -> RemoteRow {
    RemoteRow {
        url: url.into(),
        paired,
    }
}

/// Local in use, with the remote servers A and B kept, on the Server row.
fn with_two_remotes() -> Fixture {
    let mut f = opened(Snapshot {
        remotes: vec![remote(A, true), remote(B, false)],
        ..snapshot()
    });
    focus(&mut f, Setting::Server);
    f
}

fn switch(url: &str) -> Effect {
    Effect::SwitchServer { url: url.into() }
}

#[test]
fn the_arrows_go_through_local_and_each_remote_and_wrap() {
    let mut f = with_two_remotes();
    assert!(f.screen().contains("‹ Local  1/3 ›"), "{}", f.screen());
    assert_eq!(f.press(KeyCode::Right), Some(switch(A)));
    assert!(f.screen().contains(&format!("{A}  2/3")), "{}", f.screen());
    assert_eq!(f.press(KeyCode::Right), Some(switch(B)));
    assert_eq!(f.press(KeyCode::Right), Some(Effect::UseLocalServer));
    assert_eq!(f.press(KeyCode::Left), Some(switch(B)));
    assert_eq!(f.press(KeyCode::Left), Some(switch(A)));
    assert_eq!(f.press(KeyCode::Char(' ')), Some(switch(B)));
}

#[test]
fn from_a_remote_in_use_the_arrow_goes_to_local_or_the_other_remote() {
    let mut f = opened(Snapshot {
        server: entry(A, Source::File),
        server_local: false,
        remotes: vec![remote(A, true)],
        ..snapshot()
    });
    focus(&mut f, Setting::Server);
    assert!(f.screen().contains(&format!("‹ {A} ›")));
    for code in [KeyCode::Right, KeyCode::Left, KeyCode::Char(' ')] {
        assert_eq!(f.press(code), Some(Effect::UseLocalServer), "{code:?}");
        f.app.set_server_cursor(Some(A.into()));
    }
}

#[test]
fn a_remote_that_fails_stays_under_the_cursor_and_the_next_arrow_skips_it() {
    let mut f = with_two_remotes();
    assert_eq!(f.press(KeyCode::Right), Some(switch(A)));
    let effect = Effect::SwitchServer { url: A.into() };
    let pending = write::begin(&mut f.app, &effect);
    let why = Err(Error::Unreachable(format!("nothing answers at {A}")));
    assert!(write::finish(&mut f.app, &pending, why, effect.writes()).is_none());
    assert!(server_input(&f).is_none(), "no input reopens");
    let screen = f.screen();
    assert!(screen.contains(A), "{screen}");
    assert!(screen.contains("not in use"), "{screen}");
    assert!(screen.contains("nothing answers"), "{screen}");
    // A reload for another reason keeps the cursor on the remote that failed.
    f.app.set_settings(Snapshot {
        remotes: vec![remote(A, true), remote(B, false)],
        ..snapshot()
    });
    assert!(f.screen().contains(&format!("{A}  2/3")));
    assert_eq!(f.press(KeyCode::Right), Some(switch(B)));
}

#[test]
fn the_cursor_goes_back_to_the_server_in_use_when_it_is_in_use_or_gone() {
    let mut f = with_two_remotes();
    f.press(KeyCode::Right);
    f.app.set_settings(Snapshot {
        server: entry(A, Source::File),
        server_local: false,
        remotes: vec![remote(A, true), remote(B, false)],
        ..snapshot()
    });
    assert_eq!(f.app.dashboard().server_place(), 1, "A is in use now");
    f.press(KeyCode::Right);
    f.app.set_settings(Snapshot {
        remotes: vec![remote(A, true)],
        ..snapshot()
    });
    assert_eq!(f.app.dashboard().server_place(), 0, "B was removed");
}

#[test]
fn a_remote_without_a_token_says_it_is_not_paired() {
    let mut f = with_two_remotes();
    f.press(KeyCode::Right);
    f.press(KeyCode::Right);
    let screen = f.screen();
    assert!(screen.contains("3/3"), "{screen}");
    assert!(screen.contains("not paired"), "{screen}");
    assert!(!screen.contains("not in use"), "{screen}");
    assert_screen(
        "dashboard_settings_server_remotes",
        "the Server row on the second of two remote servers, not paired",
        &mut f,
    );
}

#[test]
fn d_on_a_remote_asks_and_removes_it_from_the_device_only_on_yes() {
    let mut f = with_two_remotes();
    f.press(KeyCode::Right);
    assert_eq!(f.press(KeyCode::Char('d')), None);
    assert!(matches!(f.app.modal(), Modal::Confirm(_)));
    assert!(f.screen().contains(A), "{}", f.screen());
    assert_eq!(f.press(KeyCode::Char('n')), None);
    assert_eq!(f.press(KeyCode::Delete), None);
    assert_eq!(
        f.press(KeyCode::Char('y')),
        Some(Effect::RemoveRemote { url: A.into() })
    );
    f.press(KeyCode::Left);
    f.press(KeyCode::Right);
    assert_eq!(f.press(KeyCode::Backspace), None);
    assert!(matches!(f.app.modal(), Modal::Confirm(_)));
}

#[test]
fn removing_the_remote_in_use_leaves_local_after_the_reload() {
    let mut f = opened(Snapshot {
        server: entry(A, Source::File),
        server_local: false,
        remotes: vec![remote(A, true)],
        ..snapshot()
    });
    focus(&mut f, Setting::Server);
    f.press(KeyCode::Char('d'));
    assert_eq!(
        f.press(KeyCode::Char('y')),
        Some(Effect::RemoveRemote { url: A.into() })
    );
    f.app.set_settings(snapshot());
    assert!(f.screen().contains("Local"), "{}", f.screen());
}

#[test]
fn d_on_local_warns_and_sends_nothing() {
    let mut f = with_two_remotes();
    assert_eq!(f.press(KeyCode::Char('d')), None);
    assert!(matches!(f.app.modal(), Modal::None));
    let status = f.app.chrome().status().expect("a message");
    assert!(
        status.text.contains("Local cannot be removed"),
        "{}",
        status.text
    );
}

#[test]
fn d_does_nothing_on_the_other_rows_and_while_the_server_is_fixed() {
    let mut f = with_two_remotes();
    f.press(KeyCode::Up);
    assert_eq!(f.press(KeyCode::Char('d')), None);
    assert!(matches!(f.app.modal(), Modal::None));
    let mut fixed = opened(Snapshot {
        server: entry(A, Source::Env),
        server_local: false,
        remotes: vec![remote(A, true)],
        ..snapshot()
    });
    focus(&mut fixed, Setting::Server);
    assert_eq!(fixed.press(KeyCode::Char('d')), None);
    assert!(matches!(fixed.app.modal(), Modal::None));
}

#[test]
fn a_remote_added_without_a_token_says_how_to_pair_it() {
    let mut f = opened(snapshot());
    let effect = Effect::SaveServer { url: A.into() };
    let pending = write::begin(&mut f.app, &effect);
    let done = Ok(crate::tui::runtime::effect::EffectResult {
        feedback: Some(crate::tui::runtime::effect::Feedback::ServerAddedUnpaired(
            A.into(),
        )),
        ..Default::default()
    });
    assert!(write::finish(&mut f.app, &pending, done, effect.writes()).is_none());
    let status = f.app.chrome().status().expect("a message");
    assert!(status.text.contains("nudo login"), "{}", status.text);
}

#[test]
fn the_server_row_hints_the_key_to_remove() {
    let mut f = with_two_remotes();
    assert!(f.screen().contains("remove"), "{}", f.screen());
    f.press(KeyCode::Up);
    assert!(!f.screen().contains("remove"), "{}", f.screen());
}

#[test]
fn without_a_remote_server_kept_the_arrows_say_to_type_one() {
    let mut f = opened(snapshot());
    focus(&mut f, Setting::Server);
    assert_eq!(f.press(KeyCode::Right), None);
    let status = f.app.chrome().status().expect("a message");
    assert!(status.error);
    assert!(status.text.contains("enter"), "{}", status.text);
    f.press(KeyCode::Enter);
    assert!(
        matches!(f.app.modal(), Modal::Input(input) if input.kind == InputKind::ServerUrl),
        "enter still types one"
    );
}

#[test]
fn a_backups_folder_fixed_by_the_environment_opens_no_input() {
    let mut snap = snapshot();
    snap.backup_dir = entry("/x", Source::Env);
    let mut f = opened(snap);
    f.app.set_server_is_local(true);
    focus(&mut f, Setting::BackupDir);
    f.press(KeyCode::Enter);
    assert!(backup_input(&f).is_none());
    let status = f.app.chrome().status().expect("a message");
    assert!(status.text.contains("NUDO_BACKUP_DIR"), "{}", status.text);
}

fn author_input(f: &Fixture) -> Option<&crate::tui::app::Input> {
    match f.app.modal() {
        Modal::Input(input) if input.kind == InputKind::Author => Some(input),
        _ => None,
    }
}

#[test]
fn enter_on_the_author_row_opens_an_input_with_the_value_in_the_file() {
    let mut snap = snapshot();
    snap.author = entry("Grace", Source::File);
    let mut f = opened(snap);
    focus(&mut f, Setting::Author);
    assert_eq!(f.press(KeyCode::Enter), None);
    assert_eq!(author_input(&f).unwrap().field.text(), "Grace");
}

#[test]
fn an_unset_author_shows_the_system_name_and_opens_an_empty_input() {
    let mut f = opened(snapshot());
    focus(&mut f, Setting::Author);
    assert!(f.screen().contains("Ada Lovelace"));
    f.press(KeyCode::Enter);
    assert_eq!(author_input(&f).unwrap().field.text(), "");
}

#[test]
fn the_author_input_sends_the_trimmed_name_and_an_empty_or_blank_one_to_unset_it() {
    let mut f = opened(snapshot());
    focus(&mut f, Setting::Author);
    f.press(KeyCode::Enter);
    type_text(&mut f, "  Grace Hopper ");
    assert_eq!(
        f.press(KeyCode::Enter),
        Some(save("author", "Grace Hopper"))
    );
    f.press(KeyCode::Enter);
    type_text(&mut f, "   ");
    assert_eq!(f.press(KeyCode::Enter), Some(save("author", "")));
}

#[test]
fn a_refused_author_reopens_the_input_as_typed() {
    let mut f = opened(snapshot());
    let effect = save("author", "Grace");
    let pending = write::begin(&mut f.app, &effect);
    let why = Err(Error::Config("cannot write".into()));
    assert!(write::finish(&mut f.app, &pending, why, effect.writes()).is_none());
    assert_eq!(author_input(&f).unwrap().field.text(), "Grace");
}

#[test]
fn an_author_fixed_by_the_environment_opens_no_input() {
    let mut snap = snapshot();
    snap.author = entry("Grace", Source::Env);
    let mut f = opened(snap);
    focus(&mut f, Setting::Author);
    f.press(KeyCode::Enter);
    assert!(author_input(&f).is_none());
    let status = f.app.chrome().status().expect("a message");
    assert!(status.text.contains("NUDO_AUTHOR"), "{}", status.text);
}

#[test]
fn autostart_saves_the_other_value_and_says_when_it_counts() {
    let mut f = opened(snapshot());
    focus(&mut f, Setting::Autostart);
    assert_eq!(
        f.press(KeyCode::Char(' ')),
        Some(save("autostart", "false"))
    );
    assert!(f.screen().contains("Whether nudo starts"));
}

#[test]
fn autostart_fixed_by_the_environment_saves_nothing() {
    let mut snap = snapshot();
    snap.autostart = entry("true", Source::Env);
    let mut f = opened(snap);
    focus(&mut f, Setting::Autostart);
    assert_eq!(f.press(KeyCode::Char(' ')), None);
    let status = f.app.chrome().status().expect("a message");
    assert!(status.text.contains("NUDO_AUTOSTART"), "{}", status.text);
}

/// A fresh fixture on `tab` (and, on Settings, with `row` focused), with a remote server
/// and a project with a factory so that every key has something to do.
fn on_tab(tab: DashboardTab, row: usize) -> Fixture {
    let mut f = opened(Snapshot {
        remotes: vec![remote(A, true)],
        ..snapshot()
    });
    super::dashboard_factory::configure(&mut f, &super::dashboard_factory::all());
    let number = DashboardTab::ALL.iter().position(|t| *t == tab).unwrap() + 1;
    let digit = char::from_digit(u32::try_from(number).unwrap(), 10).unwrap();
    f.press(KeyCode::Char(digit));
    assert_eq!(f.app.dashboard().tab(), tab);
    for _ in 0..row {
        f.press(KeyCode::Down);
    }
    f
}

#[test]
fn every_dashboard_key_that_sends_an_effect_waits_for_the_writes() {
    let letters = ('a'..='z').chain('0'..='9').map(KeyCode::Char);
    let others = [
        KeyCode::Left,
        KeyCode::Right,
        KeyCode::Up,
        KeyCode::Down,
        KeyCode::Enter,
        KeyCode::Char(' '),
        KeyCode::Tab,
        KeyCode::Esc,
        KeyCode::Backspace,
        KeyCode::Delete,
    ];
    let keys: Vec<KeyCode> = letters.chain(others).collect();
    for tab in DashboardTab::ALL {
        let rows = if tab == DashboardTab::Settings {
            Setting::ALL.len()
        } else {
            1
        };
        for row in 0..rows {
            for &code in &keys {
                let mut f = on_tab(tab, row);
                let may_write = f.app.key_may_write(key(code));
                let effect = f.press(code);
                if effect.as_ref().is_some_and(|e| *e != Effect::Reload) {
                    assert!(may_write, "{tab:?} row {row} {code:?}: {effect:?}");
                }
            }
        }
    }
}
