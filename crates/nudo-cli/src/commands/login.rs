//! `nudo login <url> [code]`: pairs this machine with a server (ADR 0048). It redeems the
//! code a device got from `nudo device add` or `nudod device add` and keeps the server and
//! the token of the new session in the config file.
//!
//! Not a `Ctx` method: there is no token yet, no project, and no local server to start.

use std::io::{self, BufRead, IsTerminal, Write};

use nudo_core::api::API_VERSION_DEVICES;
use nudo_core::config::{self, Source};
use nudo_core::text::escape_line;
use serde::Serialize;

use crate::cli::LoginArgs;
use crate::client::Client;
use crate::client_settings::{Config, normalize_server_url};
use crate::config_file;
use crate::error::{Error, Result};
use crate::output::{self, JsonOutput, Style};

/// `nudo login`: where this machine is paired now. It never has the token.
#[derive(Serialize)]
pub(crate) struct LoginOutput {
    pub(crate) server: String,
    /// The name the device was given when its code was created.
    pub(crate) device: String,
}

impl JsonOutput for LoginOutput {}

pub(crate) fn run(args: &LoginArgs, config: &Config, json: bool, style: &Style) -> Result<()> {
    // `Client` keeps a URL that fails to normalize as it is, so it is checked here.
    let server = server_url(&args.url)?;
    let client = Client::anonymous(&server);
    client.require_api_version(API_VERSION_DEVICES)?;
    let code = match &args.code {
        Some(code) => code.clone(),
        None => {
            let stdin = io::stdin();
            let mut prompt = io::stderr();
            let prompt: Option<&mut dyn Write> = stdin.is_terminal().then_some(&mut prompt);
            read_code(&mut stdin.lock(), prompt)?
        }
    };
    let paired = client.pair(&code, None).map_err(|err| match err.code() {
        "invalid_code" => err.with_hint(fl!("cli-hint-login-invalid-code")),
        _ => err,
    })?;
    // The code is spent: if the file cannot be written, the next attempt needs a new one.
    // One write for both, so that a failure never leaves a new server with an old token. The
    // token goes in its URL's entry; the loose `token` is left as it is (ADR 0124).
    config_file::save_remote(&server, Some(&paired.token), true)
        .map_err(|err| err.with_hint(fl!("cli-hint-login-unsaved")))?;
    let mut stderr = io::stderr().lock();
    for key in ["server", "token"] {
        if let Some(warning) = override_warning(config, key) {
            // A warning that cannot be written must not undo a login that worked.
            let _ = writeln!(stderr, "{warning}");
        }
    }
    let out = LoginOutput {
        server,
        device: paired.device,
    };
    output::emit(json, &out, || {
        style.confirm(&fl!(
            "cli-login-done",
            server = out.server.as_str(),
            device = escape_line(&out.device).into_owned()
        ))
    })
}

/// The URL given to `nudo login`, as every request is built on it. It is a usage error if
/// it has a query or a fragment, or is not an `http` or `https` address.
pub(crate) fn server_url(raw: &str) -> Result<String> {
    let bad = || {
        Error::Usage(fl!(
            "cli-login-bad-url",
            url = escape_line(raw).into_owned()
        ))
    };
    let url = normalize_server_url(raw.trim()).map_err(|_| bad())?;
    let host = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .ok_or_else(bad)?;
    if host.is_empty() || host.starts_with('/') {
        return Err(bad());
    }
    Ok(url)
}

/// One line from `input`: the pairing code. `prompt` is where to ask for it, which is
/// only done when somebody is there to read it.
fn read_code(input: &mut impl BufRead, prompt: Option<&mut dyn Write>) -> Result<String> {
    if let Some(prompt) = prompt {
        // A prompt that cannot be shown does not stop the code from being read.
        let _ = write!(prompt, "{} ", fl!("cli-login-code-prompt"));
        let _ = prompt.flush();
    }
    let mut line = String::new();
    input
        .read_line(&mut line)
        .map_err(|e| Error::Io(fl!("cli-err-read-code", reason = e.to_string())))?;
    let code = line.trim();
    if code.is_empty() {
        return Err(Error::Usage(fl!("cli-login-no-code")));
    }
    Ok(code.to_string())
}

/// What to say if the environment sets `key` (`server` or `token`), which wins over what
/// was just saved in the file.
fn override_warning(config: &Config, key: &str) -> Option<String> {
    let (_, source) = config.effective(key, None);
    if source != Source::Env {
        return None;
    }
    let variable = config::key(key)?.env;
    Some(fl!("cli-login-env-overrides", variable = variable))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_url_is_normalized_and_must_be_http() {
        assert_eq!(
            server_url(" https://host/nudo/ ").unwrap(),
            "https://host/nudo"
        );
        assert_eq!(
            server_url("http://127.0.0.1:7777").unwrap(),
            "http://127.0.0.1:7777"
        );
        for bad in [
            "",
            "host",
            "host:7777",
            "ftp://host",
            "https://",
            "https:///x",
            "https://host/?x=1",
            "https://host/#top",
        ] {
            let err = server_url(bad).unwrap_err();
            assert_eq!(err.code(), "usage", "{bad}");
        }
    }

    #[test]
    fn the_code_is_one_line_and_the_prompt_is_optional() {
        let mut shown = Vec::new();
        let prompt: &mut dyn Write = &mut shown;
        let code = read_code(&mut " abcd-efgh \nmore".as_bytes(), Some(prompt)).unwrap();
        assert_eq!(code, "abcd-efgh");
        assert!(String::from_utf8(shown).unwrap().contains("code"));
        assert_eq!(read_code(&mut "ABCD".as_bytes(), None).unwrap(), "ABCD");
        for empty in ["", "\n", "  \n"] {
            let err = read_code(&mut empty.as_bytes(), None).unwrap_err();
            assert_eq!(err.code(), "usage", "{empty:?}");
        }
    }
}
