//! Asks GitHub for the latest release of nudo, on a thread of its own, and sends the answer
//! through the TUI's one background channel (ADR 0161).
//!
//! What to ask and when is decided before: [`Update::is_due`](crate::tui::shared::update::Update::is_due).
//! The request and the clock are handed in, so that a test never reaches the network. Any
//! failure is silence: no network, a rate limit (403), a 404 or a body that is not what was
//! expected all leave the answer empty, and the next try is a day away.

use std::sync::mpsc::Sender;
use std::time::Duration;

use ureq::Agent;

use crate::tui::shared::update::{self, LATEST_URL};

/// How long the request may take, all told.
const TIMEOUT: Duration = Duration::from_secs(5);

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

/// The latest release GitHub knows of, as `X.Y.Z`; `None` for anything that goes wrong.
pub fn fetch_latest() -> Option<String> {
    fetch_from(LATEST_URL, nudo_core::VERSION)
}

/// [`fetch_latest`] from `url`, as `nudo/<semver of version>`. Only the tag is read, so
/// nothing of the user is sent but that agent.
fn fetch_from(url: &str, version: &str) -> Option<String> {
    let agent: Agent = Agent::config_builder()
        .timeout_global(Some(TIMEOUT))
        .build()
        .into();
    let semver = update::clean(version)?;
    let mut response = agent
        .get(url)
        .header("User-Agent", format!("nudo/{semver}"))
        .header("Accept", "application/vnd.github+json")
        .call()
        .ok()?;
    let body = response.body_mut().read_to_string().ok()?;
    update::parse_latest(&body)
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};
    use std::net::TcpListener;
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

    /// Serves `response` once on a local port, and returns what the client asked for.
    fn serve_once(response: &'static str) -> (String, std::thread::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/latest", listener.local_addr().unwrap());
        let handle = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buffer = [0; 2048];
            let read = stream.read(&mut buffer).unwrap();
            stream.write_all(response.as_bytes()).unwrap();
            String::from_utf8_lossy(&buffer[..read]).into_owned()
        });
        (url, handle)
    }

    const OK: &str = "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 21\r\nConnection: close\r\n\r\n{\"tag_name\":\"v0.9.1\"}";

    #[test]
    fn the_tag_of_the_answer_is_the_latest_version_and_the_agent_names_nudo() {
        let (url, server) = serve_once(OK);
        assert_eq!(fetch_from(&url, "0.2.0+abc1234").as_deref(), Some("0.9.1"));
        let request = server.join().unwrap().to_lowercase();
        assert!(request.contains("user-agent: nudo/0.2.0\r\n"), "{request}");
    }

    #[test]
    fn a_rate_limit_a_missing_release_and_odd_json_are_silence() {
        for response in [
            "HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
            "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
            "HTTP/1.1 200 OK\r\nContent-Length: 6\r\nConnection: close\r\n\r\n<html>",
        ] {
            let (url, server) = serve_once(response);
            assert_eq!(fetch_from(&url, "0.2.0"), None, "{response}");
            server.join().unwrap();
        }
    }

    #[test]
    fn no_server_is_silence_too() {
        let url = {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            format!("http://{}/latest", listener.local_addr().unwrap())
        };
        assert_eq!(fetch_from(&url, "0.2.0"), None);
    }
}
