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
        self.send(Retry::Read, || {
            self.prepare(self.agent.get(self.url(path))).call()
        })
    }

    /// [`Client::get`] sent once, without retries: for probes that ask whether nudod is up
    /// right now, such as the polls of the autostart.
    pub(super) fn get_once<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        self.send(Retry::Never, || {
            self.prepare(self.agent.get(self.url(path))).call()
        })
    }

    /// Like [`Client::get`], but waiting up to `timeout` instead of the default.
    pub(super) fn get_with_timeout<T: DeserializeOwned>(
        &self,
        path: &str,
        timeout: Duration,
    ) -> Result<T> {
        // A request that may take minutes is not one that a restart interrupted.
        self.send(Retry::Never, || {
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
        self.send(Retry::Write, || {
            self.prepare(self.agent.post(self.url(path)))
                .send_json(body)
        })
    }

    pub(super) fn post_empty<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        self.send(Retry::Write, || {
            self.prepare(self.agent.post(self.url(path))).send_empty()
        })
    }

    /// [`Client::post_empty`] sent once, without retries.
    pub(super) fn post_empty_once<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        self.send(Retry::Never, || {
            self.prepare(self.agent.post(self.url(path))).send_empty()
        })
    }

    /// Like [`Client::post_empty`], but waiting up to `timeout` instead of the default.
    pub(super) fn post_empty_with_timeout<T: DeserializeOwned>(
        &self,
        path: &str,
        timeout: Duration,
    ) -> Result<T> {
        // A request that may take minutes is not one that a restart interrupted.
        self.send(Retry::Never, || {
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
        self.send(Retry::Write, || {
            self.prepare(self.agent.patch(self.url(path)))
                .send_json(body)
        })
    }

    pub(super) fn put<B: Serialize, T: DeserializeOwned>(&self, path: &str, body: &B) -> Result<T> {
        self.send(Retry::Write, || {
            self.prepare(self.agent.put(self.url(path))).send_json(body)
        })
    }

    pub(super) fn delete(&self, path: &str) -> Result<()> {
        self.send(Retry::Write, || {
            self.prepare(self.agent.delete(self.url(path))).call()
        })
    }

    /// Sends the request built by `request`. If it could not even connect and this client
    /// may start the server, starts it, at most once per client, and sends it again.
    ///
    /// Then, while `retry` allows it, it sends the request again after each of
    /// [`Client::retry_pauses`], so that a nudod that is restarting is waited for instead
    /// of failing (ADR 0177). A write is sent again only when it certainly never reached
    /// nudod, so the server never sees one twice: a connection reset after sending is
    /// returned as it is, because the server may have acted on the request.
    fn send<T: DeserializeOwned>(
        &self,
        retry: Retry,
        request: impl Fn() -> std::result::Result<Response<ureq::Body>, ureq::Error>,
    ) -> Result<T> {
        let mut pauses = self.retry_pauses.iter();
        let mut waited = Duration::ZERO;
        loop {
            let response = request();
            if matches!(&response, Err(e) if failed_before_sending(e))
                && let Some(starter) = &self.starter
                // Marked before starting: the start polls `health` on this same client.
                && !self.start_tried.replace(true)
            {
                starter.start(self)?;
                continue;
            }
            let again = retry.allows(&response);
            if again && let Some(pause) = pauses.next() {
                drop(response);
                std::thread::sleep(*pause);
                waited += *pause;
                continue;
            }
            let gave_up = (again && !waited.is_zero()).then_some(waited);
            return self.finish(response, gave_up);
        }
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

    /// Turns the answer into a value or an [`Error`]. `gave_up` is how long the request was
    /// retried for, when it still failed in a way that would have been retried: the message
    /// says so, while the variant and the code stay those of the failure.
    fn finish<T: DeserializeOwned>(
        &self,
        response: std::result::Result<Response<ureq::Body>, ureq::Error>,
        gave_up: Option<Duration>,
    ) -> Result<T> {
        let gave_up_message = |reason: String| {
            gave_up.map(|waited| {
                fl!(
                    "cli-err-gave-up",
                    server = self.server.as_str(),
                    seconds = waited.as_secs_f64(),
                    reason = reason
                )
            })
        };
        let mut response = response.map_err(|e| {
            if let Some(message) = gave_up_message(e.to_string()) {
                if is_unreachable(&e) {
                    Error::Unreachable(message)
                } else {
                    Error::Transport(message)
                }
            } else if is_unreachable(&e) {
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
                    message: {
                        let answered = fl!("cli-err-answered", status = status.to_string());
                        gave_up_message(answered.clone()).unwrap_or(answered)
                    },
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

/// The pauses between the tries of a request that nudod did not take, 3.75 s in all: about
/// what a restart of nudod takes, and short enough to wait for at a prompt (ADR 0177).
pub(super) const RETRY_PAUSES: &[Duration] = &[
    Duration::from_millis(250),
    Duration::from_millis(500),
    Duration::from_secs(1),
    Duration::from_secs(2),
];

/// Which failures of a request are worth sending it again for, because nudod did not take
/// it: it was restarting, or, for a read, a proxy in front of it could not pass it on
/// (ADR 0177).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Retry {
    /// A read: sending it twice does no harm, so any failure to reach nudod is retried,
    /// and so are the 502, 503 and 504 of a proxy.
    Read,
    /// A write: only what certainly never reached nudod, a connection that never opened.
    /// No answer of a proxy is retried: a 502 or a 504 may come after nudod got the
    /// request, and so may a 503 (Envoy answers 503 to a reset before the headers).
    Write,
    /// Sent once: probes, and requests whose own wait is already long.
    Never,
}

impl Retry {
    fn allows(self, response: &std::result::Result<Response<ureq::Body>, ureq::Error>) -> bool {
        match (self, response) {
            (Self::Never, _) => false,
            (Self::Read, Err(e)) => is_unreachable(e),
            (Self::Write, Err(e)) => failed_before_sending(e),
            (Self::Read, Ok(r)) => matches!(r.status().as_u16(), 502..=504),
            (Self::Write, Ok(_)) => false,
        }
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
    use std::io::{ErrorKind, Read, Write};
    use std::net::{TcpListener, TcpStream};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::thread;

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

    /// Pauses short enough for a test, as many as [`RETRY_PAUSES`].
    const QUICK: &[Duration] = &[Duration::from_millis(1); 4];

    /// A server on `listener` that answers each request with the next status of
    /// `statuses` and then closes the connection; the counter says how many it got.
    fn serve(listener: TcpListener, statuses: &[u16]) -> Arc<AtomicUsize> {
        let count = Arc::new(AtomicUsize::new(0));
        let seen = Arc::clone(&count);
        let statuses = statuses.to_vec();
        thread::spawn(move || {
            for status in statuses {
                let Ok((mut stream, _)) = listener.accept() else {
                    return;
                };
                read_request(&mut stream);
                seen.fetch_add(1, Ordering::SeqCst);
                let body = if status == 200 { "{}" } else { "" };
                let _ = write!(
                    stream,
                    "HTTP/1.1 {status} X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
            }
        });
        count
    }

    /// Reads one request: its head, and as much body as it says it has.
    fn read_request(stream: &mut TcpStream) {
        let mut data = Vec::new();
        let mut buf = [0; 4096];
        while !data.windows(4).any(|w| w == b"\r\n\r\n") {
            match stream.read(&mut buf) {
                Ok(0) | Err(_) => return,
                Ok(n) => data.extend_from_slice(&buf[..n]),
            }
        }
        let text = String::from_utf8_lossy(&data).to_ascii_lowercase();
        let head_end = text.find("\r\n\r\n").unwrap_or_default() + 4;
        let length: usize = text
            .lines()
            .find_map(|l| l.strip_prefix("content-length:"))
            .and_then(|v| v.trim().parse().ok())
            .unwrap_or(0);
        let mut have = data.len() - head_end;
        while have < length {
            match stream.read(&mut buf) {
                Ok(0) | Err(_) => return,
                Ok(n) => have += n,
            }
        }
    }

    fn listener() -> (TcpListener, String) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        (listener, url)
    }

    fn client(url: &str) -> Client {
        Client::with_timeout(url.to_string(), None, Duration::from_secs(5)).with_retry_pauses(QUICK)
    }

    #[test]
    fn a_read_waits_for_a_proxy_that_had_no_server() {
        let (listener, url) = listener();
        let count = serve(listener, &[503, 502, 504, 200]);
        let answer: Value = client(&url).get("/tasks").unwrap();
        assert_eq!(answer, serde_json::json!({}));
        assert_eq!(count.load(Ordering::SeqCst), 4);
    }

    #[test]
    fn a_read_gives_up_after_the_last_pause() {
        let (listener, url) = listener();
        let count = serve(listener, &[503; 5]);
        let err = client(&url).get::<Value>("/tasks").unwrap_err();
        assert_eq!(err.code(), "503");
        assert_eq!(count.load(Ordering::SeqCst), 5);
    }

    #[test]
    fn a_write_is_not_sent_again_after_a_502() {
        let (listener, url) = listener();
        let count = serve(listener, &[502, 200]);
        let err = client(&url)
            .post::<_, Value>("/tasks", &serde_json::json!({}))
            .unwrap_err();
        assert_eq!(err.code(), "502");
        assert_eq!(count.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn a_write_is_not_sent_again_after_a_503() {
        let (listener, url) = listener();
        let count = serve(listener, &[503, 200]);
        let err = client(&url)
            .post::<_, Value>("/tasks", &serde_json::json!({}))
            .unwrap_err();
        assert_eq!(err.code(), "503");
        assert_eq!(count.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn a_write_is_not_sent_again_when_the_connection_closes_unanswered() {
        let (listener, url) = listener();
        let count = Arc::new(AtomicUsize::new(0));
        let seen = Arc::clone(&count);
        thread::spawn(move || {
            while let Ok((mut stream, _)) = listener.accept() {
                read_request(&mut stream);
                seen.fetch_add(1, Ordering::SeqCst);
                // Read, then closed without an answer, as a nudod killed mid-request.
                drop(stream);
            }
        });
        let err = client(&url)
            .post::<_, Value>("/tasks", &serde_json::json!({}))
            .unwrap_err();
        assert_eq!(err.code(), "transport");
        thread::sleep(Duration::from_millis(50));
        assert_eq!(count.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn a_write_waits_for_a_server_that_comes_back() {
        // Long enough for the server to come back before the last try.
        const PAUSES: &[Duration] = &[Duration::from_millis(100); 6];
        let (listener, url) = listener();
        let addr = listener.local_addr().unwrap();
        drop(listener);
        let back = thread::spawn(move || {
            thread::sleep(Duration::from_millis(100));
            serve(TcpListener::bind(addr).unwrap(), &[200, 200])
        });
        let client =
            Client::with_timeout(url, None, Duration::from_secs(5)).with_retry_pauses(PAUSES);
        let answer: Value = client.post("/tasks", &serde_json::json!({})).unwrap();
        assert_eq!(answer, serde_json::json!({}));
        assert_eq!(back.join().unwrap().load(Ordering::SeqCst), 1);
    }

    #[test]
    fn without_retries_a_request_is_sent_once() {
        let (listener, url) = listener();
        let count = serve(listener, &[503, 200]);
        let err = client(&url)
            .without_retries()
            .get::<Value>("/tasks")
            .unwrap_err();
        assert_eq!(err.code(), "503");
        assert_eq!(count.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn a_probe_is_sent_once() {
        let (listener, url) = listener();
        let count = serve(listener, &[503, 200]);
        assert_eq!(
            client(&url)
                .get_once::<Value>("/health")
                .unwrap_err()
                .code(),
            "503"
        );
        assert_eq!(count.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn a_late_answer_is_not_waited_for_again() {
        let (listener, url) = listener();
        let count = Arc::new(AtomicUsize::new(0));
        let seen = Arc::clone(&count);
        thread::spawn(move || {
            let mut open = Vec::new();
            while let Ok((mut stream, _)) = listener.accept() {
                read_request(&mut stream);
                seen.fetch_add(1, Ordering::SeqCst);
                // Never answers.
                open.push(stream);
            }
        });
        let client =
            Client::with_timeout(url, None, Duration::from_millis(200)).with_retry_pauses(QUICK);
        let err = client.get::<Value>("/tasks").unwrap_err();
        assert_eq!(err.code(), "transport");
        thread::sleep(Duration::from_millis(50));
        assert_eq!(count.load(Ordering::SeqCst), 1);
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
