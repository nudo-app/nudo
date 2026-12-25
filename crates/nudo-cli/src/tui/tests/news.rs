//! The release notes after an update: opened by themselves on the first start of a new
//! version, joined when versions were skipped, shown again with `w`, and remembered once read.

use super::screens::{assert_screen, standard};
use super::scrollbar_drag::{self, on_track};
use super::*;
use crate::tui::app::frame_map::{PanelScroll, ScrollPanel};
use crate::tui::shared::news::{Note, Release, ServerChange};

const FASTER: Note = Note {
    title_key: "unused",
    body_key: "unused",
    title: || "Search finds tasks as you type".to_owned(),
    body: || "The list narrows down on every key, without waiting for the server.".to_owned(),
};

const DEPS: Note = Note {
    title_key: "unused",
    body_key: "unused",
    title: || "Dependencies show in the list".to_owned(),
    body: || "A task that waits for another shows it beside its title.".to_owned(),
};

const LABELS: Note = Note {
    title_key: "unused",
    body_key: "unused",
    title: || "Colours for labels".to_owned(),
    body: || "Pick one with `c` in the Labels tab of the dashboard.".to_owned(),
};

const TABLE: &[Release] = &[
    Release {
        version: "0.9.0",
        notes: &[FASTER, DEPS],
        server: ServerChange::Unchanged,
    },
    Release {
        version: "0.8.1",
        notes: &[],
        server: ServerChange::Unchanged,
    },
    Release {
        version: "0.8.0",
        notes: &[LABELS],
        server: ServerChange::Unchanged,
    },
];

fn is_news(f: &Fixture) -> bool {
    matches!(f.app.modal(), Modal::News(_))
}

#[test]
fn the_first_start_of_a_new_version_opens_its_notes_and_esc_remembers_it() {
    let mut f = Fixture::standard().build();
    f.app.set_news_seen("0.8.0".into());
    f.app.start_news(TABLE, "0.9.0+abc1234", true);
    assert!(is_news(&f));
    let screen = f.screen();
    assert!(screen.contains("What's new in v0.9.0"), "{screen}");
    assert!(
        screen.contains("Search finds tasks as you type"),
        "{screen}"
    );
    assert_eq!(f.app.news_seen(), "0.8.0", "not before it is read");

    f.press(KeyCode::Esc);
    assert_eq!(*f.app.modal(), Modal::None);
    assert_eq!(f.app.news_seen(), "0.9.0");
}

#[test]
fn enter_closes_it_too_and_other_keys_leave_it_open() {
    let mut f = Fixture::standard().build();
    f.app.set_news_seen("0.8.0".into());
    f.app.start_news(TABLE, "0.9.0", true);
    f.press(KeyCode::Char('x'));
    f.press(KeyCode::Char('a'));
    assert!(
        is_news(&f),
        "a key typed before reading it is not taken for a close"
    );
    f.press(KeyCode::Enter);
    assert_eq!(*f.app.modal(), Modal::None);
    assert_eq!(f.app.news_seen(), "0.9.0");
}

#[test]
fn skipped_versions_are_joined_newest_first() {
    let mut f = Fixture::standard().build();
    f.app.set_news_seen("0.7.0".into());
    f.app.start_news(TABLE, "0.9.0", true);
    let screen = f.screen();
    assert!(screen.contains("What's new"), "{screen}");
    assert!(!screen.contains("What's new in"), "{screen}");
    let (newest, older) = (
        screen.find("v0.9.0").unwrap(),
        screen.find("v0.8.0").unwrap(),
    );
    assert!(newest < older, "{screen}");
    assert!(
        !screen.contains("v0.8.1"),
        "a version without notes has no heading"
    );
}

#[test]
fn a_first_run_shows_nothing_and_remembers_the_version() {
    let mut f = Fixture::standard().build();
    f.app.start_news(TABLE, "0.9.0+abc1234", true);
    assert_eq!(*f.app.modal(), Modal::None);
    assert_eq!(f.app.news_seen(), "0.9.0");
}

#[test]
fn a_build_of_an_unknown_channel_opens_nothing_and_remembers_nothing() {
    let mut f = Fixture::standard().build();
    f.app.set_news_seen("0.8.0".into());
    f.app.start_news(TABLE, "0.9.0+abc1234", false);
    assert_eq!(*f.app.modal(), Modal::None);
    assert_eq!(f.app.news_seen(), "0.8.0");
}

#[test]
fn an_update_without_notes_only_remembers_the_version() {
    let mut f = Fixture::standard().build();
    f.app.set_news_seen("0.8.0".into());
    f.app.start_news(TABLE, "0.8.1", true);
    assert_eq!(*f.app.modal(), Modal::None);
    assert_eq!(f.app.news_seen(), "0.8.1");
}

#[test]
fn w_shows_the_notes_again_and_closing_them_remembers_nothing() {
    let mut f = Fixture::standard().build();
    f.app.set_news_seen("0.9.0".into());
    f.app.open_news_of(TABLE, "0.9.0");
    let screen = f.screen();
    assert!(screen.contains("What's new in v0.9.0"), "{screen}");
    f.press(KeyCode::Esc);
    assert_eq!(f.app.news_seen(), "0.9.0");

    // The table of the build has the notes of its own version.
    f.press(KeyCode::Char('w'));
    assert!(is_news(&f));
    assert!(f.screen().contains("What's new in v"));
    f.press(KeyCode::Esc);
    assert_eq!(*f.app.modal(), Modal::None);
}

#[test]
fn the_help_lists_the_key() {
    let mut f = Fixture::standard().with_size(120, 70).build();
    f.press(KeyCode::Char('?'));
    let screen = f.screen();
    let row = screen.lines().find(|r| r.contains("What's new")).unwrap();
    assert!(row.contains("• What's new "), "{screen}");
    assert!(row.contains(" w "), "{screen}");
}

#[test]
fn the_wheel_scrolls_it_and_a_click_outside_closes_it() {
    let mut f = Fixture::standard().with_size(70, 14).build();
    f.app.set_news_seen("0.7.0".into());
    f.app.start_news(TABLE, "0.9.0", true);
    let before = f.screen();
    assert!(before.contains("↑↓ scroll"), "{before}");
    let scroll = |f: &mut Fixture, kind| {
        f.app.handle_mouse(mouse(kind, (35, 7)), Instant::now());
    };
    for _ in 0..4 {
        scroll(&mut f, MouseEventKind::ScrollDown);
    }
    assert!(is_news(&f));
    assert_ne!(f.screen(), before);
    for _ in 0..4 {
        scroll(&mut f, MouseEventKind::ScrollUp);
    }
    assert_eq!(f.screen(), before);

    click(&mut f.app, (0, 0));
    assert_eq!(*f.app.modal(), Modal::None);
    assert_eq!(f.app.news_seen(), "0.9.0");
}

#[test]
fn ctrl_c_with_the_notes_open_does_not_remember_them() {
    let mut f = Fixture::standard().build();
    f.app.set_news_seen("0.8.0".into());
    f.app.start_news(TABLE, "0.9.0", true);
    f.app
        .handle_key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL));
    assert_eq!(f.app.news_seen(), "0.8.0", "they show again next time");
}

#[test]
fn the_notes_of_one_version() {
    let mut f = standard(100, 30);
    f.app.set_news_seen("0.8.1".into());
    f.app.start_news(TABLE, "0.9.0", true);
    assert!(is_news(&f));
    assert_screen(
        "news_popup",
        "the notes of one version over the list",
        &mut f,
    );
}

#[test]
fn the_notes_of_one_version_on_a_narrow_screen() {
    let mut f = standard(50, 24);
    f.app.set_news_seen("0.8.1".into());
    f.app.start_news(TABLE, "0.9.0", true);
    assert!(is_news(&f));
    assert_screen(
        "news_popup_narrow",
        "the notes of one version over the list, on a screen narrower than the popup",
        &mut f,
    );
}

#[test]
fn the_notes_of_several_versions() {
    let mut f = standard(100, 30);
    f.app.set_news_seen("0.7.0".into());
    f.app.start_news(TABLE, "0.9.0", true);
    assert!(is_news(&f));
    assert_screen(
        "news_popup_several",
        "the notes of two skipped versions, newest first, each under its number",
        &mut f,
    );
}

/// The news open on a window too short for them, with the scrollbar the frame drew.
fn long_news() -> (Fixture, PanelScroll) {
    let mut f = Fixture::standard().with_size(70, 14).build();
    f.app.set_news_seen("0.7.0".into());
    f.app.start_news(TABLE, "0.9.0", true);
    f.screen();
    let bar = scrollbar_drag::bar(&f.app, ScrollPanel::Popup);
    (f, bar)
}

fn news_offset(f: &Fixture) -> usize {
    f.app.frame_map().popup_scroll().expect("the news").offset
}

#[test]
fn dragging_the_scrollbar_scrolls_the_news_and_keeps_them_open() {
    let (mut f, bar) = long_news();
    let popup = f.app.frame_map().popup.as_ref().expect("a popup").area;
    assert_eq!(bar.track.x, popup.right() - 1, "the popup's last column");
    assert_eq!(news_offset(&f), 0);
    let grab = bar.thumb_len() - 1;

    assert_eq!(scrollbar_drag::down(&mut f.app, on_track(bar, grab)), None);
    assert!(f.app.dragging().is_some());
    assert_eq!(news_offset(&f), 0, "a press on the thumb does not move it");
    scrollbar_drag::drag(&mut f.app, on_track(bar, grab + 2));
    f.screen();
    assert_eq!(news_offset(&f), bar.top_for(2));
    assert!(is_news(&f));
    scrollbar_drag::up(&mut f.app, on_track(bar, grab + 2));
    assert_eq!(f.app.dragging(), None);
    assert!(is_news(&f));
    assert_eq!(f.app.news_seen(), "0.7.0", "it is not read yet");
}

#[test]
fn a_press_on_the_news_track_off_the_thumb_jumps_to_the_end() {
    let (mut f, bar) = long_news();
    let row = usize::from(bar.track.height) - 1;
    scrollbar_drag::down(&mut f.app, on_track(bar, row));
    f.screen();
    let scroll = f.app.frame_map().popup_scroll().expect("the news");
    assert!(scroll.offset > 0);
    assert_eq!(
        scroll.offset, scroll.last,
        "the bottom of the track is the end"
    );
    assert!(is_news(&f));
}

#[test]
fn news_that_fit_have_no_scrollbar() {
    let mut f = Fixture::standard().with_size(100, 40).build();
    f.app.set_news_seen("0.8.1".into());
    f.app.start_news(TABLE, "0.9.0", true);
    f.screen();
    assert!(f.app.frame_map().scrollbar(ScrollPanel::Popup).is_none());
}
