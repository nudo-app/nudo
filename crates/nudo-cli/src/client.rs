//! Blocking HTTP client for the nudod API.

use std::fmt;
use std::time::Duration;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use ureq::Agent;
use ureq::http::Response;

use crate::config::Config;

#[derive(Debug)]
pub enum ClientError {
    /// The server answered with an error.
    Api { code: String, message: String },
    /// The server could not be reached, or answered something unexpected.
    Transport(String),
}

impl ClientError {
    pub fn code(&self) -> &str {
        match self {
            ClientError::Api { code, .. } => code,
            ClientError::Transport(_) => "transport",
        }
    }
}

impl fmt::Display for ClientError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ClientError::Api { message, .. } => f.write_str(message),
            ClientError::Transport(message) => f.write_str(message),
        }
    }
}

pub type Result<T> = std::result::Result<T, ClientError>;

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
            server: config.server.clone(),
            auth: config.token.as_ref().map(|t| format!("Bearer {t}")),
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
            ClientError::Transport(format!("cannot reach nudod at {}: {e}", self.server))
        })?;
        let status = response.status();
        let text = response
            .body_mut()
            .read_to_string()
            .map_err(|e| ClientError::Transport(format!("bad response from nudod: {e}")))?;
        let value: Value = if text.is_empty() {
            Value::Null
        } else {
            serde_json::from_str(&text)
                .map_err(|e| ClientError::Transport(format!("bad response from nudod: {e}")))?
        };

        if !status.is_success() {
            let field = |name: &str| value.get(name).and_then(Value::as_str).map(str::to_string);
            return Err(ClientError::Api {
                code: field("code").unwrap_or_else(|| status.as_u16().to_string()),
                message: field("error").unwrap_or_else(|| format!("nudod answered {status}")),
            });
        }
        serde_json::from_value(value)
            .map_err(|e| ClientError::Transport(format!("unexpected response from nudod: {e}")))
    }
}
