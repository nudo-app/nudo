//! The versions dialog: `v` opens it with or without a notice, so does a click on
//! the notice or the warning of the header, `y` or a click on the command copies it, and it
//! tells what to do when the server speaks another API level.

use nudo_core::api::API_VERSION;
use nudo_core::model::ProjectPath;

use super::screens::{assert_screen, standard};
use super::scrollbar_drag::{self, on_track};
use super::*;
use crate::install_channel::Channel;
use crate::tui::app::frame_map::{HeaderButton, PanelScroll, ScrollPanel};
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
        screen.contains(&format!("nudo   v{}", nudo_core::SEMVER)),
        "{screen}"
    );
    assert!(!screen.contains("To update"), "{screen}");
    f.press(KeyCode::Esc);
    assert_eq!(*f.app.modal(), Modal::None);
    f.app.set_update(knowing("99.0.0"));
    f.press(KeyCode::Char('v'));
    let screen = f.screen();
    assert!(screen.contains("→ v99.0.0"), "{screen}");
    assert!(screen.contains("nudo upgrade"), "{screen}");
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
    assert_eq!(f.app.take_clipboard().as_deref(), Some("nudo upgrade"));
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
    let up = mouse(
        MouseEventKind::Up(MouseButton::Left),
        (command.x, command.y),
    );
    f.app.handle_mouse(up, Instant::now());
    assert_eq!(f.app.take_clipboard().as_deref(), Some("nudo upgrade"));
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
fn an_older_server_on_this_machine_is_told_to_update() {
    let mut f = standard(80, 28);
    f.app.set_server_is_local(true);
    f.app.set_server_api(Some(API_VERSION - 1));
    f.app.set_server_version(Some("0.1.0"));
    f.app.set_update(knowing("99.0.0"));
    f.press(KeyCode::Char('v'));
    let screen = f.screen();
    assert!(screen.contains("older API level"), "{screen}");
    assert_screen(
        "versions_older_server",
        "the versions dialog with an older server on this machine",
        &mut f,
    );
}

#[test]
fn a_newer_server_of_the_same_version_offers_no_update() {
    let mut f = standard(100, 30);
    f.app.set_server_api(Some(API_VERSION + 1));
    f.app.set_server_version(Some(nudo_core::SEMVER));
    f.press(KeyCode::Char('v'));
    let screen = f.screen();
    assert!(
        screen.contains(&format!("({})", API_VERSION + 1)),
        "{screen}"
    );
    assert!(screen.contains(&format!("({API_VERSION})")), "{screen}");
    assert!(!screen.contains("To update"), "{screen}");
    f.press(KeyCode::Char('u'));
    assert!(is_versions(&f));
    f.press(KeyCode::Char('y'));
    assert_eq!(f.app.take_clipboard(), None);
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

#[test]
fn a_drag_over_the_command_selects_part_of_it_and_copies_that() {
    let mut f = standard(100, 30);
    f.app.set_update(knowing("99.0.0"));
    f.press(KeyCode::Char('v'));
    f.screen();
    let command = f.app.frame_map().popup.as_ref().unwrap().rows.unwrap();
    button_down(&mut f.app, (command.x + 5, command.y));
    let drag = mouse(
        MouseEventKind::Drag(MouseButton::Left),
        (command.x + 11, command.y),
    );
    f.app.handle_mouse(drag, Instant::now());
    assert_eq!(
        f.app.take_clipboard(),
        None,
        "nothing until the button is up"
    );
    let up = mouse(
        MouseEventKind::Up(MouseButton::Left),
        (command.x + 11, command.y),
    );
    f.app.handle_mouse(up, Instant::now());
    assert_eq!(f.app.take_clipboard().as_deref(), Some("upgrade"));
    assert!(is_versions(&f));
    let screen = f.screen();
    assert!(screen.contains("Copied the selection"), "{screen}");
}

/// The foreground of the first cell of `text` on the screen drawn from `app`.
fn fg_of(app: &mut App, text: &str) -> ratatui::style::Color {
    let mut terminal = Terminal::new(TestBackend::new(100, 30)).unwrap();
    draw(&mut terminal, app);
    let buffer = terminal.backend().buffer();
    for y in 0..buffer.area.height {
        let row: String = (0..buffer.area.width)
            .map(|x| buffer[(x, y)].symbol())
            .collect();
        if let Some(at) = row.find(text) {
            let x = row[..at].chars().count();
            return buffer[(u16::try_from(x).unwrap(), y)].fg;
        }
    }
    panic!("{text:?} is not on the screen");
}

#[test]
fn the_copied_notice_is_not_dimmed_under_the_dialog() {
    let mut f = standard(100, 30);
    f.app.set_update(knowing("99.0.0"));
    f.press(KeyCode::Char('v'));
    f.screen();
    f.press(KeyCode::Char('y'));
    let under_the_dialog = fg_of(&mut f.app, "Copied the update command");
    let dimmed = fg_of(&mut f.app, "Versions");
    f.press(KeyCode::Esc);
    let plain = fg_of(&mut f.app, "Copied the update command");
    assert_eq!(
        under_the_dialog, plain,
        "full strength with the dialog open"
    );
    assert_ne!(dimmed, plain);
}

#[test]
fn nothing_of_the_list_shows_through_the_dialog() {
    let mut f = standard(120, 30);
    // A task elsewhere, so that the empty project has no welcome.
    let elsewhere = task("elsewhere", f.other, None, None);
    set_tasks(&mut f.app, vec![elsewhere]);
    let before = f.screen();
    let empty = fl!("tui-empty-list");
    let text_row = before.lines().position(|r| r.contains(&empty)).unwrap();
    f.app.set_server_is_local(true);
    f.app.set_server_api(Some(API_VERSION - 1));
    f.app.set_server_version(Some("0.1.0"));
    f.app.set_update(knowing("99.0.0"));
    f.press(KeyCode::Char('v'));
    let screen = f.screen();
    let popup = f.app.frame_map().popup.as_ref().unwrap().area;
    let columns = |text: &str| -> Vec<char> { text.chars().collect() };
    let (was, is) = (
        columns(before.lines().nth(text_row).unwrap()),
        columns(screen.lines().nth(text_row).unwrap()),
    );
    let covered = usize::from(popup.x)..usize::from(popup.right());
    // Three characters in a row, as one that is the same by chance is likely in text this long.
    let leaked: Vec<usize> = covered
        .filter(|&x| {
            let (was, is) = (was.get(x..x + 3), is.get(x..x + 3));
            was == is && was.is_some_and(|run| run.iter().all(|c| !c.is_whitespace()))
        })
        .collect();
    assert!(leaked.is_empty(), "the list shows at {leaked:?}\n{screen}");
    // The text that sticks out of the dialog is the list's, beside it and cut by it.
    assert!(
        screen.lines().nth(text_row).unwrap().contains("ask."),
        "{screen}"
    );
}

/// The versions with an update on a window too short for them, with the scrollbar drawn.
fn short_versions() -> (Fixture, PanelScroll) {
    let mut f = standard(100, 9);
    f.app.set_update(knowing("99.0.0"));
    f.press(KeyCode::Char('v'));
    f.screen();
    let bar = scrollbar_drag::bar(&f.app, ScrollPanel::Popup);
    (f, bar)
}

fn versions_offset(f: &Fixture) -> usize {
    f.app
        .frame_map()
        .popup_scroll()
        .expect("the versions")
        .offset
}

#[test]
fn dragging_the_scrollbar_scrolls_the_versions_and_keeps_them_open() {
    let (mut f, bar) = short_versions();
    let popup = f.app.frame_map().popup.as_ref().expect("a popup").area;
    assert_eq!(bar.track.x, popup.right() - 1, "the popup's last column");
    assert_eq!(versions_offset(&f), 0);
    let grab = bar.thumb_len() - 1;

    scrollbar_drag::down(&mut f.app, on_track(bar, grab));
    assert!(f.app.dragging().is_some());
    assert_eq!(
        versions_offset(&f),
        0,
        "a press on the thumb does not move it"
    );
    scrollbar_drag::drag(&mut f.app, on_track(bar, grab + 1));
    f.screen();
    assert_eq!(versions_offset(&f), bar.top_for(1));
    assert!(is_versions(&f));
    scrollbar_drag::up(&mut f.app, on_track(bar, grab + 1));
    assert_eq!(f.app.dragging(), None);
    assert!(is_versions(&f));
}

#[test]
fn a_press_on_the_versions_track_off_the_thumb_jumps_to_the_end() {
    let (mut f, bar) = short_versions();
    let row = usize::from(bar.track.height) - 1;
    scrollbar_drag::down(&mut f.app, on_track(bar, row));
    f.screen();
    let scroll = f.app.frame_map().popup_scroll().expect("the versions");
    assert!(scroll.offset > 0);
    assert_eq!(
        scroll.offset, scroll.last,
        "the bottom of the track is the end"
    );
    assert!(is_versions(&f));
}

#[test]
fn versions_that_fit_have_no_scrollbar() {
    let mut f = standard(100, 40);
    f.press(KeyCode::Char('v'));
    f.screen();
    assert!(f.app.frame_map().scrollbar(ScrollPanel::Popup).is_none());
}

#[test]
fn in_a_short_window_a_click_on_the_command_still_copies_it() {
    let (mut f, _) = short_versions();
    f.press(KeyCode::End);
    f.screen();
    let command = f
        .app
        .frame_map()
        .popup
        .as_ref()
        .unwrap()
        .rows
        .expect("the command");
    click(&mut f.app, (command.x, command.y));
    f.app.handle_mouse(
        mouse(
            MouseEventKind::Up(MouseButton::Left),
            (command.x, command.y),
        ),
        Instant::now(),
    );
    assert_eq!(f.app.take_clipboard().as_deref(), Some("nudo upgrade"));
    assert!(is_versions(&f));
}
