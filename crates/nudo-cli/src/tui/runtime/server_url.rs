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

/// How long each request waits: the footer holds the keys meanwhile.
const TIMEOUT: Duration = Duration::from_secs(3);

/// The URL to save for what was typed, as every request is built on it, once the server
/// there has answered as a nudo. Off this machine's loopback, which needs no token, the
/// token kept for that server must be good there.
pub fn check(raw: &str) -> Result<String> {
    let url = server_url(raw)?;
    if is_loopback(&url) {
        verify(&url, None, false)?;
    } else {
        let config = crate::client_settings::Config::load()?;
        let token = config.token_for(&url).map(|t| format!("Bearer {t}"));
        verify(&url, token, true)?;
    }
    Ok(url)
}

/// Saves what was typed as `server` in the config file, once [`check`] passes: a remote
/// server also goes to the list of remotes, keeping the token it has there.
pub fn save(raw: &str) -> Result<EffectResult> {
    let url = match check(raw) {
        Ok(url) => url,
        // A new remote server that answers as a nudo but asks for pairing is kept without a
        // token, to pair with `nudo login`, and not made the server.
        Err(err) if err.code() == "needs_pairing" => return keep_unpaired(raw),
        Err(err) => return Err(err),
    };
    if crate::autostart::is_local(&url) {
        crate::config_file::set_local_server(&url)?;
    } else {
        crate::config_file::save_remote(&url, None, true)?;
    }
    Ok(saved())
}

/// Keeps the remote server `raw` without a token, if the list has not got it yet; if it has,
/// its refusal stands.
fn keep_unpaired(raw: &str) -> Result<EffectResult> {
    let url = server_url(raw)?;
    if !crate::config_file::add_unpaired(&url)? {
        return Err(Error::Refused {
            code: "needs_pairing",
            message: fl!("tui-settings-server-needs-pairing", url = url.as_str()),
        });
    }
    Ok(EffectResult {
        feedback: Some(Feedback::ServerAddedUnpaired(url)),
        ..Default::default()
    })
}

/// Makes the remote server `url`, one of those kept, the server, once [`check`] passes with
/// the token kept for it.
pub fn switch(url: &str) -> Result<EffectResult> {
    let url = check(url)?;
    crate::config_file::save_remote(&url, None, true)?;
    Ok(saved())
}

/// Removes the remote server `url` and its token from the config file, which makes the
/// server the local nudod if it was that one. No server is asked: the device stays paired
/// there.
pub fn remove(url: &str) -> Result<EffectResult> {
    crate::config_file::remove_remote(url)?;
    Ok(EffectResult {
        feedback: Some(Feedback::RemoteRemoved(url.to_string())),
        ..Default::default()
    })
}

fn saved() -> EffectResult {
    EffectResult {
        feedback: Some(Feedback::ServerSaved),
        ..Default::default()
    }
}

/// Makes the server the local nudod of the default address, which nudo starts when it
/// needs it. The remote servers stay in the config file. Nothing is checked: nothing may
/// run there until nudo starts it.
pub fn use_local() -> Result<EffectResult> {
    crate::config_file::use_local()?;
    Ok(saved())
}

/// Asks `url` for its health, as `nudo login` does, and with `with_token` tries `auth` (the
/// `Authorization` value kept for that server, if any) on a route that needs one.
fn verify(url: &str, auth: Option<String>, with_token: bool) -> Result<()> {
    let anonymous = Client::with_timeout(url.to_string(), None, TIMEOUT).without_retries();
    let health = anonymous.health()?;
    if health.status != "ok" {
        return Err(Error::Refused {
            code: "not_nudo",
            message: fl!("tui-settings-server-not-nudo", url = url),
        });
    }
    anonymous.require_api_version(API_VERSION_DEVICES)?;
    if with_token
        && let Err(err) = Client::with_timeout(url.to_string(), auth, TIMEOUT)
            .without_retries()
            .projects(None)
    {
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
            let err = check(raw).unwrap_err();
            assert!(matches!(err, Error::Usage(_)), "{raw}: {err:?}");
        }
    }

    #[test]
    fn a_server_that_does_not_answer_is_refused() {
        let free = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", free.local_addr().unwrap());
        drop(free);
        assert!(matches!(check(&url), Err(Error::Unreachable(_))));
    }

    #[test]
    fn a_server_that_is_not_nudo_is_refused() {
        let page = serve("<html>hello</html>", (404, "nope"));
        assert!(matches!(check(&page), Err(Error::Transport(_))));
        let other = serve(r#"{"status":"starting","version":"1"}"#, (404, "nope"));
        let err = check(&other).unwrap_err();
        assert_eq!(err.code(), "not_nudo");
    }

    #[test]
    fn a_server_with_an_old_api_level_is_refused() {
        let old = serve(r#"{"status":"ok","version":"0.0.1"}"#, (404, "nope"));
        assert_eq!(check(&old).unwrap_err().code(), "server_too_old");
    }

    #[test]
    fn a_valid_server_gives_the_address_without_trailing_slashes() {
        let url = serve(NUDO, UNAUTHORIZED);
        // On loopback no token is needed, so the 401 of the other routes does not matter.
        assert_eq!(check(&format!("{url}//")).unwrap(), url);
    }

    #[test]
    fn a_server_that_asks_for_pairing_is_refused_with_the_command() {
        let url = serve(NUDO, UNAUTHORIZED);
        let err = verify(&url, Some("Bearer secret".into()), true).unwrap_err();
        assert_eq!(err.code(), "needs_pairing");
        let text = err.localized();
        assert!(text.contains("nudo login"), "{text}");
        assert!(text.contains(&url), "{text}");
        let revoked = serve(NUDO, (401, r#"{"error":"no","code":"session_revoked"}"#));
        assert_eq!(
            verify(&revoked, Some("Bearer secret".into()), true)
                .unwrap_err()
                .code(),
            "needs_pairing"
        );
    }

    #[test]
    fn a_server_that_accepts_the_token_passes() {
        let url = serve(NUDO, (200, "[]"));
        verify(&url, Some("Bearer secret".into()), true).unwrap();
    }

    /// A server that accepts only the bearer token `good` on routes other than `/health`.
    fn serve_for(good: &'static str) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            for mut stream in listener.incoming().flatten() {
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut request = String::new();
                loop {
                    let mut line = String::new();
                    if reader.read_line(&mut line).unwrap() <= 2 {
                        break;
                    }
                    request.push_str(&line.to_ascii_lowercase());
                }
                let (status, body) = if request.contains("/health") {
                    (200, NUDO)
                } else if request.contains(&format!("authorization: bearer {good}")) {
                    (200, "[]")
                } else {
                    UNAUTHORIZED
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

    #[test]
    fn the_token_kept_for_the_server_is_the_one_checked() {
        let url = serve_for("own");
        verify(&url, Some("Bearer own".into()), true).unwrap();
        let err = verify(&url, Some("Bearer other".into()), true).unwrap_err();
        assert_eq!(err.code(), "needs_pairing");
        let err = verify(&url, None, true).unwrap_err();
        assert_eq!(err.code(), "needs_pairing");
    }

    #[test]
    fn any_other_failure_of_the_token_check_is_reported_as_it_is() {
        let url = serve(NUDO, (500, r#"{"error":"boom","code":"internal"}"#));
        assert_eq!(
            verify(&url, Some("Bearer secret".into()), true)
                .unwrap_err()
                .code(),
            "internal"
        );
    }
}
