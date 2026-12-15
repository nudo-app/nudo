//! The versions dialog (ADR 0163): `v` opens it with or without a notice, so does a click on
//! the notice or the warning of the header, `y` or a click on the command copies it, and it
//! tells what to do when the server speaks another API level.

use nudo_core::api::API_VERSION;
use nudo_core::model::ProjectPath;

use super::screens::{assert_screen, standard};
use super::*;
use crate::install_channel::Channel;
use crate::tui::app::frame_map::HeaderButton;
use crate::tui::shared::update::Update;

fn knowing(latest: &str) -> Update {
    Update::new(latest.into(), 1_800_000_000, Some(Channel::Homebrew)).with_nudod(true)
}

fn is_versions(f: &Fixture) -> bool {
    matches!(f.app.modal(), Modal::Versions(_))
}

/// The buttons of the header of the last frame that open the dialog.
fn buttons(f: &Fixture) -> Vec<Rect> {
    (f.app.frame_map().header.iter())
        .filter(|(_, b)| *b == HeaderButton::Versions)
        .map(|(area, _)| *area)
        .collect()
}

fn click_on(f: &mut Fixture, area: Rect) {
    click(&mut f.app, (area.x, area.y));
}

#[test]
fn v_opens_it_with_or_without_a_notice_and_esc_closes_it() {
    let mut f = standard(100, 30);
    f.press(KeyCode::Char('v'));
    assert!(is_versions(&f));
    let screen = f.screen();
    assert!(screen.contains("Versions"), "{screen}");
    assert!(
        screen.contains(&format!("nudo   v{}", nudo_core::VERSION)),
        "{screen}"
    );
    assert!(!screen.contains("To update"), "{screen}");
    f.press(KeyCode::Esc);
    assert_eq!(*f.app.modal(), Modal::None);
    f.app.set_update(knowing("99.0.0"));
    f.press(KeyCode::Char('v'));
    let screen = f.screen();
    assert!(screen.contains("→ v99.0.0"), "{screen}");
    assert!(screen.contains("brew upgrade nudo nudod"), "{screen}");
    f.press(KeyCode::Enter);
    assert_eq!(*f.app.modal(), Modal::None);
}

#[test]
fn a_click_on_the_notice_opens_it() {
    let mut f = standard(100, 30);
    f.app.set_update(knowing("99.0.0"));
    f.screen();
    let button = buttons(&f);
    assert_eq!(button.len(), 1);
    click_on(&mut f, button[0]);
    assert!(is_versions(&f));
}

#[test]
fn a_click_on_the_api_warning_opens_it_and_it_keeps_its_text() {
    let mut f = standard(100, 30);
    f.app.set_server_api(Some(API_VERSION + 1));
    let screen = f.screen();
    assert!(
        screen.lines().next().unwrap().contains("server newer"),
        "{screen}"
    );
    let button = buttons(&f);
    assert_eq!(button.len(), 1);
    click_on(&mut f, button[0]);
    assert!(is_versions(&f));
    let screen = f.screen();
    assert!(screen.contains("Versions"), "{screen}");
}

#[test]
fn each_button_is_on_its_text_whatever_the_layout() {
    for width in 24..130 {
        for path in [false, true] {
            let mut f = standard(width, 12);
            if !path {
                f.app.set_paths(Vec::<ProjectPath>::new());
            }
            f.app.set_server_api(Some(API_VERSION + 1));
            f.app.set_update(knowing("99.0.0"));
            let screen = f.screen();
            let rows: Vec<Vec<char>> = screen.lines().map(|l| l.chars().collect()).collect();
            for area in buttons(&f) {
                let row = &rows[usize::from(area.y)];
                let text: String = row
                    .iter()
                    .skip(usize::from(area.x))
                    .take(usize::from(area.width))
                    .collect();
                assert!(
                    text.starts_with("↑ v99.0.0") || text.starts_with("⚠ server newer"),
                    "{width} {path}: {text:?}\n{screen}"
                );
            }
        }
    }
}

#[test]
fn the_button_is_on_the_row_of_the_notice_in_any_layout() {
    for width in [30, 44, 100] {
        let mut f = standard(width, 12);
        f.app.set_update(knowing("99.0.0"));
        let screen = f.screen();
        let row = screen
            .lines()
            .position(|l| l.contains("↑ v99.0.0"))
            .unwrap();
        let button = buttons(&f);
        assert_eq!(button.len(), 1, "{screen}");
        assert_eq!(usize::from(button[0].y), row, "{width}\n{screen}");
    }
}

#[test]
fn y_and_a_click_on_the_command_copy_it_and_a_click_elsewhere_inside_does_not() {
    let mut f = standard(100, 30);
    f.app.set_update(knowing("99.0.0"));
    f.press(KeyCode::Char('v'));
    f.screen();
    f.press(KeyCode::Char('y'));
    assert_eq!(
        f.app.take_clipboard().as_deref(),
        Some("brew upgrade nudo nudod")
    );
    assert!(is_versions(&f));
    let command = f
        .app
        .frame_map()
        .popup
        .as_ref()
        .unwrap()
        .rows
        .expect("the command");
    click(&mut f.app, (command.x, command.y));
    assert_eq!(
        f.app.take_clipboard().as_deref(),
        Some("brew upgrade nudo nudod")
    );
    assert!(is_versions(&f));
    let popup = f.app.frame_map().popup.as_ref().unwrap().area;
    click(&mut f.app, (popup.x + 1, popup.y + 1));
    assert_eq!(f.app.take_clipboard(), None);
    assert!(is_versions(&f));
    click(&mut f.app, (0, 0));
    assert_eq!(*f.app.modal(), Modal::None, "outside closes it");
}

#[test]
fn without_a_command_y_copies_nothing() {
    let mut f = standard(100, 30);
    f.press(KeyCode::Char('v'));
    f.press(KeyCode::Char('y'));
    assert_eq!(f.app.take_clipboard(), None);
    assert!(is_versions(&f));
}

#[test]
fn the_server_version_comes_from_the_connection() {
    let mut f = standard(100, 30);
    f.app.set_server_api(Some(API_VERSION));
    f.app.set_server_version(Some("0.2.0"));
    f.press(KeyCode::Char('v'));
    let screen = f.screen();
    assert!(screen.contains("nudod  v0.2.0"), "{screen}");
}

#[test]
fn an_older_server_on_this_machine_is_told_to_update_and_stop() {
    let mut f = standard(80, 28);
    f.app.set_server_is_local(true);
    f.app.set_server_api(Some(API_VERSION - 1));
    f.app.set_server_version(Some("0.1.0"));
    f.app.set_update(knowing("0.1.5"));
    f.press(KeyCode::Char('v'));
    let screen = f.screen();
    assert!(screen.contains("nudo stop"), "{screen}");
    assert_screen(
        "versions_older_server",
        "the versions dialog with an older server on this machine",
        &mut f,
    );
}

#[test]
fn an_older_remote_server_is_not_given_a_command() {
    let mut f = standard(100, 30);
    f.app.set_server_is_local(false);
    f.app.set_server_api(Some(API_VERSION - 1));
    f.app.set_server_version(Some("0.1.0"));
    f.press(KeyCode::Char('v'));
    let screen = f.screen();
    assert!(screen.contains("where it runs"), "{screen}");
    assert!(!screen.contains("To update"), "{screen}");
}

#[test]
fn the_help_lists_the_key() {
    let mut f = standard(100, 70);
    f.press(KeyCode::Char('?'));
    let screen = f.screen();
    assert!(screen.contains("Versions and how to update"), "{screen}");
}
