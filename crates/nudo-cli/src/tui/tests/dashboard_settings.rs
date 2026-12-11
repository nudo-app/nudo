//! The dashboard's settings tab: its rows, its keys and what it saves (ADR 0087).

use nudo_core::config::Source;

use super::screens::{assert_screen, standard};
use super::*;
use crate::error::Error;
use crate::tui::app::{InputKind, Modal};
use crate::tui::runtime::write;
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
        key_hints: entry("true", Source::Default),
        lang: entry("", Source::Default),
        server: entry("http://127.0.0.1:8443", Source::Default),
        server_local: true,
        remote_server: String::new(),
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
    assert_eq!(f.press(KeyCode::Enter), Some(save("tui.theme", "mono")));
    assert_eq!(f.press(KeyCode::Char(' ')), Some(save("tui.theme", "mono")));
    assert_eq!(f.press(KeyCode::Left), Some(save("tui.theme", "paper")));
    assert_eq!(f.press(KeyCode::Char('h')), None);
}

#[test]
fn density_and_icons_save_the_other_value() {
    let mut f = opened(snapshot());
    assert_eq!(f.press(KeyCode::Enter), Some(save("tui.icons", "false")));
    focus(&mut f, Setting::Density);
    assert_eq!(
        f.press(KeyCode::Right),
        Some(save("tui.density", "comfortable"))
    );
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
    assert!(f.screen().contains("move"));
    f.press(KeyCode::Char('3'));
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
    assert!(f.screen().contains("move"));
    f.app.set_key_hints(false);
    assert!(!f.app.chrome().key_hints());
    assert!(f.screen().contains("move"), "the dashboard keeps its keys");
    f.press(KeyCode::Char('p'));
    assert!(!f.screen().contains("move"), "no footer hints");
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

#[test]
fn the_arrows_switch_a_remote_server_to_a_local_one_keeping_the_remote() {
    let remote = "https://host.example:7878";
    let mut f = opened(Snapshot {
        server: entry(remote, Source::File),
        server_local: false,
        remote_server: remote.into(),
        ..snapshot()
    });
    focus(&mut f, Setting::Server);
    assert!(f.screen().contains(&format!("‹ {remote} ›")));
    for code in [KeyCode::Right, KeyCode::Left, KeyCode::Char(' ')] {
        assert_eq!(
            f.press(code),
            Some(Effect::UseLocalServer {
                remote: remote.into()
            }),
            "{code:?}"
        );
    }
}

#[test]
fn the_arrows_switch_a_local_server_to_the_remote_one_kept() {
    let mut f = opened(Snapshot {
        remote_server: "https://host.example:7878".into(),
        ..snapshot()
    });
    focus(&mut f, Setting::Server);
    assert!(f.screen().contains("‹ Local ›"), "{}", f.screen());
    assert_eq!(
        f.press(KeyCode::Right),
        Some(Effect::SaveServer {
            url: "https://host.example:7878".into()
        })
    );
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
