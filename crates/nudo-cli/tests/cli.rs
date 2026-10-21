//! End to end: the real `nudo` binary against a real nudod on a free local port.

use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use nudo_core::Store;
use serde_json::Value;
use tempfile::TempDir;

struct Env {
    server: String,
    tmp: TempDir,
}

impl Env {
    fn new() -> Self {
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
                let state = nudod::AppState::new(Store::open_in_memory().unwrap(), None);
                axum::serve(listener, nudod::router(state)).await.unwrap();
            });
        });
        Env {
            server,
            tmp: TempDir::new().unwrap(),
        }
    }

    fn path(&self, rel: &str) -> PathBuf {
        let path = self.tmp.path().join(rel);
        std::fs::create_dir_all(&path).unwrap();
        path
    }

    fn repo(&self, rel: &str, remote: &str) -> PathBuf {
        let dir = self.path(rel);
        git(&dir, &["init", "-q", "-b", "main"]);
        git(&dir, &["remote", "add", "origin", remote]);
        dir
    }

    fn run(&self, dir: &Path, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_nudo"))
            .arg("-C")
            .arg(dir)
            .args(args)
            .env("NUDO_SERVER", &self.server)
            .env("NUDO_CONFIG", self.tmp.path().join("no-config.toml"))
            .env_remove("NUDO_TOKEN")
            .env("NO_COLOR", "1")
            .env("NUDO_AUTOSTART", "0")
            .env("XDG_DATA_HOME", self.tmp.path().join("data"))
            .env("XDG_STATE_HOME", self.tmp.path().join("state"))
            .output()
            .unwrap()
    }

    /// Runs and expects success; returns stdout.
    fn ok(&self, dir: &Path, args: &[&str]) -> String {
        let out = self.run(dir, args);
        assert!(
            out.status.success(),
            "nudo {args:?} failed:\n{}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    }

    /// Runs and expects failure; returns stderr.
    fn fails(&self, dir: &Path, args: &[&str]) -> String {
        let out = self.run(dir, args);
        assert!(!out.status.success(), "nudo {args:?} should have failed");
        String::from_utf8(out.stderr).unwrap()
    }

    fn json(&self, dir: &Path, args: &[&str]) -> Value {
        let mut args = args.to_vec();
        args.push("--json");
        serde_json::from_str(&self.ok(dir, &args)).unwrap()
    }
}

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}");
}

fn titles(tasks: &Value) -> Vec<&str> {
    tasks
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["title"].as_str().unwrap())
        .collect()
}

fn short(task: &Value) -> String {
    let id = task["id"].as_str().unwrap();
    id[id.len() - 6..].to_string()
}

#[test]
fn task_added_from_a_subdirectory_belongs_to_the_repo() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let sub = env.path("foo/src/deep");

    env.ok(&sub, &["add", "write", "the", "cli", "--due", "today"]);

    assert_eq!(titles(&env.json(&repo, &["ls"])), ["write the cli"]);
    assert_eq!(
        titles(&env.json(&repo, &["ls", "--today"])),
        ["write the cli"]
    );
    // Another clone of the same remote is the same project.
    let clone = env.repo("elsewhere/foo-clone", "git@forgejo.example.com:xleon/foo");
    assert_eq!(titles(&env.json(&clone, &["ls"])), ["write the cli"]);

    let text = env.ok(&repo, &["ls"]);
    assert!(text.starts_with("foo\n"), "{text}");
    assert!(
        text.contains("○ ") && text.contains("write the cli | today"),
        "{text}"
    );
}

#[test]
fn plain_directories_need_init_and_cannot_nest() {
    let env = Env::new();
    let notes = env.path("docs/notes");
    let deep = env.path("docs/notes/2026/oct");

    let err = env.fails(&notes, &["add", "idea"]);
    assert!(err.contains("nudo init"), "{err}");

    env.ok(&notes, &["init"]);
    env.ok(&deep, &["add", "idea"]);
    assert_eq!(titles(&env.json(&notes, &["ls"])), ["idea"]);

    let err = env.fails(&deep, &["init"]);
    assert!(err.contains("cannot be nested"), "{err}");

    let docs = env.path("docs");
    let out = env.ok(&docs, &["init"]);
    assert!(out.contains("keep their own tasks"), "{out}");
    assert!(env.json(&docs, &["ls"]).as_array().unwrap().is_empty());
}

#[test]
fn json_tasks_carry_their_short_id() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let parent = env.json(&repo, &["add", "parent"]);
    let id = short(&parent);
    assert_eq!(parent["short_id"], id.as_str());
    env.ok(&repo, &["add", "child", "--parent", &id]);

    for task in env.json(&repo, &["ls"]).as_array().unwrap() {
        assert_eq!(task["short_id"].as_str().unwrap(), short(task));
    }
    let shown = env.json(&repo, &["show", &id]);
    assert_eq!(shown["task"]["short_id"], id.as_str());
    assert!(shown["subtasks"][0]["short_id"].is_string());

    let deleted = env.json(&repo, &["rm", &id]);
    assert_eq!(deleted["deleted"][0]["short_id"], id.as_str());
    assert_eq!(deleted["deleted"][0]["title"], "parent");
    // Projects are not tasks.
    assert!(env.json(&repo, &["projects"])[0].get("short_id").is_none());
}

#[test]
fn done_undo_and_rm_with_short_ids() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let task = env.json(&repo, &["add", "ship it"]);
    let id = short(&task);

    env.ok(&repo, &["done", &id]);
    assert!(titles(&env.json(&repo, &["ls"])).is_empty());
    assert_eq!(titles(&env.json(&repo, &["ls", "--done"])), ["ship it"]);

    env.ok(&repo, &["undo", &id]);
    assert_eq!(titles(&env.json(&repo, &["ls"])), ["ship it"]);

    let out = env.ok(&repo, &["rm", &id]);
    assert!(out.starts_with("Deleted"), "{out}");
    assert!(titles(&env.json(&repo, &["ls", "--done"])).is_empty());
    env.fails(&repo, &["done", &id]);
}

#[test]
fn edit_subtasks_and_show() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let parent = env.json(&repo, &["add", "release", "--due", "+3d"]);
    let id = short(&parent);
    env.ok(&repo, &["add", "tag the version", "--parent", &id]);

    let edited = env.json(
        &repo,
        &["edit", &id, "--no-due", "--notes", "check the changelog"],
    );
    assert!(edited["due_date"].is_null());

    let shown = env.ok(&repo, &["show", &id]);
    assert!(shown.contains("check the changelog"), "{shown}");
    assert!(shown.contains("tag the version"), "{shown}");

    let err = env.fails(&repo, &["edit", &id]);
    assert!(err.contains("nothing to change"), "{err}");

    // Changing the title or the notes keeps the due date.
    let dated = env.json(&repo, &["add", "dated", "--due", "2026-12-24"]);
    let dated_id = short(&dated);
    env.ok(&repo, &["edit", &dated_id, "--title", "renamed"]);
    env.ok(&repo, &["edit", &dated_id, "--notes", "more"]);
    let shown = env.json(&repo, &["show", &dated_id]);
    assert_eq!(shown["task"]["title"], "renamed");
    assert_eq!(shown["task"]["due_date"], "2026-12-24");
}

#[test]
fn notes_and_titles_may_start_with_a_hyphen() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let task = env.json(&repo, &["add", "release", "--notes", "- bump the version"]);
    assert_eq!(task["notes_md"], "- bump the version");

    let id = short(&task);
    let edited = env.json(
        &repo,
        &[
            "edit",
            &id,
            "--title",
            "-50% on the bill",
            "--notes",
            "-- done",
        ],
    );
    assert_eq!(edited["title"], "-50% on the bill");
    assert_eq!(edited["notes_md"], "-- done");
}

#[test]
fn inbox_global_view_and_search() {
    let env = Env::new();
    let outside = env.path("random");
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");

    env.ok(&outside, &["add", "buy milk", "--inbox"]);
    env.ok(&repo, &["add", "fix the build"]);

    let all = env.ok(&outside, &["ls", "--all"]);
    assert!(all.contains("Inbox") && all.contains("buy milk"), "{all}");
    assert!(
        all.contains("foo") && all.contains("fix the build"),
        "{all}"
    );
    // Bare `nudo` outside any project falls back to the global view.
    assert_eq!(env.ok(&outside, &[]), all);

    assert_eq!(
        titles(&env.json(&outside, &["search", "BUILD"])),
        ["fix the build"]
    );
    let dump = env.json(&outside, &["export"]);
    assert_eq!(dump["tasks"].as_array().unwrap().len(), 2);
}

#[test]
fn stop_refuses_remote_servers() {
    let env = Env::new();
    let out = Command::new(env!("CARGO_BIN_EXE_nudo"))
        .arg("stop")
        .env("NUDO_SERVER", "http://host.example.ts.net:7878")
        .env("NUDO_CONFIG", env.tmp.path().join("no-config.toml"))
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("not on this machine"));

    let out = Command::new(env!("CARGO_BIN_EXE_nudo"))
        .args(["stop", "--json"])
        .env("NUDO_SERVER", "http://host.example.ts.net:7878")
        .env("NUDO_CONFIG", env.tmp.path().join("no-config.toml"))
        .output()
        .unwrap();
    assert!(!out.status.success());
    let err: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(err["code"], "stop");
}

#[test]
fn bad_input_and_unreachable_server_fail_cleanly() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");

    let err = env.fails(&repo, &["add", "x", "--due", "someday"]);
    assert!(err.contains("unrecognized date"), "{err}");

    let out = Command::new(env!("CARGO_BIN_EXE_nudo"))
        .args(["ls", "--json"])
        .current_dir(&repo)
        .env("NUDO_SERVER", "http://127.0.0.1:9")
        .env("NUDO_AUTOSTART", "0")
        .env("NUDO_CONFIG", env.tmp.path().join("no-config.toml"))
        .output()
        .unwrap();
    assert!(!out.status.success());
    let err: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(err["code"], "transport");
}

#[test]
fn autostart_does_not_spawn_over_a_foreign_server() {
    use std::io::{Read, Write};

    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");

    // Something on the port that answers HTTP, but not like nudod.
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let mut buf = [0; 4096];
            let _ = stream.read(&mut buf);
            let _ = stream.write_all(
                b"HTTP/1.1 200 OK\r\nContent-Length: 8\r\nConnection: close\r\n\r\nnot json",
            );
        }
    });

    let out = Command::new(env!("CARGO_BIN_EXE_nudo"))
        .args(["ls", "--json"])
        .current_dir(&repo)
        .env("NUDO_SERVER", format!("http://127.0.0.1:{port}"))
        .env("NUDO_AUTOSTART", "1")
        .env("NUDO_NUDOD", env.tmp.path().join("does-not-exist"))
        .env("NUDO_CONFIG", env.tmp.path().join("no-config.toml"))
        .env("XDG_STATE_HOME", env.tmp.path().join("state"))
        .output()
        .unwrap();
    assert!(!out.status.success());
    let err: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(err["code"], "transport");
    let message = err["error"].as_str().unwrap();
    assert!(!message.contains("could not be started"), "{message}");
    assert!(!message.contains("started nudod"), "{message}");
}

/// Kills an auto-started server when the test ends, pass or fail.
struct KillOnDrop(u16);

impl Drop for KillOnDrop {
    fn drop(&mut self) {
        let _ = Command::new("pkill")
            .args(["-f", &format!("nudod --listen 127.0.0.1:{}", self.0)])
            .status();
    }
}

fn free_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

#[test]
fn local_server_is_started_on_demand() {
    // The nudod binary is not built for this crate's tests by default.
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let built = Command::new(cargo)
        .args(["build", "-q", "-p", "nudod"])
        .status()
        .unwrap();
    assert!(built.success());
    let nudod = Path::new(env!("CARGO_BIN_EXE_nudo")).with_file_name("nudod");

    let tmp = TempDir::new().unwrap();
    let repo = tmp.path().join("foo");
    std::fs::create_dir_all(&repo).unwrap();
    git(&repo, &["init", "-q", "-b", "main"]);
    git(
        &repo,
        &[
            "remote",
            "add",
            "origin",
            "https://forgejo.example.com/xleon/foo.git",
        ],
    );

    let port = free_port();
    let _server = KillOnDrop(port);
    let nudo = |args: &[&str]| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_nudo"));
        cmd.arg("-C")
            .arg(&repo)
            .args(args)
            .env("NUDO_SERVER", format!("http://127.0.0.1:{port}"))
            .env("NUDO_CONFIG", tmp.path().join("no-config.toml"))
            .env("NUDO_NUDOD", &nudod)
            .env("XDG_DATA_HOME", tmp.path().join("data"))
            .env("XDG_STATE_HOME", tmp.path().join("state"))
            .env_remove("NUDO_TOKEN")
            .env_remove("NUDO_AUTOSTART");
        cmd
    };

    // Several commands at once with no server: one start wins, the rest connect to it.
    let racers: Vec<_> = (0..4)
        .map(|i| {
            nudo(&["add", &format!("task {i}")])
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap()
        })
        .collect();
    for racer in racers {
        let out = racer.wait_with_output().unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }

    let out = nudo(&["ls", "--json"]).output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let tasks: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(tasks.as_array().unwrap().len(), 4);

    // `stop` shuts it down, and is fine when nothing is running.
    let out = nudo(&["stop"]).output().unwrap();
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        format!("Stopped nudod at http://127.0.0.1:{port}")
    );
    let out = nudo(&["stop"]).output().unwrap();
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("not running"));
    assert!(std::net::TcpStream::connect(("127.0.0.1", port)).is_err());

    // And the next command starts it again, with the same data.
    let out = nudo(&["ls", "--json"]).output().unwrap();
    let tasks: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(tasks.as_array().unwrap().len(), 4);

    assert!(tmp.path().join("data/nudo/nudo.db").exists());
    let log = std::fs::read_to_string(tmp.path().join("state/nudo/nudod.log")).unwrap();
    assert!(log.contains("nudod listening on 127.0.0.1"), "{log}");
}

#[test]
fn config_set_get_unset_keeps_comments() {
    let env = Env::new();
    let config = env.tmp.path().join("conf/config.toml");
    let nudo = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_nudo"))
            .args(args)
            .env("NUDO_CONFIG", &config)
            .env_remove("NUDO_SERVER")
            .env_remove("NUDO_TOKEN")
            .env_remove("NUDO_AUTOSTART")
            .output()
            .unwrap()
    };
    let ok = |args: &[&str]| {
        let out = nudo(args);
        assert!(
            out.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    };

    assert!(
        ok(&["config"]).contains("backup.dir"),
        "lists keys when empty"
    );
    std::fs::create_dir_all(config.parent().unwrap()).unwrap();
    std::fs::write(&config, "# my settings\nautostart = true\n").unwrap();

    ok(&["config", "set", "backup.dir", "~/Dropbox/nudo"]);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        // The file may hold the token: it stays private even if it was not before.
        let mode = std::fs::metadata(&config).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }
    ok(&["config", "set", "backup.keep", "5"]);
    ok(&["config", "set", "autostart", "no"]);
    assert_eq!(
        ok(&["config", "get", "backup.dir"]).trim(),
        "~/Dropbox/nudo"
    );
    assert_eq!(ok(&["config", "get", "backup.keep"]).trim(), "5");
    assert_eq!(ok(&["config", "get", "autostart"]).trim(), "false");

    let text = std::fs::read_to_string(&config).unwrap();
    assert!(text.starts_with("# my settings\n"), "{text}");
    assert!(text.contains("[backup]"), "{text}");

    ok(&["config", "unset", "backup.dir"]);
    ok(&["config", "unset", "backup.keep"]);
    assert_eq!(ok(&["config", "get", "backup.dir"]).trim(), "(not set)");
    assert!(
        !std::fs::read_to_string(&config)
            .unwrap()
            .contains("[backup]")
    );

    for bad in [
        &["config", "set", "backup.dri", "x"][..],
        &["config", "set", "backup.keep", "many"],
        &["config", "set", "autostart", "maybe"],
    ] {
        let out = nudo(bad);
        assert!(!out.status.success(), "{bad:?} should fail");
    }
    let err = String::from_utf8(nudo(&["config", "set", "backup.dri", "x"]).stderr).unwrap();
    assert!(
        err.contains("Known keys") && err.contains("backup.dir"),
        "{err}"
    );
    let out = nudo(&["--json", "config", "set", "backup.dri", "x"]);
    let err: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(err["code"], "config");
}

#[test]
fn config_get_reports_the_server_in_use_and_its_source() {
    let env = Env::new();
    let config = env.tmp.path().join("config.toml");
    let get = |server_env: Option<&str>, args: &[&str]| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_nudo"));
        cmd.args(args)
            .env("NUDO_CONFIG", &config)
            .env_remove("NUDO_SERVER");
        if let Some(server) = server_env {
            cmd.env("NUDO_SERVER", server);
        }
        let out = cmd.output().unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap().trim().to_string()
    };

    assert_eq!(
        get(None, &["config", "get", "server"]),
        "http://127.0.0.1:7878 (default)"
    );
    std::fs::write(&config, "server = \"http://host:7878/\"\n").unwrap();
    assert_eq!(get(None, &["config", "get", "server"]), "http://host:7878");
    assert_eq!(
        get(Some("http://other:7878"), &["config", "get", "server"]),
        "http://other:7878 (from NUDO_SERVER)"
    );
    let json: Value = serde_json::from_str(&get(
        Some("http://other:7878"),
        &["--json", "config", "get", "server"],
    ))
    .unwrap();
    assert_eq!(json["value"], "http://other:7878");
    assert_eq!(json["source"], "env");
}

#[test]
fn backup_suggests_cloud_folders_and_config_restarts_the_server() {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let built = Command::new(cargo)
        .args(["build", "-q", "-p", "nudod"])
        .status()
        .unwrap();
    assert!(built.success());
    let nudod = Path::new(env!("CARGO_BIN_EXE_nudo")).with_file_name("nudod");

    let tmp = TempDir::new().unwrap();
    let home = tmp.path().join("home");
    let repo = home.join("src/foo");
    std::fs::create_dir_all(&repo).unwrap();
    std::fs::create_dir_all(home.join("kDrive")).unwrap();
    git(&repo, &["init", "-q", "-b", "main"]);
    git(
        &repo,
        &["remote", "add", "origin", "https://example.com/me/foo.git"],
    );

    let port = free_port();
    let _server = KillOnDrop(port);
    let nudo = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_nudo"))
            .arg("-C")
            .arg(&repo)
            .args(args)
            .env("HOME", &home)
            .env("NUDO_SERVER", format!("http://127.0.0.1:{port}"))
            .env("NUDO_NUDOD", &nudod)
            .env_remove("NUDO_CONFIG")
            .env_remove("XDG_CONFIG_HOME")
            .env_remove("XDG_DATA_HOME")
            .env_remove("XDG_STATE_HOME")
            .env_remove("NUDO_TOKEN")
            .env_remove("NUDO_AUTOSTART")
            .env("NO_COLOR", "1")
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    };

    nudo(&["add", "keep me safe"]);
    let out = nudo(&["backup"]);
    assert!(
        out.starts_with("Saved ~/.local/share/nudo/backups/nudo-"),
        "{out}"
    );
    assert!(out.contains("only on this disk"), "{out}");
    assert!(
        out.contains("~/kDrive") && out.contains("nudo config set backup.dir"),
        "{out}"
    );

    let out = nudo(&["config", "set", "backup.dir", "~/kDrive/nudo"]);
    assert!(out.contains("Restarted the local nudod"), "{out}");
    assert!(home.join(".config/nudo/config.toml").exists());

    let out = nudo(&["backup"]);
    assert!(out.starts_with("Saved ~/kDrive/nudo/nudo-"), "{out}");
    assert!(!out.contains("only on this disk"), "{out}");

    let status = nudo(&["backup", "--status", "--json"]);
    let status: Value = serde_json::from_str(&status).unwrap();
    assert_eq!(status["synced"], true);
    assert!(status["snapshot"].is_null());
    let latest = status["status"]["latest"]["path"].as_str().unwrap();
    assert_eq!(nudo_core::backup::verify(Path::new(latest)).unwrap(), 1);
}
