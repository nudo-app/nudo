//! A sidebar hidden with `b` or its button is on screen only while it has the keys.

use super::panels::press;
use super::*;

/// The list with its sidebar hidden, in a terminal with room for it.
fn hidden() -> Fixture {
    let mut f = Fixture::standard().with_size(127, 24).build();
    f.app.set_sidebar(false);
    f.screen();
    f
}

fn shown(f: &mut Fixture) -> bool {
    f.screen();
    f.app.frame_map().sidebar.is_some()
}

/// `←` from the list, which shows the hidden sidebar.
fn peek() -> Fixture {
    let mut f = hidden();
    press(&mut f, KeyCode::Left);
    assert_eq!(f.app.focus(), Focus::Sidebar);
    assert!(shown(&mut f) && !f.app.chrome().sidebar());
    f
}

/// What the button on the sidebar's edge shows.
fn arrow(f: &mut Fixture) -> String {
    let screen = f.screen();
    let at = f.app.frame_map().fold.expect("the sidebar's button");
    let row = screen.lines().nth(usize::from(at.y)).unwrap();
    row.chars().skip(usize::from(at.x)).take(1).collect()
}

#[test]
fn leaving_a_peeked_sidebar_hides_it_again() {
    for key in [KeyCode::Right, KeyCode::Esc, KeyCode::Enter] {
        let mut f = peek();
        press(&mut f, key);
        assert_eq!(f.app.focus(), Focus::List, "{key:?}");
        assert!(!shown(&mut f) && !f.app.chrome().sidebar(), "{key:?}");
    }
    let mut f = peek();
    let list = f.app.frame_map().list.as_ref().unwrap().rows.area;
    let at = (list.x + 2, list.bottom() - 2);
    click(&mut f.app, at);
    assert_eq!(f.app.focus(), Focus::List);
    // It goes when the button does.
    let up = mouse(MouseEventKind::Up(MouseButton::Left), at);
    f.app.handle_mouse(up, Instant::now());
    assert!(!shown(&mut f) && !f.app.chrome().sidebar());
}

#[test]
fn moving_in_a_peeked_sidebar_or_a_modal_of_it_keeps_it() {
    let mut f = peek();
    for key in [
        KeyCode::Down,
        KeyCode::Down,
        KeyCode::Up,
        KeyCode::Char('s'),
    ] {
        press(&mut f, key);
        assert!(shown(&mut f), "{key:?}");
    }
    assert!(!matches!(f.app.modal(), Modal::None));
    assert!(!f.app.chrome().sidebar());
}

#[test]
fn b_or_the_button_keeps_a_peeked_sidebar() {
    for button in [false, true] {
        let mut f = peek();
        if button {
            let at = f.app.frame_map().fold.unwrap();
            click(&mut f.app, (at.x, at.y));
        } else {
            f.press(KeyCode::Char('b'));
        }
        assert!(f.app.chrome().sidebar(), "{button}");
        assert_eq!(f.app.focus(), Focus::Sidebar, "{button}");
        press(&mut f, KeyCode::Right);
        assert!(shown(&mut f), "{button}");
    }
}

#[test]
fn a_kept_sidebar_stays_until_b() {
    let mut f = hidden();
    f.app.set_sidebar(true);
    press(&mut f, KeyCode::Left);
    press(&mut f, KeyCode::Right);
    assert!(shown(&mut f));
    press(&mut f, KeyCode::Char('b'));
    assert!(!shown(&mut f) && !f.app.chrome().sidebar());
}

#[test]
fn leaving_the_full_screen_from_the_sidebar_keeps_the_choice() {
    let mut f = hidden();
    press(&mut f, KeyCode::Right);
    press(&mut f, KeyCode::Char('z'));
    assert!(f.app.any_maximized());
    f.app.set_focus(Focus::Sidebar);
    f.app.unmaximize();
    assert!(shown(&mut f) && !f.app.chrome().sidebar());
    press(&mut f, KeyCode::Right);
    assert!(!shown(&mut f));
}

#[test]
fn the_button_points_back_in_while_it_would_keep_the_sidebar() {
    for (icons, keeps, hides) in [(false, "»", "«"), (true, "\u{f101}", "\u{f100}")] {
        let mut f = Fixture::standard().with_size(127, 24);
        if icons {
            f = f.with_icons();
        }
        let mut f = f.build();
        f.app.set_sidebar(false);
        f.screen();
        press(&mut f, KeyCode::Left);
        assert_eq!(arrow(&mut f), keeps);
        press(&mut f, KeyCode::Char('b'));
        assert_eq!(arrow(&mut f), hides);
    }
}
