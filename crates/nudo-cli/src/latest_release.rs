//! What the latest release of nudo is, and how versions compare (ADR 0161, ADR 0167).
//!
//! The TUI asks for it in the background, at most every two hours while it is open (`tui/runtime/update_check.rs`);
//! `nudo upgrade` asks for it when it is run, with no such limit. Any failure is silence
//! (`None`): no network, a rate limit (403), a 404 or a body that is not what was expected.

use std::time::Duration;

use semver::Version;
use serde::Deserialize;
use ureq::Agent;

/// Where the latest release is asked for.
pub const LATEST_URL: &str = "https://api.github.com/repos/nudo-app/nudo/releases/latest";

/// How long the request may take, all told.
const TIMEOUT: Duration = Duration::from_secs(5);

/// The latest release GitHub knows of, as `X.Y.Z`; `None` for anything that goes wrong.
pub fn fetch_latest() -> Option<String> {
    fetch_from(LATEST_URL, nudo_core::VERSION)
}

/// [`fetch_latest`] from `url`, as `nudo/<semver of version>`. Only the tag is read, so
/// nothing of the user is sent but that agent.
pub fn fetch_from(url: &str, version: &str) -> Option<String> {
    let agent: Agent = Agent::config_builder()
        .timeout_global(Some(TIMEOUT))
        .build()
        .into();
    let semver = clean(version)?;
    let mut response = agent
        .get(url)
        .header("User-Agent", format!("nudo/{semver}"))
        .header("Accept", "application/vnd.github+json")
        .call()
        .ok()?;
    let body = response.body_mut().read_to_string().ok()?;
    parse_latest(&body)
}

/// The version of a tag or a version string, without a leading `v` or `+build`.
pub fn clean(text: &str) -> Option<Version> {
    let text = text.trim();
    let text = text.strip_prefix('v').unwrap_or(text);
    let mut version = Version::parse(text).ok()?;
    version.build = semver::BuildMetadata::EMPTY;
    Some(version)
}

/// A version as people see it: without the `v` or the `+build` a build adds, keeping a
/// pre-release. What cannot be read is returned as it came.
pub fn shown(version: &str) -> String {
    clean(version).map_or_else(|| version.to_string(), |version| version.to_string())
}

/// Whether `latest` is a newer release than `current`. A pre-release is never newer than
/// the same version's release, and what cannot be read is not newer.
pub fn is_newer(latest: &str, current: &str) -> bool {
    match (clean(latest), clean(current)) {
        (Some(latest), Some(current)) => latest.pre.is_empty() && latest > current,
        _ => false,
    }
}

/// The part of GitHub's answer that matters.
#[derive(Deserialize)]
struct Release {
    tag_name: String,
}

/// The version `releases/latest` answered with, or `None` for anything else.
pub fn parse_latest(body: &str) -> Option<String> {
    let release: Release = serde_json::from_str(body).ok()?;
    clean(&release.tag_name).map(|version| version.to_string())
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};
    use std::net::TcpListener;

    use super::*;

    #[test]
    fn only_a_newer_release_is_news() {
        assert!(is_newer("0.3.0", "0.2.0"));
        assert!(is_newer("v0.3.0", "0.2.0+abc1234"));
        assert!(!is_newer("0.2.0", "0.2.0+abc1234"), "equal");
        assert!(!is_newer("0.1.9", "0.2.0"), "the local one is newer");
        assert!(!is_newer("0.3.0-rc.1", "0.2.0"), "a pre-release");
        assert!(!is_newer("nonsense", "0.2.0"));
        assert!(!is_newer("", "0.2.0"));
    }

    #[test]
    fn a_version_is_shown_without_its_build() {
        assert_eq!(shown("0.2.0+abc1234"), "0.2.0");
        assert_eq!(shown("0.3.0-rc.1+abc"), "0.3.0-rc.1");
        assert_eq!(shown("0.2.0"), "0.2.0");
        assert_eq!(shown("dev"), "dev");
    }

    #[test]
    fn the_answer_of_github_is_read_for_its_tag() {
        assert_eq!(
            parse_latest(r#"{"tag_name": "v0.3.0", "name": "x"}"#).as_deref(),
            Some("0.3.0")
        );
        assert_eq!(
            parse_latest(r#"{"tag_name": "0.3.1"}"#).as_deref(),
            Some("0.3.1")
        );
        assert_eq!(parse_latest(r#"{"message": "Not Found"}"#), None);
        assert_eq!(parse_latest(r#"{"tag_name": "latest"}"#), None);
        assert_eq!(parse_latest("<html>"), None);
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
