//! The check the settings tab makes of a server URL before it is saved (ADR 0090): it is an
//! address, a nudo answers there with an API level this build can use, and, off this
//! machine, the token in use is good there. The worker runs it, since it waits for the
//! network.

use std::time::Duration;

use nudo_core::api::API_VERSION_DEVICES;

use super::effect::{EffectResult, Feedback};
use crate::client::Client;
use crate::client_settings::is_loopback;
use crate::commands::login::server_url;
use crate::error::{Error, Result};
use crate::tui::shared::settings::Setting;

/// The key that keeps the remote server while a local one is in use.
const REMOTE_SERVER: &str = "remote_server";

/// How long each request waits: the footer holds the keys meanwhile.
const TIMEOUT: Duration = Duration::from_secs(3);

/// The URL to save for what was typed, as every request is built on it, once the server
/// there has answered as a nudo. `current` is the client in use, whose token is tried on a
/// server that is not on this machine's loopback, which needs none.
pub fn check(current: &Client, raw: &str) -> Result<String> {
    let url = server_url(raw)?;
    verify(current, &url, !is_loopback(&url))?;
    Ok(url)
}

/// Saves what was typed as `server` in the config file, once [`check`] passes.
pub fn save(current: &Client, raw: &str) -> Result<EffectResult> {
    let url = check(current, raw)?;
    if crate::autostart::is_local(&url) {
        // Going to a local server from a remote one keeps the remote one to come back to,
        // as the arrows do.
        let config = crate::client_settings::Config::load()?;
        let previous = config.server();
        if crate::autostart::is_local(previous) {
            super::settings::save(Setting::Server.key(), &url)?;
        } else {
            let pairs = [
                (Setting::Server.key(), url.as_str()),
                (REMOTE_SERVER, previous),
            ];
            crate::config_file::set_many(&pairs)?;
        }
    } else {
        // A remote server is also the one to come back to from a local one.
        crate::config_file::set_many(&[(Setting::Server.key(), &url), (REMOTE_SERVER, &url)])?;
    }
    Ok(EffectResult {
        feedback: Some(Feedback::ServerSaved),
        ..Default::default()
    })
}

/// Makes the server the local nudod of the default address, which nudo starts when it
/// needs it, and keeps `remote` to come back to. Nothing is checked: nothing may run there
/// until nudo starts it.
pub fn use_local(remote: &str) -> Result<EffectResult> {
    crate::config_file::set(REMOTE_SERVER, remote)?;
    crate::config_file::unset(Setting::Server.key())?;
    Ok(EffectResult {
        feedback: Some(Feedback::ServerSaved),
        ..Default::default()
    })
}

/// Asks `url` for its health, as `nudo login` does, and with `with_token` tries the token
/// of `current` on a route that needs one.
fn verify(current: &Client, url: &str, with_token: bool) -> Result<()> {
    let anonymous = Client::with_timeout(url.to_string(), None, TIMEOUT);
    let health = anonymous.health()?;
    if health.status != "ok" {
        return Err(Error::Refused {
            code: "not_nudo",
            message: fl!("tui-settings-server-not-nudo", url = url),
        });
    }
    anonymous.require_api_version(API_VERSION_DEVICES)?;
    if with_token && let Err(err) = current.probe(url, TIMEOUT).projects(None) {
        return Err(match err.code() {
            "unauthorized" | "session_revoked" => Error::Refused {
                code: "needs_pairing",
                message: fl!("tui-settings-server-needs-pairing", url = url),
            },
            _ => err,
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;

    use super::*;

    const NUDO: &str = r#"{"status":"ok","version":"0.0.1","api_version":3}"#;
    const UNAUTHORIZED: (u16, &str) = (401, r#"{"error":"no","code":"unauthorized"}"#);

    /// A server that answers `/health` with `health` and every other route with `other`
    /// (a status and a body), on a free port; its address.
    fn serve(health: &'static str, other: (u16, &'static str)) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            for mut stream in listener.incoming().flatten() {
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut first = String::new();
                reader.read_line(&mut first).unwrap();
                let (status, body) = if first.contains("/health") {
                    (200, health)
                } else {
                    other
                };
                let _ = write!(
                    stream,
                    "HTTP/1.1 {status} X\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                    body.len()
                );
            }
        });
        url
    }

    fn current() -> Client {
        Client::with_timeout(
            "http://127.0.0.1:1".into(),
            Some("Bearer secret".into()),
            Duration::from_secs(1),
        )
    }

    #[test]
    fn a_malformed_address_is_refused_before_any_request() {
        for raw in [
            "",
            "   ",
            "ftp://host",
            "host:8443",
            "http://",
            "http://h?x=1",
        ] {
            let err = check(&current(), raw).unwrap_err();
            assert!(matches!(err, Error::Usage(_)), "{raw}: {err:?}");
        }
    }

    #[test]
    fn a_server_that_does_not_answer_is_refused() {
        let free = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", free.local_addr().unwrap());
        drop(free);
        assert!(matches!(
            check(&current(), &url),
            Err(Error::Unreachable(_))
        ));
    }

    #[test]
    fn a_server_that_is_not_nudo_is_refused() {
        let page = serve("<html>hello</html>", (404, "nope"));
        assert!(matches!(check(&current(), &page), Err(Error::Transport(_))));
        let other = serve(r#"{"status":"starting","version":"1"}"#, (404, "nope"));
        let err = check(&current(), &other).unwrap_err();
        assert_eq!(err.code(), "not_nudo");
    }

    #[test]
    fn a_server_with_an_old_api_level_is_refused() {
        let old = serve(r#"{"status":"ok","version":"0.0.1"}"#, (404, "nope"));
        assert_eq!(
            check(&current(), &old).unwrap_err().code(),
            "server_too_old"
        );
    }

    #[test]
    fn a_valid_server_gives_the_address_without_trailing_slashes() {
        let url = serve(NUDO, UNAUTHORIZED);
        // On loopback no token is needed, so the 401 of the other routes does not matter.
        assert_eq!(check(&current(), &format!("{url}//")).unwrap(), url);
    }

    #[test]
    fn a_server_that_asks_for_pairing_is_refused_with_the_command() {
        let url = serve(NUDO, UNAUTHORIZED);
        let err = verify(&current(), &url, true).unwrap_err();
        assert_eq!(err.code(), "needs_pairing");
        let text = err.localized();
        assert!(text.contains("nudo login"), "{text}");
        assert!(text.contains(&url), "{text}");
        let revoked = serve(NUDO, (401, r#"{"error":"no","code":"session_revoked"}"#));
        assert_eq!(
            verify(&current(), &revoked, true).unwrap_err().code(),
            "needs_pairing"
        );
    }

    #[test]
    fn a_server_that_accepts_the_token_passes() {
        let url = serve(NUDO, (200, "[]"));
        verify(&current(), &url, true).unwrap();
    }

    #[test]
    fn any_other_failure_of_the_token_check_is_reported_as_it_is() {
        let url = serve(NUDO, (500, r#"{"error":"boom","code":"internal"}"#));
        assert_eq!(
            verify(&current(), &url, true).unwrap_err().code(),
            "internal"
        );
    }
}
