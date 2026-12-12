//! The HTTP transport of the client: one request, its headers, its timeout, and how its
//! answer becomes a value or an [`Error`]. The routes call it from `client.rs`.

use std::time::Duration;

use nudo_core::api::{CLIENT_HEADER, ErrorBody, SESSION_HEADER};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use ureq::RequestBuilder;
use ureq::http::Response;

use super::{Client, MAX_RESPONSE_BYTES};
use crate::error::{Error, Reason, Result, Subject};

impl Client {
    pub(super) fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        self.send(|| self.prepare(self.agent.get(self.url(path))).call())
    }

    /// Like [`Client::get`], but waiting up to `timeout` instead of the default.
    pub(super) fn get_with_timeout<T: DeserializeOwned>(
        &self,
        path: &str,
        timeout: Duration,
    ) -> Result<T> {
        self.send(|| {
            self.prepare(self.agent.get(self.url(path)))
                .config()
                .timeout_global(Some(timeout))
                .build()
                .call()
        })
    }

    pub(super) fn post<B: Serialize, T: DeserializeOwned>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<T> {
        self.send(|| {
            self.prepare(self.agent.post(self.url(path)))
                .send_json(body)
        })
    }

    pub(super) fn post_empty<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        self.send(|| self.prepare(self.agent.post(self.url(path))).send_empty())
    }

    /// Like [`Client::post_empty`], but waiting up to `timeout` instead of the default.
    pub(super) fn post_empty_with_timeout<T: DeserializeOwned>(
        &self,
        path: &str,
        timeout: Duration,
    ) -> Result<T> {
        self.send(|| {
            self.prepare(self.agent.post(self.url(path)))
                .config()
                .timeout_global(Some(timeout))
                .build()
                .send_empty()
        })
    }

    pub(super) fn patch<B: Serialize, T: DeserializeOwned>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<T> {
        self.send(|| {
            self.prepare(self.agent.patch(self.url(path)))
                .send_json(body)
        })
    }

    pub(super) fn put<B: Serialize, T: DeserializeOwned>(&self, path: &str, body: &B) -> Result<T> {
        self.send(|| self.prepare(self.agent.put(self.url(path))).send_json(body))
    }

    pub(super) fn delete(&self, path: &str) -> Result<()> {
        self.send(|| self.prepare(self.agent.delete(self.url(path))).call())
    }

    /// Sends the request built by `request`. If it could not even connect and this client
    /// may start the server, starts it, at most once per client, and sends it again.
    /// Only a request that never left is retried, so the server never sees one twice: a
    /// connection reset after sending is returned as it is, because the server may have
    /// acted on the request.
    fn send<T: DeserializeOwned>(
        &self,
        request: impl Fn() -> std::result::Result<Response<ureq::Body>, ureq::Error>,
    ) -> Result<T> {
        let response = request();
        let retry = matches!(&response, Err(e) if failed_before_sending(e));
        let result = self.finish(response);
        if retry
            && let Some(starter) = &self.starter
            // Marked before starting: the start polls `health` on this same client.
            && !self.start_tried.replace(true)
        {
            starter.start(self)?;
            return self.finish(request());
        }
        result
    }

    /// Adds what every request carries: [`CLIENT_HEADER`], without which a server with
    /// no token refuses writes, [`SESSION_HEADER`], and the bearer token, if any.
    fn prepare<B>(&self, req: RequestBuilder<B>) -> RequestBuilder<B> {
        let req = req
            .header(CLIENT_HEADER, client_id(nudo_core::VERSION))
            .header(SESSION_HEADER, self.session.to_string());
        match &self.auth {
            Some(auth) => req.header("Authorization", auth),
            None => req,
        }
    }

    fn url(&self, path: &str) -> String {
        format!("{}{path}", self.server)
    }

    fn finish<T: DeserializeOwned>(
        &self,
        response: std::result::Result<Response<ureq::Body>, ureq::Error>,
    ) -> Result<T> {
        let mut response = response.map_err(|e| {
            if is_unreachable(&e) {
                Error::Unreachable(fl!(
                    "cli-err-unreachable",
                    server = self.server.as_str(),
                    reason = e.to_string()
                ))
            } else {
                Error::Transport(fl!(
                    "cli-err-no-valid-answer",
                    server = self.server.as_str(),
                    reason = e.to_string()
                ))
            }
        })?;
        let status = response.status();
        let text = response
            .body_mut()
            .with_config()
            .limit(MAX_RESPONSE_BYTES)
            .read_to_string();
        if !status.is_success() {
            // Something in between, such as a proxy, may answer with a page of its own, or
            // with a body that cannot be read: any of them falls back to the status.
            let body = text
                .ok()
                .and_then(|t| serde_json::from_str::<ErrorBody>(&t).ok());
            return Err(match body {
                Some(body) => Error::Api {
                    code: body.code,
                    message: body.error,
                    subject: body
                        .entity
                        .zip(body.reference)
                        .map(|(entity, reference)| Subject { entity, reference }),
                    reason: body.reason.map(|name| {
                        Box::new(Reason {
                            name,
                            args: body.args,
                        })
                    }),
                },
                None => Error::Api {
                    code: status.as_u16().to_string(),
                    message: fl!("cli-err-answered", status = status.to_string()),
                    subject: None,
                    reason: None,
                },
            });
        }
        let text = text.map_err(|e| bad_response(&e))?;
        // An empty body (a 204, or `delete()`) reads as `null`, so `()` deserializes from it.
        if text.is_empty() {
            return serde_json::from_value(Value::Null).map_err(|e| unexpected_response(&e));
        }
        serde_json::from_str(&text).map_err(|e| match e.classify() {
            serde_json::error::Category::Data => unexpected_response(&e),
            _ => bad_response(&e),
        })
    }
}

/// The value of [`CLIENT_HEADER`]: `nudo/` and the version, keeping only what a header
/// value can hold (the commit in the version can come from the build environment).
pub(super) fn client_id(version: &str) -> String {
    format!("nudo/{version}")
        .chars()
        .filter(char::is_ascii_graphic)
        .collect()
}

fn unexpected_response(reason: &dyn std::fmt::Display) -> Error {
    Error::Transport(fl!(
        "cli-err-unexpected-response",
        reason = reason.to_string()
    ))
}

fn bad_response(reason: &dyn std::fmt::Display) -> Error {
    Error::Transport(fl!("cli-err-bad-response", reason = reason.to_string()))
}

/// Whether the request failed before any connection was made, i.e. nothing is listening.
/// A server that accepted the connection but answered late or badly is not unreachable.
/// It does not decide retries: a reset may come after the request was sent, see
/// [`failed_before_sending`].
pub(crate) fn is_unreachable(err: &ureq::Error) -> bool {
    use std::io::ErrorKind;
    match err {
        ureq::Error::Io(e) => matches!(
            e.kind(),
            ErrorKind::ConnectionRefused
                | ErrorKind::ConnectionReset
                | ErrorKind::ConnectionAborted
                | ErrorKind::AddrNotAvailable
                | ErrorKind::HostUnreachable
                | ErrorKind::NetworkUnreachable
                | ErrorKind::NotConnected
        ),
        ureq::Error::HostNotFound | ureq::Error::ConnectionFailed => true,
        ureq::Error::Timeout(timeout) => {
            matches!(timeout, ureq::Timeout::Resolve | ureq::Timeout::Connect)
        }
        _ => false,
    }
}

/// Whether the request certainly never reached a server, so sending it again cannot
/// repeat it. Narrower than [`is_unreachable`]: a reset, an abort or a missing connection
/// can happen after the request was written.
fn failed_before_sending(err: &ureq::Error) -> bool {
    use std::io::ErrorKind;
    match err {
        ureq::Error::Io(e) => matches!(
            e.kind(),
            ErrorKind::ConnectionRefused
                | ErrorKind::AddrNotAvailable
                | ErrorKind::HostUnreachable
                | ErrorKind::NetworkUnreachable
        ),
        ureq::Error::HostNotFound | ureq::Error::ConnectionFailed => true,
        ureq::Error::Timeout(timeout) => {
            matches!(timeout, ureq::Timeout::Resolve | ureq::Timeout::Connect)
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use std::io::ErrorKind;

    use ureq::{Error, Timeout};

    use super::*;

    #[test]
    fn the_client_id_is_a_valid_header_value() {
        assert_eq!(client_id("0.1.0+4485354"), "nudo/0.1.0+4485354");
        assert_eq!(client_id("0.1.0+ab c\nd\u{e9}"), "nudo/0.1.0+abcd");
    }

    #[test]
    fn only_failed_connections_are_unreachable() {
        assert!(is_unreachable(&Error::Io(
            ErrorKind::ConnectionRefused.into()
        )));
        assert!(is_unreachable(&Error::HostNotFound));
        assert!(is_unreachable(&Error::Timeout(Timeout::Connect)));

        assert!(!is_unreachable(&Error::Timeout(Timeout::Global)));
        assert!(!is_unreachable(&Error::Timeout(Timeout::RecvResponse)));
        assert!(!is_unreachable(&Error::StatusCode(500)));
    }

    #[test]
    fn a_refused_connection_failed_before_sending() {
        assert!(failed_before_sending(&Error::Io(
            ErrorKind::ConnectionRefused.into()
        )));
        assert!(failed_before_sending(&Error::HostNotFound));
        assert!(failed_before_sending(&Error::Timeout(Timeout::Connect)));
    }

    #[test]
    fn a_reset_connection_may_have_been_sent() {
        for kind in [
            ErrorKind::ConnectionReset,
            ErrorKind::ConnectionAborted,
            ErrorKind::NotConnected,
        ] {
            assert!(!failed_before_sending(&Error::Io(kind.into())), "{kind:?}");
            assert!(is_unreachable(&Error::Io(kind.into())), "{kind:?}");
        }
        assert!(!failed_before_sending(&Error::Timeout(
            Timeout::RecvResponse
        )));
    }
}
