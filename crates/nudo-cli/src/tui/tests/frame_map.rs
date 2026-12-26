//! The contract between drawing and the state: `view::draw` only reads the app and returns
//! a `FrameMap`, and nothing the frame decided (offsets, where the panels are) reaches the
//! app until `App::drawn` takes it in.

use ratatui::layout::Position;

use super::*;

/// Draws a frame of `app` without keeping it.
fn draw_only(app: &App, width: u16, height: u16) -> crate::tui::app::frame_map::FrameMap {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    let mut map = None;
    terminal.draw(|f| map = Some(view::draw(f, app))).unwrap();
    map.expect("a frame")
}

/// A fixture with `count` more projects than the standard one, on the view of the last of
/// them, so that the sidebar of a short window has to scroll to show it.
fn many_projects(count: usize) -> Fixture {
    let extra: Vec<_> = (0..count)
        .map(|i| project(&format!("p{i:02}"), ProjectKind::Git))
        .collect();
    let last = extra.last().expect("some projects").project.id;
    let mut f = Fixture::standard().with_projects(extra).build();
    f.app.open_view(View::Project(last));
    f
}

#[test]
fn drawing_changes_nothing_until_the_frame_is_kept() {
    // The last task is out of sight in a short window, and the help does not fit in it.
    let mut f = fixture();
    f.press(KeyCode::End);
    f.press(KeyCode::Char('?'));
    let scroll = f.app.scroll();

    let map = draw_only(&f.app, 100, 10);
    assert!(
        map.scroll.list > 0,
        "the frame scrolled the list to the selection"
    );
    assert!(map.list.is_some() && map.help_scroll().is_some());
    assert_eq!(f.app.scroll(), scroll, "the app has not taken it in");
    assert!(f.app.frame_map().list.is_none(), "nothing to click yet");
    // Not kept, the help is as before any frame: a key that does not
    // move closes it.
    let mut unkept = fixture();
    unkept.press(KeyCode::Char('?'));
    draw_only(&unkept.app, 100, 10);
    unkept.press(KeyCode::Down);
    unkept.press(KeyCode::Char('x'));
    assert_eq!(*unkept.app.modal(), Modal::None);

    f.app.drawn(map);
    assert_eq!(f.app.scroll().list, f.app.frame_map().scroll.list);
    assert!(f.app.scroll().list > 0);
    assert!(f.app.frame_map().list.is_some());
    // Kept, the help knows it does not fit: the arrows scroll it.
    f.press(KeyCode::Down);
    assert!(matches!(f.app.modal(), Modal::Help(_)));
}

#[test]
fn a_click_before_any_frame_does_nothing() {
    let mut f = fixture();
    let (view, focus, selected) = (f.app.list().view(), f.app.focus(), f.app.list().selected());
    for at in [(1, 1), (5, 4), (40, 6), (90, 10)] {
        assert_eq!(click(&mut f.app, at), None);
    }
    assert_eq!(
        (f.app.list().view(), f.app.focus(), f.app.list().selected()),
        (view, focus, selected)
    );
    assert!(!f.app.detail_open());
}

#[test]
fn each_frame_starts_a_new_map() {
    let mut f = fixture();
    f.press(KeyCode::Right);
    render(&mut f.app, 127, 20);
    let map = f.app.frame_map();
    assert!(map.sidebar.is_some() && map.list.is_some() && map.detail().is_some());
    assert!(map.beside);
    assert_eq!(map.nav, None);

    // Too narrow for the sidebar, the detail takes the whole width.
    f.app.set_sidebar_fits(false);
    render(&mut f.app, 50, 20);
    let map = f.app.frame_map();
    assert!(
        map.sidebar.is_none(),
        "the sidebar of the last frame is gone"
    );
    assert!(map.list.is_none(), "and so is the list");
    assert!(map.detail().is_some());
    assert!(!map.beside);
    assert!(map.nav.is_some(), "the button back to the list");
}

#[test]
fn the_wheel_past_the_end_is_capped_by_the_next_frame() {
    let mut f = many_projects(12);
    render(&mut f.app, 100, 8);
    let shown = f.app.scroll().sidebar;
    assert!(shown > 0, "the last view is in sight, at the end");
    let inner = f.app.frame_map().sidebar.as_ref().expect("a sidebar").inner;
    let at = (inner.x + 2, inner.y + 1);
    for _ in 0..100 {
        f.app
            .handle_mouse(mouse(MouseEventKind::ScrollDown, at), Instant::now());
    }
    assert_eq!(
        f.app.scroll().sidebar,
        shown + 300,
        "the wheel goes as far as it is turned, three lines a notch"
    );

    render(&mut f.app, 100, 8);
    let last = f.app.scroll().sidebar;
    assert_eq!(last, shown, "the view was the last line");
    render(&mut f.app, 100, 8);
    assert_eq!(f.app.scroll().sidebar, last, "a capped offset stays");

    // From the end, a turn up scrolls at once: the frame left nothing past it.
    f.app
        .handle_mouse(mouse(MouseEventKind::ScrollUp, at), Instant::now());
    render(&mut f.app, 100, 8);
    assert_eq!(f.app.scroll().sidebar, last - 3);
}

#[test]
fn the_detail_scroll_is_capped_by_the_frame() {
    let mut f = fixture();
    select(&mut f.app, f.later);
    f.press(KeyCode::Right);
    f.press(KeyCode::End);
    let end = f.app.detail_scroll().expect("an open task");
    assert!(
        end > 1_000,
        "the key asks for the end, whatever it is: {end}"
    );

    let screen = render(&mut f.app, 127, 8);
    let last = f.app.detail_scroll().unwrap();
    assert!(last > 0 && last < 100, "{last}\n{screen}");
    // Up from there scrolls at once: the frame left nothing past the last line.
    f.press(KeyCode::Up);
    assert_eq!(f.app.detail_scroll(), Some(last - 1));
    // A taller window has room for all of it.
    render(&mut f.app, 127, 60);
    assert_eq!(f.app.detail_scroll(), Some(0));
}

#[test]
fn the_help_scroll_is_capped_by_a_taller_frame() {
    let mut f = fixture();
    f.press(KeyCode::Char('?'));
    render(&mut f.app, 60, 12);
    f.press(KeyCode::End);
    let screen = render(&mut f.app, 60, 12);
    assert!(screen.contains("Quit"), "{screen}");

    let screen = render(&mut f.app, 60, 61);
    assert!(screen.contains("Navigation"), "back to the top:\n{screen}");
    // Everything fits, so there is nothing to scroll: movement keeps it open and the next
    // other key closes it.
    f.press(KeyCode::Up);
    assert!(matches!(f.app.modal(), Modal::Help(_)));
    f.press(KeyCode::Char('x'));
    assert_eq!(*f.app.modal(), Modal::None);
}

/// Where the sidebar's lines start on screen, as the last frame drew them.
fn sidebar_top(f: &Fixture) -> u16 {
    f.app
        .frame_map()
        .sidebar
        .as_ref()
        .expect("a sidebar")
        .inner
        .y
}

#[test]
fn the_top_margin_leaves_the_first_row_empty_and_clicks_follow_the_panels() {
    let mut f = Fixture::standard().with_size(127, 24).build();
    let without = f.screen();
    let top = sidebar_top(&f);
    f.app.set_top_margin(true);
    let with = f.screen();
    let (first, rest) = with.split_once('\n').expect("rows");
    assert!(first.trim().is_empty(), "{first:?}");
    assert_eq!(
        rest.lines().next(),
        without.lines().next(),
        "the header moves down"
    );
    assert_eq!(sidebar_top(&f), top + 1);
    // A click on a view of the sidebar, where this frame drew it, opens that view.
    let current = f.app.list().view();
    let (at, view) = {
        let sidebar = f.app.frame_map().sidebar.as_ref().expect("a sidebar");
        let x = sidebar.inner.x + 2;
        (sidebar.inner.y..sidebar.inner.bottom())
            .map(|y| Position::new(x, y))
            .find_map(|at| {
                sidebar
                    .line_at(at)
                    .filter(|v| *v != current)
                    .map(|v| (at, v))
            })
            .expect("another view in the sidebar")
    };
    f.app.handle_mouse(
        mouse(MouseEventKind::Down(MouseButton::Left), (at.x, at.y)),
        Instant::now(),
    );
    assert_eq!(f.app.list().view(), view);
    // Off again, the header is back on the first row.
    f.app.set_top_margin(false);
    assert_eq!(sidebar_top(&f), top + 1, "until the next frame");
    let screen = f.screen();
    assert_ne!(screen.lines().next().unwrap_or_default().trim(), "");
    assert_eq!(sidebar_top(&f), top);
}

#[test]
fn a_screen_of_one_row_keeps_it_with_the_top_margin() {
    let mut f = Fixture::standard().with_size(127, 1).build();
    let without = f.screen();
    f.app.set_top_margin(true);
    assert_eq!(f.screen(), without);
}
