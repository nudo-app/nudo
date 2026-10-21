//! Blocking HTTP client for the nudod API.

use std::cell::Cell;
use std::time::Duration;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use ureq::http::Response;
use ureq::{Agent, RequestBuilder};

use crate::autostart::Starter;
use crate::config::Config;
use crate::error::{Error, Result};

const DEFAULT_TIMEOUT: Duration = Duration::from_secs(10);

/// `POST /backup` runs `VACUUM INTO` and an integrity check, which on a large database
/// can take well beyond the default timeout.
pub const BACKUP_TIMEOUT: Duration = Duration::from_secs(600);

pub struct Client {
    agent: Agent,
    server: String,
    auth: Option<String>,
    /// Starts a local server when a request finds nobody listening; see [`Client::send`].
    starter: Option<Starter>,
    start_tried: Cell<bool>,
}

impl Client {
    pub fn new(config: &Config) -> Self {
        Self::with_timeout(
            config.server().to_string(),
            config.token().map(|t| format!("Bearer {t}")),
            DEFAULT_TIMEOUT,
        )
    }

    fn with_timeout(server: String, auth: Option<String>, timeout: Duration) -> Self {
        let agent = Agent::config_builder()
            .http_status_as_error(false)
            .timeout_global(Some(timeout))
            .build()
            .into();
        Client {
            agent,
            server,
            auth,
            starter: None,
            start_tried: Cell::new(false),
        }
    }

    /// Lets requests start the local server if it is down. Does nothing for remote
    /// servers or when autostart is disabled.
    pub fn with_autostart(mut self, config: &Config) -> Self {
        self.starter = Starter::new(config);
        self
    }

    pub fn health(&self) -> Result<()> {
        self.get::<Value>("/health", &[]).map(|_| ())
    }

    pub fn get<T: DeserializeOwned>(&self, path: &str, query: &[(&str, String)]) -> Result<T> {
        self.send(|| {
            let mut req = self.prepare(self.agent.get(self.url(path)));
            for (key, value) in query {
                req = req.query(key, value);
            }
            req.call()
        })
    }

    pub fn post<B: Serialize, T: DeserializeOwned>(&self, path: &str, body: &B) -> Result<T> {
        self.send(|| {
            self.prepare(self.agent.post(self.url(path)))
                .send_json(body)
        })
    }

    pub fn post_empty<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        self.send(|| self.prepare(self.agent.post(self.url(path))).send_empty())
    }

    /// Like [`Client::post_empty`], but waiting up to `timeout` instead of the default.
    pub fn post_empty_with_timeout<T: DeserializeOwned>(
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

    pub fn patch<B: Serialize, T: DeserializeOwned>(&self, path: &str, body: &B) -> Result<T> {
        self.send(|| {
            self.prepare(self.agent.patch(self.url(path)))
                .send_json(body)
        })
    }

    pub fn delete(&self, path: &str) -> Result<()> {
        self.send(|| self.prepare(self.agent.delete(self.url(path))).call())
    }

    /// Sends the request built by `request`. If nobody is listening and this client may
    /// start the server, starts it, at most once per client, and sends the request again.
    /// Only a failed connection is retried, so the server never sees a request twice.
    fn send<T: DeserializeOwned>(
        &self,
        request: impl Fn() -> std::result::Result<Response<ureq::Body>, ureq::Error>,
    ) -> Result<T> {
        let result = self.finish(request());
        if let Err(Error::Unreachable(_)) = result
            && let Some(starter) = &self.starter
            // Marked before starting: the start polls `health` on this same client.
            && !self.start_tried.replace(true)
        {
            starter.start(self)?;
            return self.finish(request());
        }
        result
    }

    /// Adds what every request carries: the bearer token, if any.
    fn prepare<B>(&self, req: RequestBuilder<B>) -> RequestBuilder<B> {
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
                Error::Unreachable(format!("cannot reach nudod at {}: {e}", self.server))
            } else {
                Error::Transport(format!(
                    "no valid answer from nudod at {}: {e}",
                    self.server
                ))
            }
        })?;
        let status = response.status();
        let text = response
            .body_mut()
            .read_to_string()
            .map_err(|e| Error::Transport(format!("bad response from nudod: {e}")))?;
        let value: Value = if text.is_empty() {
            Value::Null
        } else {
            serde_json::from_str(&text)
                .map_err(|e| Error::Transport(format!("bad response from nudod: {e}")))?
        };

        if !status.is_success() {
            let field = |name: &str| value.get(name).and_then(Value::as_str).map(str::to_string);
            return Err(Error::Api {
                code: field("code").unwrap_or_else(|| status.as_u16().to_string()),
                message: field("error").unwrap_or_else(|| format!("nudod answered {status}")),
            });
        }
        serde_json::from_value(value)
            .map_err(|e| Error::Transport(format!("unexpected response from nudod: {e}")))
    }
}

/// Whether the request failed before any connection was made, i.e. nothing is listening.
/// A server that accepted the connection but answered late or badly is not unreachable.
fn is_unreachable(err: &ureq::Error) -> bool {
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

#[cfg(test)]
mod tests {
    use std::io::{ErrorKind, Read, Write};
    use std::net::TcpListener;
    use std::thread;
    use std::time::Duration;

    use serde_json::Value;
    use ureq::{Error, Timeout};

    use super::{Client, is_unreachable};

    /// Serves `requests` connections, each answering `{}` after `delay`.
    fn slow_server(delay: Duration, requests: usize) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        thread::spawn(move || {
            for stream in listener.incoming().take(requests) {
                let mut stream = stream.unwrap();
                let mut buf = [0; 1024];
                let _ = stream.read(&mut buf);
                thread::sleep(delay);
                let _ = stream.write_all(
                    b"HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{}",
                );
            }
        });
        format!("http://{addr}")
    }

    #[test]
    fn per_request_timeout_overrides_the_default() {
        let server = slow_server(Duration::from_millis(300), 2);
        let client = Client::with_timeout(server, None, Duration::from_millis(100));

        let err = client.post_empty::<Value>("/backup").unwrap_err();
        assert!(matches!(err, crate::error::Error::Transport(_)), "{err:?}");

        client
            .post_empty_with_timeout::<Value>("/backup", Duration::from_secs(5))
            .unwrap();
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
}
