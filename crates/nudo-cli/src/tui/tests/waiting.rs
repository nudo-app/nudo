//! What the screen says while the server is at work.

use std::time::{Duration, Instant};

use super::*;
use crate::tui::app::LoadState;

const SPINNER: &[char] = &['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧', '⠇', '⠏'];

fn spinner_shown(app: &mut App) -> bool {
    render(app, 100, 24).contains(SPINNER)
}

/// Ticks as the event loop does, `waited` after the work began.
fn tick(app: &mut App, start: Instant, waited: u64) -> bool {
    app.tick(start + Duration::from_millis(waited), day(TODAY), false)
}

#[test]
fn the_spinner_only_shows_after_a_while() {
    let mut f = fixture();
    let start = Instant::now();
    f.app.set_work(true, false, start);
    tick(&mut f.app, start, 100);
    assert!(!spinner_shown(&mut f.app), "a fast server does not flicker");
    assert!(tick(&mut f.app, start, 150), "it needs a frame");
    assert!(spinner_shown(&mut f.app));
}

#[test]
fn the_spinner_turns_and_goes_when_the_work_ends() {
    let mut f = fixture();
    let start = Instant::now();
    f.app.set_work(true, false, start);
    tick(&mut f.app, start, 150);
    assert!(!tick(&mut f.app, start, 200), "same frame, no redraw");
    assert!(tick(&mut f.app, start, 260));

    f.app
        .set_work(false, false, start + Duration::from_millis(260));
    assert!(tick(&mut f.app, start, 270));
    assert!(!spinner_shown(&mut f.app));
}

#[test]
fn work_that_goes_on_keeps_its_start() {
    let mut f = fixture();
    let start = Instant::now();
    f.app.set_work(true, false, start);
    f.app
        .set_work(true, false, start + Duration::from_millis(140));
    tick(&mut f.app, start, 160);
    assert!(spinner_shown(&mut f.app));
}

#[test]
fn a_slow_write_is_explained_in_the_footer() {
    let mut f = fixture();
    let start = Instant::now();
    f.app.set_work(true, true, start);
    tick(&mut f.app, start, 900);
    let saving = fl!("tui-saving");
    let short: String = saving.chars().take(8).collect();
    assert!(!render(&mut f.app, 100, 24).contains(&short));
    assert!(tick(&mut f.app, start, 1000));
    assert!(render(&mut f.app, 100, 24).contains(&short));

    f.app
        .set_work(false, false, start + Duration::from_millis(1100));
    assert!(tick(&mut f.app, start, 1100));
    assert!(!render(&mut f.app, 100, 24).contains(&short));
}

#[test]
fn the_explanation_wraps_with_the_margin_of_any_message() {
    let mut f = fixture();
    let start = Instant::now();
    f.app.set_work(true, true, start);
    tick(&mut f.app, start, 1000);
    let shown = render_text(&mut f.app, 40, 24);
    let last_word = fl!("tui-saving").rsplit(' ').next().unwrap().to_string();
    assert!(shown.contains(&last_word), "{shown}");
    let first_word = fl!("tui-saving").split(' ').next().unwrap().to_string();
    assert!(shown.contains(&format!(" {first_word}")), "{shown}");
}

#[test]
fn a_message_goes_before_the_explanation() {
    let mut f = fixture();
    let start = Instant::now();
    f.app.set_work(true, true, start);
    tick(&mut f.app, start, 1000);
    f.app.set_status("done", false);
    let shown = render(&mut f.app, 100, 24);
    assert!(shown.contains("done"));
    assert!(!shown.contains(&fl!("tui-saving").chars().take(8).collect::<String>()));
}

#[test]
fn the_screen_says_it_is_loading_before_the_first_data() {
    let mut app = App::new(None, day(TODAY), "test".into());
    app.set_load_state(LoadState::Loading);
    let shown = render(&mut app, 100, 24);
    assert!(shown.contains(&fl!("tui-loading")));
    assert!(!shown.contains(&fl!("tui-empty-list")));
}

#[test]
fn a_failed_start_shows_why_and_the_way_out() {
    let mut app = App::new(None, day(TODAY), "test".into());
    app.set_load_state(LoadState::Failed("the server is gone".into()));
    let shown = render(&mut app, 100, 24);
    assert!(shown.contains("the server is gone"));
    assert!(shown.contains(&fl!("tui-start-retry")));
}

#[test]
fn a_stopped_start_offers_only_the_way_out() {
    let mut app = App::new(None, day(TODAY), "test".into());
    app.set_load_state(LoadState::Stopped("restart nudo".into()));
    let shown = render(&mut app, 100, 24);
    assert!(shown.contains("restart nudo"));
    assert!(shown.contains(&fl!("tui-start-quit")));
    assert!(!shown.contains(&fl!("tui-start-retry")));
}

#[test]
fn a_reason_for_a_failed_start_keeps_its_lines() {
    let mut app = App::new(None, day(TODAY), "test".into());
    app.set_load_state(LoadState::Failed("the server is gone\nstart it".into()));
    let shown = render(&mut app, 100, 24);
    assert!(!shown.contains("gonestart"), "{shown}");
    assert!(shown.lines().any(|l| l.contains("start it")));
}

#[test]
fn a_long_reason_for_a_failed_start_wraps() {
    let mut app = App::new(None, day(TODAY), "test".into());
    app.set_load_state(LoadState::Failed(format!("{}END", "x".repeat(70))));
    let shown = render(&mut app, 50, 24);
    assert!(shown.contains("END"));
    let line = shown.lines().find(|l| l.contains("END")).unwrap();
    assert!(line.starts_with(' ') || line.contains("│ "), "{line}");
}

#[test]
fn a_slow_write_is_explained_over_an_open_input() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('a')));
    type_text(&mut f.app, "milk");
    let start = Instant::now();
    f.app.set_work(true, true, start);
    tick(&mut f.app, start, 1000);
    let saving = fl!("tui-saving");
    let short: String = saving.chars().take(8).collect();
    let shown = render(&mut f.app, 100, 24);
    assert!(shown.contains(&short), "{shown}");
    assert!(shown.contains("milk"), "{shown}");

    f.app
        .set_work(false, false, start + Duration::from_millis(1100));
    tick(&mut f.app, start, 1100);
    assert!(!render(&mut f.app, 100, 24).contains(&short));
}

#[test]
fn the_message_of_the_last_add_does_not_hide_the_explanation_over_an_input() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Char('a')));
    type_text(&mut f.app, "milk");
    f.app.set_status("Added", false);
    let start = Instant::now();
    f.app.set_work(true, true, start);
    tick(&mut f.app, start, 1000);
    let saving = fl!("tui-saving");
    let short: String = saving.chars().take(8).collect();
    assert!(render(&mut f.app, 100, 24).contains(&short));
}

#[test]
fn a_one_row_footer_keeps_the_input_over_the_explanation() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Right));
    f.app.handle_key(key(KeyCode::Char('e')));
    f.app.handle_key(ctrl('u'));
    type_text(&mut f.app, "milk");
    let start = Instant::now();
    f.app.set_work(true, true, start);
    tick(&mut f.app, start, 1000);
    let saving = fl!("tui-saving");
    let short: String = saving.chars().take(8).collect();
    let shown = render(&mut f.app, 100, 5);
    assert!(shown.contains("milk"), "{shown}");
    assert!(!shown.contains(&short), "{shown}");
}
