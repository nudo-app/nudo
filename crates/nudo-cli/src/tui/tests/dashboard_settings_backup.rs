//! The backup rows of the dashboard's settings tab besides the folder (ADR 0093): the
//! switch, the three numbers, the read-only rows of a remote server and the single restart of
//! the local nudod for the settings saved close together.

use std::time::{Duration, Instant};

use nudo_core::config::Source;

use super::screens::standard;
use super::*;
use crate::error::Error;
use crate::tui::app::{InputKind, Modal, ServerBackup};
use crate::tui::runtime::effect::EffectResult;
use crate::tui::runtime::write;
use crate::tui::shared::settings::{BackupValues, Entry, Setting, Snapshot};

fn entry(value: &str, source: Source) -> Entry {
    Entry {
        value: value.into(),
        source,
    }
}

fn snapshot() -> Snapshot {
    Snapshot {
        editable: true,
        backup_enabled: entry("true", Source::Default),
        backup_keep: entry("10", Source::Default),
        backup_days: entry("30", Source::Default),
        backup_delay: entry("300", Source::File),
        themes: vec!["default".into()],
        ..Snapshot::default()
    }
}

/// The fixture, with a local nudod, on the settings tab with `setting` focused.
fn on(snapshot: Snapshot, setting: Setting) -> Fixture {
    let mut f = standard(100, 30);
    f.app.set_server_is_local(true);
    f.press(KeyCode::Char('p'));
    f.press(KeyCode::Char('1'));
    f.app.set_settings(snapshot);
    while f.app.dashboard().setting() != setting {
        f.press(KeyCode::Down);
    }
    f
}

/// The fixture with a remote server that answered `values`, on the settings tab.
fn remote(values: BackupValues) -> Fixture {
    let mut f = standard(100, 30);
    f.app.set_server_is_local(false);
    f.press(KeyCode::Char('p'));
    f.press(KeyCode::Char('1'));
    f.app.set_settings(snapshot());
    f.app.set_server_backup(ServerBackup::Known(values));
    f
}

fn save(key: &'static str, value: &str) -> Effect {
    Effect::SaveSetting {
        key,
        value: value.into(),
    }
}

fn number_input(f: &Fixture, setting: Setting) -> Option<&crate::tui::app::Input> {
    match f.app.modal() {
        Modal::Input(input) if input.kind == InputKind::BackupNumber(setting) => Some(input),
        _ => None,
    }
}

fn type_text(f: &mut Fixture, text: &str) {
    for _ in 0..10 {
        f.press(KeyCode::Backspace);
    }
    for c in text.chars() {
        f.press(KeyCode::Char(c));
    }
}

#[test]
fn the_switch_is_stepped_and_saved_like_the_other_on_off_rows() {
    let mut f = on(snapshot(), Setting::BackupEnabled);
    let screen = f.screen();
    assert!(screen.contains("Automatic backups"), "{screen}");
    assert!(screen.contains("‹ on "), "{screen}");
    assert_eq!(
        f.press(KeyCode::Right),
        Some(save("backup.enabled", "false"))
    );
    assert_eq!(
        f.press(KeyCode::Enter),
        Some(save("backup.enabled", "false"))
    );
}

#[test]
fn each_number_opens_an_input_with_its_value_and_sends_what_was_typed() {
    for (setting, key, value) in [
        (Setting::BackupKeep, "backup.keep", "10"),
        (Setting::BackupDays, "backup.days", "30"),
        (Setting::BackupDelay, "backup.delay", "300"),
    ] {
        let mut f = on(snapshot(), setting);
        assert_eq!(f.press(KeyCode::Enter), None);
        assert_eq!(number_input(&f, setting).unwrap().field.text(), value);
        type_text(&mut f, " 0 ");
        assert_eq!(
            f.press(KeyCode::Enter),
            Some(save(key, "0")),
            "zero is sent as it is: the CLI takes it"
        );
        f.press(KeyCode::Enter);
        type_text(&mut f, "");
        assert_eq!(
            f.press(KeyCode::Enter),
            Some(save(key, "")),
            "an empty text goes back to the default"
        );
    }
}

#[test]
fn the_helps_say_what_zero_does() {
    for (setting, text) in [
        (Setting::BackupKeep, "0 counts as 1"),
        (Setting::BackupDays, "0 keeps no daily backups"),
        (Setting::BackupDelay, "0 makes a backup after every change"),
    ] {
        let mut f = on(snapshot(), setting);
        let screen = f.screen();
        assert!(screen.contains(text), "{screen}");
    }
}

#[test]
fn a_number_that_is_refused_reopens_its_input_with_the_reason() {
    let mut f = on(snapshot(), Setting::BackupKeep);
    let effect = save("backup.keep", "many");
    let pending = write::begin(&mut f.app, &effect);
    let why = Err(Error::Config("backup.keep needs a number.".into()));
    assert!(write::finish(&mut f.app, &pending, why, effect.writes()).is_none());
    assert_eq!(
        number_input(&f, Setting::BackupKeep).unwrap().field.text(),
        "many"
    );
    let status = f.app.chrome().status().expect("the reason");
    assert!(status.error);
    assert!(status.text.contains("needs a number"), "{}", status.text);
}

#[test]
fn with_backups_off_the_other_rows_say_so_and_can_still_be_edited() {
    let mut snap = snapshot();
    snap.backup_enabled = entry("false", Source::File);
    let mut f = on(snap, Setting::BackupKeep);
    let screen = f.screen();
    assert!(screen.matches("backups off").count() >= 3, "{screen}");
    assert_eq!(f.press(KeyCode::Enter), None);
    assert!(number_input(&f, Setting::BackupKeep).is_some());
}

#[test]
fn a_number_fixed_by_the_environment_opens_no_input() {
    let mut snap = snapshot();
    snap.backup_keep = entry("3", Source::Env);
    let mut f = on(snap, Setting::BackupKeep);
    assert_eq!(f.press(KeyCode::Enter), None);
    assert!(number_input(&f, Setting::BackupKeep).is_none());
    let status = f.app.chrome().status().expect("a message");
    assert!(status.text.contains("NUDO_BACKUP_KEEP"), "{}", status.text);
}

#[test]
fn a_remote_server_shows_its_numbers_read_only() {
    let mut f = remote(BackupValues {
        enabled: true,
        dir: Some("/srv/b".into()),
        keep: 7,
        days: 14,
        delay_secs: 60,
    });
    while f.app.dashboard().setting() != Setting::BackupDays {
        f.press(KeyCode::Down);
    }
    let screen = f.screen();
    for shown in ["/srv/b", " 7 ", " 14 ", " 60 "] {
        assert!(screen.contains(shown), "{shown}: {screen}");
    }
    assert_eq!(f.press(KeyCode::Enter), None);
    assert!(number_input(&f, Setting::BackupDays).is_none());
    let status = f.app.chrome().status().expect("a message");
    assert!(
        status.text.contains("where the server runs"),
        "{}",
        status.text
    );
    while f.app.dashboard().setting() != Setting::BackupEnabled {
        f.press(KeyCode::Up);
    }
    assert_eq!(f.press(KeyCode::Right), None, "the switch is read-only too");
}

#[test]
fn a_remote_server_with_backups_off_shows_dashes_for_the_numbers() {
    let mut f = remote(BackupValues::default());
    let screen = f.screen();
    assert!(screen.matches('—').count() >= 3, "{screen}");
}

#[test]
fn saves_close_together_restart_the_local_server_once() {
    let mut f = on(snapshot(), Setting::BackupKeep);
    let t0 = Instant::now();
    assert!(!f.app.server_restart_due(t0), "nothing was saved");
    assert_eq!(f.app.server_restart_wait(t0), None);
    // Three saves, each renewing the deadline.
    f.app.arm_server_restart(t0);
    f.app.arm_server_restart(t0 + Duration::from_millis(600));
    f.app.arm_server_restart(t0 + Duration::from_millis(1200));
    assert!(!f.app.server_restart_due(t0 + Duration::from_millis(2000)));
    assert!(f.app.server_restart_due(t0 + Duration::from_millis(2300)));
    assert!(
        !f.app.server_restart_due(t0 + Duration::from_secs(10)),
        "a single restart"
    );
}

#[test]
fn a_saved_server_setting_arms_the_restart_and_a_failed_one_does_not() {
    let mut f = on(snapshot(), Setting::BackupKeep);
    let effect = save("backup.keep", "5");
    let pending = write::begin(&mut f.app, &effect);
    let failed = Err(Error::Config("no".into()));
    write::finish(&mut f.app, &pending, failed, effect.writes());
    assert_eq!(f.app.server_restart_wait(Instant::now()), None);
    let done = Ok(EffectResult {
        server_saved: true,
        ..Default::default()
    });
    write::finish(&mut f.app, &pending, done, effect.writes());
    assert!(f.app.server_restart_wait(Instant::now()).is_some());
}
