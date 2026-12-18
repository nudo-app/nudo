//! Asks GitHub for the latest release of nudo, on a thread of its own, and sends the answer
//! through the TUI's one background channel (ADR 0161).
//!
//! What to ask and when is decided before: [`Update::start`](crate::tui::shared::update::Update::start),
//! which the loop asks on every turn: a TUI that stays open asks again when it is due. The
//! request and the clock are handed in, so that a test never reaches the network. Any
//! failure is silence: no network, a rate limit (403), a 404 or a body that is not what was
//! expected all leave the answer empty, and the next try is two hours away.

use std::sync::Arc;
use std::sync::mpsc::Sender;

/// What the loop needs to ask for the latest release: the request and the clock, which a
/// test replaces so that it never reaches the network.
#[derive(Clone)]
pub struct UpdateCheck {
    fetch: Arc<dyn Fn() -> Option<String> + Send + Sync>,
    now: Arc<dyn Fn() -> i64 + Send + Sync>,
}

impl UpdateCheck {
    /// Asks `fetch` for the latest version, by the clock `now`.
    pub fn new(
        fetch: impl Fn() -> Option<String> + Send + Sync + 'static,
        now: impl Fn() -> i64 + Send + Sync + 'static,
    ) -> Self {
        Self {
            fetch: Arc::new(fetch),
            now: Arc::new(now),
        }
    }

    /// GitHub's latest release, by the system clock.
    pub fn github() -> Self {
        Self::new(crate::latest_release::fetch_latest, unix_now)
    }

    /// The clock.
    pub fn now(&self) -> i64 {
        (self.now)()
    }

    /// Starts a request on a thread of its own; see [`spawn`].
    pub fn start<T: From<Checked> + Send + 'static>(&self, sender: Sender<T>) {
        let (fetch, now) = (self.fetch.clone(), self.now.clone());
        spawn(move || fetch(), move || now(), sender);
    }
}

/// The environment variable that turns the check off, whatever the config says.
pub const OPT_OUT: &str = "NUDO_NO_UPDATE_CHECK";

/// Whether the check is on: `setting` is `update_check` (or `NUDO_UPDATE_CHECK`), and
/// `opt_out` the value of [`OPT_OUT`], which turns it off when it is set to anything but
/// empty or `0`.
pub fn enabled(setting: bool, opt_out: Option<&std::ffi::OsStr>) -> bool {
    setting && opt_out.is_none_or(|value| value.is_empty() || value == "0")
}

/// What a check found, and when it ran.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checked {
    /// The latest version, `X.Y.Z`; `None` when the check failed.
    pub latest: Option<String>,
    /// When it ran, in seconds since the epoch.
    pub at: i64,
}

/// Runs `fetch` on a thread and sends what it found, once, through `sender`. `now` is the
/// clock, read when the request ends.
pub fn spawn<T: From<Checked> + Send + 'static>(
    fetch: impl FnOnce() -> Option<String> + Send + 'static,
    now: impl FnOnce() -> i64 + Send + 'static,
    sender: Sender<T>,
) {
    std::thread::spawn(move || {
        let latest = fetch();
        // The loop may be gone by now.
        let _ = sender.send(Checked { latest, at: now() }.into());
    });
}

/// The seconds since the epoch on the system clock.
pub fn unix_now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .and_then(|since| i64::try_from(since.as_secs()).ok())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;

    use super::*;

    #[test]
    fn the_check_is_off_by_the_setting_or_by_the_opt_out() {
        let set = |value: &'static str| Some(std::ffi::OsStr::new(value));
        assert!(enabled(true, None));
        assert!(enabled(true, set("")));
        assert!(enabled(true, set("0")));
        assert!(!enabled(true, set("1")));
        assert!(!enabled(false, None));
        assert!(!enabled(false, set("0")));
    }

    #[test]
    fn the_answer_comes_through_the_channel_with_the_time_of_the_clock() {
        let (tx, rx) = mpsc::channel::<Checked>();
        spawn(|| Some("0.3.0".into()), || 42, tx);
        let got = rx.recv().unwrap();
        assert_eq!(
            got,
            Checked {
                latest: Some("0.3.0".into()),
                at: 42
            }
        );
    }

    #[test]
    fn a_failed_request_still_reports_when_it_ran() {
        let (tx, rx) = mpsc::channel::<Checked>();
        spawn(|| None, || 7, tx);
        let got = rx.recv().unwrap();
        assert_eq!(
            got,
            Checked {
                latest: None,
                at: 7
            }
        );
    }
}
