//! The language row of the dashboard's settings tab (ADR 0092): its values, what it saves and
//! the text that is rebuilt when the language changes while the TUI is open.
//!
//! The language loader is process-wide and the other tests expect English, so the live change
//! runs in a child process, like the checks of `language.rs`, but without `NUDO_LANG`: that
//! variable would win over the setting.

use std::process::Command as Process;

use nudo_core::config::Source;

use super::screens::standard;
use super::*;
use crate::tui::app::DashboardTab;
use crate::tui::shared::settings::{Entry, Setting, Snapshot};

const IN_CHILD: &str = "NUDO_TEST_LANGUAGE_SWITCH";

fn snapshot(lang: &str, source: Source) -> Snapshot {
    Snapshot {
        editable: true,
        lang: Entry {
            value: lang.into(),
            source,
        },
        themes: vec!["default".into()],
        ..Snapshot::default()
    }
}

/// The 80x24 fixture with the settings tab open on the language row.
fn on_language_row(snapshot: Snapshot) -> Fixture {
    let mut f = standard(80, 24);
    f.press(KeyCode::Char('p'));
    f.press(KeyCode::Char('4'));
    f.app.set_settings(snapshot);
    while f.app.dashboard().setting() != Setting::Lang {
        f.press(KeyCode::Down);
    }
    f
}

fn save(value: &str) -> Effect {
    Effect::SaveSetting {
        key: "lang",
        value: value.into(),
    }
}

#[test]
fn the_row_offers_automatic_then_each_catalog_by_its_own_name() {
    let mut f = on_language_row(snapshot("", Source::Default));
    let screen = f.screen();
    assert!(screen.contains("Language"), "{screen}");
    assert!(screen.contains("‹ Automatic"), "{screen}");
    assert_eq!(f.press(KeyCode::Right), Some(save("de")));
    assert_eq!(f.press(KeyCode::Left), Some(save("zh-Hans")));

    let mut f = on_language_row(snapshot("pt-BR", Source::File));
    assert!(f.screen().contains("‹ Português (Brasil) ›"));
    assert_eq!(f.press(KeyCode::Right), Some(save("ru")));
    let mut f = on_language_row(snapshot("zh-Hans", Source::File));
    assert_eq!(f.press(KeyCode::Right), Some(save("")));
}

#[test]
fn a_language_fixed_by_the_environment_saves_nothing_and_says_why() {
    let mut f = on_language_row(snapshot("es", Source::Env));
    assert_eq!(f.press(KeyCode::Right), None);
    let status = f.app.chrome().status().expect("a message");
    assert!(status.text.contains("NUDO_LANG"), "{}", status.text);
    assert!(f.screen().contains("fixed by NUDO_LANG"));
}

#[test]
fn changing_the_language_rebuilds_the_section_titles_and_the_tab() {
    let output = Process::new(std::env::current_exe().unwrap())
        .args(["--ignored", "--exact"])
        .arg(
            module_path!()
                .split_once("::")
                .map_or("", |(_, rest)| rest)
                .to_owned()
                + "::in_child",
        )
        .env(IN_CHILD, "1")
        .env_remove("NUDO_LANG")
        .env_remove("LC_ALL")
        .env_remove("LC_MESSAGES")
        .env_remove("LANG")
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "{stdout}\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        !stdout.contains(" 0 passed"),
        "the child test did not run:\n{stdout}"
    );
}

#[test]
#[ignore = "run by changing_the_language_rebuilds_the_section_titles_and_the_tab, in a process of its own"]
fn in_child() {
    assert_eq!(std::env::var(IN_CHILD).as_deref(), Ok("1"));
    let mut f = fixture();
    let before = render(&mut f.app, 100, 16);
    assert!(before.contains("⏷ Overdue"), "{before}");

    f.app.set_lang(Some("es"));
    let after = render(&mut f.app, 100, 16);
    assert!(after.contains("⏷ Vencidas"), "{after}");
    assert!(!after.contains("Overdue"), "{after}");
    f.app.set_dashboard_tab(DashboardTab::Settings);
    f.app.set_settings(snapshot("es", Source::File));
    f.press(KeyCode::Char('p'));
    let tab = render(&mut f.app, 100, 24);
    assert!(tab.contains("Ajustes"), "{tab}");

    // Automatic again: no catalog is asked for, so English comes back.
    f.app.set_lang(None);
    f.press(KeyCode::Esc);
    let back = render(&mut f.app, 100, 16);
    assert!(back.contains("⏷ Overdue"), "{back}");
}
