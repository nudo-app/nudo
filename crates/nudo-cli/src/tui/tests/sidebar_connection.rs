//! The server under the version in the sidebar: its mark by where the server is and its
//! state, and the color of its state.

use super::*;

/// Tall enough for the logo, so the connection goes under the version.
const HEIGHT: u16 = 24;

const LAPTOP: &str = "\u{f109}";
const CLOUD: &str = "\u{f4ac}";
const CLOUD_OFFLINE: &str = "\u{f4ad}";

/// The sidebar's line with the server, as the screen draws it, trimmed.
fn connection_row(f: &mut Fixture) -> String {
    let screen = render(&mut f.app, 100, HEIGHT);
    screen
        .lines()
        .map(|line| {
            line.chars()
                .take(view::SIDEBAR_WIDTH as usize)
                .collect::<String>()
        })
        .find(|line| line.contains("host:7878"))
        .unwrap_or_else(|| panic!("no server in the sidebar:\n{screen}"))
        .trim_matches(|c: char| c == '│' || c.is_whitespace())
        .to_string()
}

#[test]
fn the_connection_goes_under_the_version() {
    let mut f = Fixture::standard().with_live(Live::Connected).build();
    let screen = render(&mut f.app, 100, HEIGHT);
    let lines: Vec<&str> = screen.lines().collect();
    let version = lines
        .iter()
        .position(|line| line.contains(&format!("v{}", nudo_core::VERSION)))
        .unwrap_or_else(|| panic!("{screen}"));
    assert!(lines[version + 1].contains("● host:7878"), "{screen}");
    assert!(lines[version + 2].contains('─'), "{screen}");
}

#[test]
fn a_remote_server_is_a_cloud_crossed_out_when_offline() {
    let mut f = Fixture::standard().with_icons().build();
    f.app.set_server_is_local(false);
    for live in [Live::Connected, Live::Connecting] {
        f.app.set_live(live);
        assert_eq!(connection_row(&mut f), format!("{CLOUD} host:7878"));
    }
    f.app.set_live(Live::Offline(Offline::Dropped));
    assert_eq!(connection_row(&mut f), format!("{CLOUD_OFFLINE} host:7878"));
}

#[test]
fn a_local_server_is_a_laptop_in_every_state() {
    let mut f = Fixture::standard().with_icons().build();
    f.app.set_server_is_local(true);
    for live in [
        Live::Connected,
        Live::Connecting,
        Live::Offline(Offline::Dropped),
    ] {
        f.app.set_live(live);
        assert_eq!(connection_row(&mut f), format!("{LAPTOP} host:7878"));
    }
}

#[test]
fn without_icons_a_dot_tells_whether_it_is_connected() {
    let mut f = Fixture::standard().build();
    f.app.set_live(Live::Connected);
    assert_eq!(connection_row(&mut f), "● host:7878");
    f.app.set_live(Live::Connecting);
    assert_eq!(connection_row(&mut f), "○ host:7878");
    f.app.set_live(Live::Offline(Offline::Dropped));
    assert_eq!(connection_row(&mut f), "○ host:7878");
}

#[test]
fn the_connection_takes_the_color_of_its_state() {
    let mut f = Fixture::standard().build();
    let theme = f.app.chrome().theme();
    for (live, color) in [
        (Live::Connected, theme.success()),
        (Live::Connecting, theme.warning()),
        (Live::Offline(Offline::Dropped), theme.danger()),
    ] {
        f.app.set_live(live.clone());
        let mut terminal = Terminal::new(TestBackend::new(100, HEIGHT)).unwrap();
        draw(&mut terminal, &mut f.app);
        let buffer = terminal.backend().buffer();
        let (x, y) = (0..HEIGHT)
            .flat_map(|y| (0..view::SIDEBAR_WIDTH).map(move |x| (x, y)))
            .find(|&(x, y)| buffer[(x, y)].symbol() == "h" && buffer[(x + 1, y)].symbol() == "o")
            .expect("the server's name");
        assert_eq!(buffer[(x, y)].fg, color, "{live:?}");
    }
}

#[test]
fn a_short_sidebar_keeps_the_connection_in_sight_above_the_first_view() {
    let mut f = Fixture::standard()
        .with_live(Live::Connected)
        .at_view(View::Today)
        .build();
    // Four rows, on the first view: its own line is in sight, with the separator and the
    // connection above it, and the logo scrolled off.
    let screen = render(&mut f.app, 100, 11);
    assert!(screen.contains("▌ Today"), "{screen}");
    assert!(screen.contains("● host:7878"), "{screen}");
    assert!(!screen.contains("╭╮ ╷╷ ┌╮ ╭╮"), "{screen}");
}

#[test]
fn the_sidebar_over_the_whole_width_shows_the_server_under_the_version_too() {
    let mut f = Fixture::standard().with_size(40, 20).build();
    f.app.handle_key(key(KeyCode::Left));
    let screen = f.screen();
    assert!(screen.contains("Today"), "{screen}");
    let lines: Vec<&str> = screen.lines().collect();
    let version = lines
        .iter()
        .position(|l| l.contains(&format!("v{}", nudo_core::VERSION)))
        .unwrap();
    assert!(lines[version + 1].contains("host:7878"), "{screen}");
}
