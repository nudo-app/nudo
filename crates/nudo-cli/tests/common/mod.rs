//! The fixture shared by the end-to-end test targets: the real `nudo` binary against a
//! real nudod on a free local port.

// Each test target uses only part of the fixture.
#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use nudo_core::Store;
use serde_json::Value;
use tempfile::TempDir;

pub struct Env {
    pub server: String,
    pub token: Option<String>,
    pub tmp: TempDir,
}

impl Env {
    pub fn new() -> Self {
        Self::with_token(None)
    }

    /// A server that requires `token` as bearer token; the CLI sends it.
    pub fn with_token(token: Option<&str>) -> Self {
        let token = token.map(str::to_string);
        let server_token = token.clone();
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let server = format!("http://{}", listener.local_addr().unwrap());
        listener.set_nonblocking(true).unwrap();
        std::thread::spawn(move || {
            let runtime = tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
                .unwrap();
            runtime.block_on(async {
                let listener = tokio::net::TcpListener::from_std(listener).unwrap();
                let state = nudod::AppState::new(Store::open_in_memory().unwrap(), server_token);
                axum::serve(listener, nudod::router(state)).await.unwrap();
            });
        });
        Env {
            server,
            token,
            tmp: TempDir::new().unwrap(),
        }
    }

    pub fn path(&self, rel: &str) -> PathBuf {
        let path = self.tmp.path().join(rel);
        std::fs::create_dir_all(&path).unwrap();
        path
    }

    pub fn repo(&self, rel: &str, remote: &str) -> PathBuf {
        let dir = self.path(rel);
        git(&dir, &["init", "-q", "-b", "main"]);
        git(&dir, &["remote", "add", "origin", remote]);
        dir
    }

    /// `nudo -C <dir> <args>` against this server, isolated from the developer's
    /// environment. Tests override what they need on the returned command.
    pub fn cmd(&self, dir: &Path, args: &[&str]) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_nudo"));
        cmd.arg("-C")
            .arg(dir)
            .args(args)
            .env("NUDO_SERVER", &self.server)
            .env("NUDO_CONFIG", self.tmp.path().join("no-config.toml"))
            .env("NO_COLOR", "1")
            .env("NUDO_AUTOSTART", "0")
            // Always English, whatever the locale of the machine.
            .env("LC_ALL", "C")
            .env_remove("NUDO_LANG")
            .env_remove("LC_MESSAGES")
            .env_remove("LANG")
            .env_remove("XDG_CONFIG_HOME")
            .env("XDG_DATA_HOME", self.tmp.path().join("data"))
            .env("XDG_STATE_HOME", self.tmp.path().join("state"));
        match &self.token {
            Some(token) => cmd.env("NUDO_TOKEN", token),
            None => cmd.env_remove("NUDO_TOKEN"),
        };
        cmd
    }

    pub fn run(&self, dir: &Path, args: &[&str]) -> Output {
        self.cmd(dir, args).output().unwrap()
    }

    /// Runs and expects success; returns stdout.
    pub fn ok(&self, dir: &Path, args: &[&str]) -> String {
        let out = self.run(dir, args);
        assert!(
            out.status.success(),
            "nudo {args:?} failed:\n{}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    }

    /// Runs and expects failure; returns stderr.
    pub fn fails(&self, dir: &Path, args: &[&str]) -> String {
        let out = self.run(dir, args);
        assert!(!out.status.success(), "nudo {args:?} should have failed");
        String::from_utf8(out.stderr).unwrap()
    }

    pub fn json(&self, dir: &Path, args: &[&str]) -> Value {
        let mut args = args.to_vec();
        args.push("--json");
        serde_json::from_str(&self.ok(dir, &args)).unwrap()
    }
}

pub fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}");
}
