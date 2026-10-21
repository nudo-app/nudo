//! Blocking HTTP client for the nudod API.

use std::time::Duration;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use ureq::Agent;
use ureq::http::Response;

use crate::config::Config;
use crate::error::{Error, Result};

pub struct Client {
    agent: Agent,
    server: String,
    auth: Option<String>,
}

impl Client {
    pub fn new(config: &Config) -> Self {
        let agent = Agent::config_builder()
            .http_status_as_error(false)
            .timeout_global(Some(Duration::from_secs(10)))
            .build()
            .into();
        Client {
            agent,
            server: config.server().to_string(),
            auth: config.token().map(|t| format!("Bearer {t}")),
        }
    }

    pub fn health(&self) -> Result<()> {
        self.get::<Value>("/health", &[]).map(|_| ())
    }

    pub fn get<T: DeserializeOwned>(&self, path: &str, query: &[(&str, String)]) -> Result<T> {
        let mut req = self.agent.get(self.url(path));
        for (key, value) in query {
            req = req.query(key, value);
        }
        if let Some(auth) = &self.auth {
            req = req.header("Authorization", auth);
        }
        self.finish(req.call())
    }

    pub fn post<B: Serialize, T: DeserializeOwned>(&self, path: &str, body: &B) -> Result<T> {
        let mut req = self.agent.post(self.url(path));
        if let Some(auth) = &self.auth {
            req = req.header("Authorization", auth);
        }
        self.finish(req.send_json(body))
    }

    pub fn post_empty<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        let mut req = self.agent.post(self.url(path));
        if let Some(auth) = &self.auth {
            req = req.header("Authorization", auth);
        }
        self.finish(req.send_empty())
    }

    pub fn patch<B: Serialize, T: DeserializeOwned>(&self, path: &str, body: &B) -> Result<T> {
        let mut req = self.agent.patch(self.url(path));
        if let Some(auth) = &self.auth {
            req = req.header("Authorization", auth);
        }
        self.finish(req.send_json(body))
    }

    pub fn delete(&self, path: &str) -> Result<()> {
        let mut req = self.agent.delete(self.url(path));
        if let Some(auth) = &self.auth {
            req = req.header("Authorization", auth);
        }
        self.finish(req.call())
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
    use std::io::ErrorKind;

    use ureq::{Error, Timeout};

    use super::is_unreachable;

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
