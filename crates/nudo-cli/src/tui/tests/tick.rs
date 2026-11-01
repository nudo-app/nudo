use std::time::{Duration, Instant};

use super::*;

fn secs(s: u64) -> Duration {
    Duration::from_secs(s)
}

#[test]
fn status_expires_after_its_time() {
    let mut f = fixture();
    let today = f.app.today;
    f.app.set_status("x", false);
    let now = f.app.status.as_ref().unwrap().since;
    assert!(!f.app.tick(now + secs(2), today, false));
    assert!(f.app.status.is_some());
    assert!(f.app.tick(now + secs(3), today, false));
    assert!(f.app.status.is_none());

    f.app.set_status("oops", true);
    let now = f.app.status.as_ref().unwrap().since;
    f.app.tick(now + secs(3), today, false);
    assert!(f.app.status.is_some());
    assert!(f.app.tick(now + secs(6), today, false));
    assert!(f.app.status.is_none());
}

#[test]
fn setting_the_same_status_again_restarts_its_timer() {
    let mut f = fixture();
    let today = f.app.today;
    f.app.set_status("x", false);
    // Shown two seconds ago, then set again.
    let status = f.app.status.as_mut().unwrap();
    status.since = status.since.checked_sub(secs(2)).unwrap();
    let first = status.since;
    f.app.set_status("x", false);
    // Past the first one's time, not the second one's.
    f.app.tick(first + secs(4), today, false);
    assert_eq!(f.app.status.as_ref().map(|s| s.text.as_str()), Some("x"));
}

#[test]
fn logo_starts_when_the_sidebar_comes_into_view() {
    let mut f = fixture();
    let today = f.app.today;
    let now = Instant::now();
    f.app.tick(now, today, false);
    assert_eq!(f.app.logo_since, None);
    f.app.tick(now, today, true);
    assert_eq!(f.app.logo_since, Some(now));
    f.app.tick(now + secs(1), today, true);
    assert_eq!(f.app.logo_since, Some(now));
    f.app.tick(now + secs(2), today, false);
    f.app.tick(now + secs(3), today, true);
    assert_eq!(f.app.logo_since, Some(now + secs(3)));
}

#[test]
fn tick_asks_for_one_frame_after_the_logo_finishes() {
    let mut f = fixture();
    let today = f.app.today;
    let now = Instant::now();
    assert!(f.app.tick(now, today, true));
    assert!(f.app.animating());
    assert!(f.app.tick(now + secs(10), today, true));
    assert!(!f.app.animating());
    assert!(!f.app.tick(now + secs(11), today, true));
}

#[test]
fn tick_updates_today() {
    let mut f = fixture();
    let now = Instant::now();
    f.app.tick(now, f.app.today, false);
    assert!(f.app.tick(now, day("2026-10-20"), false));
    assert_eq!(f.app.today, day("2026-10-20"));
    assert!(!f.app.tick(now, day("2026-10-20"), false));
}

#[test]
fn crossing_midnight_moves_today_and_asks_for_a_redraw() {
    let mut f = fixture();
    let next = f.app.today.succ_opt().unwrap();
    assert!(f.app.tick(Instant::now(), next, false));
    assert_eq!(f.app.today, next);
}
