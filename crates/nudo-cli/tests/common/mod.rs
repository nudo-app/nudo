//! The fixture shared by the end-to-end test targets: the real `nudo` binary against a
//! real nudod on a free local port.

// Each test target uses only part of the fixture.
#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use axum::response::IntoResponse;
use nudo_core::Store;
use serde_json::Value;
use tempfile::TempDir;

pub struct Env {
    pub server: String,
    pub token: Option<String>,
    pub tmp: TempDir,
    /// The server's database file, if it has one; otherwise it is in memory.
    pub db: Option<PathBuf>,
}

impl Env {
    pub fn new() -> Self {
        Self::start(None, false, false)
    }

    /// A server that requires `token` as bearer token; the CLI sends it.
    pub fn with_token(token: Option<&str>) -> Self {
        Self::start(token, false, false)
    }

    /// A server on a database file, [`Env::db`], that the test can change directly, as
    /// to seed rows that the server would no longer accept.
    pub fn with_db() -> Self {
        Self::start(None, true, false)
    }

    /// [`Env::with_token`] on a database file, as [`Env::with_db`].
    pub fn with_token_and_db(token: &str) -> Self {
        Self::start(Some(token), true, false)
    }

    /// Takes the key of the project called `name` away from it, leaving the one of a
    /// project with no folder ([`Env::with_db`]): what a member without keys inherits.
    pub fn leave_without_folder_key(&self, name: &str) {
        self.sql(
            "UPDATE projects SET key = 'project:' || id WHERE name = ?1",
            [name],
        );
    }

    /// A server whose `/projects/paths` fails, as a server that is unwell would.
    pub fn with_failing_paths() -> Self {
        Self::start(None, false, true)
    }

    fn start(token: Option<&str>, on_disk: bool, fail_paths: bool) -> Self {
        let token = token.map(str::to_string);
        let server_token = token.clone();
        let tmp = TempDir::new().unwrap();
        let db = on_disk.then(|| tmp.path().join("nudo.db"));
        let store = match &db {
            Some(path) => Store::open(path).unwrap(),
            None => Store::open_in_memory().unwrap(),
        };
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
                let state = nudod::AppState::new(store, server_token);
                let app = nudod::router(state);
                let app = if fail_paths {
                    app.layer(axum::middleware::from_fn(fail_project_paths))
                } else {
                    app
                };
                axum::serve(
                    listener,
                    app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
                )
                .await
                .unwrap();
            });
        });
        Self {
            server,
            token,
            tmp,
            db,
        }
    }

    /// Runs `sql` with `params` straight on the server's database ([`Env::with_db`]).
    pub fn sql(&self, sql: &str, params: impl rusqlite::Params) {
        let db = self.db.as_ref().expect("an Env made with Env::with_db");
        rusqlite::Connection::open(db)
            .unwrap()
            .execute(sql, params)
            .unwrap();
    }

    /// Gives every project of the server ([`Env::with_db`]) the stages of a factory, the
    /// mandatory ones and the template, as a project that was configured would have.
    pub fn give_factory_stages(&self) {
        self.sql(
            "WITH template (id, color, light, tone, blink, position) AS (
                 VALUES ('open', 6270975, 24535, 'blue', 0, 0),
                        ('needs-input', 16746375, 14090240, 'danger', 0, 1),
                        ('planning', 6291455, 34695, 'accent', 0, 2),
                        ('ready', 55135, 44800, 'success', 0, 3),
                        ('in-progress', 16776960, 11503360, 'warning', 1, 4),
                        ('on-review', 16746455, 11468935, 'magenta', 1, 5)
             )
             INSERT INTO project_stages (project_id, id, color, color_light, tone, blink, position)
             SELECT p.id, t.id, t.color, t.light, t.tone, t.blink, t.position
             FROM projects p, template t",
            [],
        );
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

    /// A git repo with no remote, which is identified by its path.
    pub fn repo_without_remote(&self, rel: &str) -> PathBuf {
        let dir = self.path(rel);
        git(&dir, &["init", "-q", "-b", "main"]);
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
            .env_remove("NUDO_TUI_THEME")
            .env_remove("NUDO_AUTHOR")
            .env_remove("LC_MESSAGES")
            .env_remove("LANG")
            .env_remove("XDG_CONFIG_HOME")
            // A home that contains no test path, so none is shown as `~/...`.
            .env("HOME", self.tmp.path().join("no-home"))
            .env("USERPROFILE", self.tmp.path().join("no-home"))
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

/// Makes `/projects/paths` fail, as a server that is unwell would.
async fn fail_project_paths(
    request: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    if request.uri().path() == "/projects/paths" {
        return axum::http::StatusCode::INTERNAL_SERVER_ERROR.into_response();
    }
    next.run(request).await
}

/// The canonical path, without the `\\?\` prefix Windows adds (project identity strips it).
pub fn real(path: &Path) -> PathBuf {
    let canonical = path.canonicalize().unwrap();
    match canonical.to_str().and_then(|p| p.strip_prefix(r"\\?\")) {
        Some(plain) => plain.into(),
        None => canonical,
    }
}
