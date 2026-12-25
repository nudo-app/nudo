//! End to end with a nudod that `nudo` starts itself. No libtest harness: this binary
//! doubles as that nudod (see `main`), so the tests need no separately built server.

mod common;

use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use common::Env;
use nudo_core::api::CLIENT_HEADER;
use serde_json::Value;

/// Set on the `nudo` commands under test; the nudod they spawn inherits it.
const AS_NUDOD: &str = "NUDO_TEST_AS_NUDOD";

const TESTS: &[(&str, fn())] = &[
    (
        "local_server_is_started_on_demand",
        local_server_is_started_on_demand,
    ),
    (
        "backup_suggests_cloud_folders_and_config_restarts_the_server",
        backup_suggests_cloud_folders_and_config_restarts_the_server,
    ),
    (
        "config_with_autostart_off_leaves_the_server_running",
        config_with_autostart_off_leaves_the_server_running,
    ),
    (
        "config_with_autostart_off_and_no_server_prints_no_note",
        config_with_autostart_off_and_no_server_prints_no_note,
    ),
    #[cfg(unix)]
    (
        "the_server_log_is_only_for_its_owner",
        the_server_log_is_only_for_its_owner,
    ),
];

/// The subset of libtest's command line this harness honours. Other flags are ignored.
#[derive(Default)]
struct Args {
    list: bool,
    exact: bool,
    skip: Vec<String>,
    filters: Vec<String>,
}

impl Args {
    fn parse(args: impl IntoIterator<Item = String>) -> Self {
        let mut parsed = Self::default();
        let mut args = args.into_iter();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--list" => parsed.list = true,
                "--exact" => parsed.exact = true,
                "--skip" => parsed.skip.extend(args.next()),
                // Flags with a separate value: consume it so it is not taken as a filter.
                "--test-threads" | "--color" | "--format" | "-Z" | "--logfile"
                | "--report-time" | "--shuffle-seed" => {
                    args.next();
                }
                _ => match arg.strip_prefix("--skip=") {
                    Some(pattern) => parsed.skip.push(pattern.to_string()),
                    None if !arg.starts_with('-') => parsed.filters.push(arg),
                    None => {}
                },
            }
        }
        parsed
    }

    fn matches(&self, name: &str, pattern: &str) -> bool {
        if self.exact {
            name == pattern
        } else {
            name.contains(pattern)
        }
    }

    /// Whether the test named `name` should run: it matches some filter (or there are
    /// none) and no `--skip` pattern.
    fn selects(&self, name: &str) -> bool {
        (self.filters.is_empty() || self.filters.iter().any(|f| self.matches(name, f)))
            && !self.skip.iter().any(|s| self.matches(name, s))
    }
}

#[expect(
    clippy::print_stdout,
    clippy::print_stderr,
    reason = "a harness = false test runner: cargo reads the libtest protocol from stdout"
)]
fn main() {
    if std::env::var_os(AS_NUDOD).is_some() {
        if let Err(e) = nudod::cli::main() {
            eprintln!("Error: {e}");
            std::process::exit(1);
        }
        return;
    }
    let args = Args::parse(std::env::args().skip(1));
    let selected: Vec<_> = TESTS
        .iter()
        .filter(|(name, _)| args.selects(name))
        .collect();
    if args.list {
        for (name, _) in &selected {
            println!("{name}: test");
        }
        return;
    }
    println!(
        "\nrunning {} test{}",
        selected.len(),
        if selected.len() == 1 { "" } else { "s" }
    );
    let mut failed = 0;
    for (name, test) in &selected {
        let passed = std::panic::catch_unwind(test).is_ok();
        println!("test {name} ... {}", if passed { "ok" } else { "FAILED" });
        failed += usize::from(!passed);
    }
    println!(
        "\ntest result: {}. {} passed; {failed} failed; 0 ignored; 0 measured; {} filtered out\n",
        if failed == 0 { "ok" } else { "FAILED" },
        selected.len() - failed,
        TESTS.len() - selected.len()
    );
    if failed > 0 {
        std::process::exit(1);
    }
}

/// A free local port for an auto-started nudod, shut down when the test ends,
/// pass or fail.
struct LocalServer {
    port: u16,
}

impl LocalServer {
    fn new() -> Self {
        let port = std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        Self { port }
    }

    fn url(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    /// Points `cmd` at this server and enables autostart, with this binary as nudod.
    fn apply<'a>(&self, cmd: &'a mut Command) -> &'a mut Command {
        cmd.env("NUDO_SERVER", self.url())
            .env("NUDO_NUDOD", std::env::current_exe().unwrap())
            .env(AS_NUDOD, "1")
            .env_remove("NUDO_AUTOSTART")
    }
}

impl Drop for LocalServer {
    /// `/shutdown` is only accepted from loopback, and only reaches the server on this
    /// port. Nothing running is fine.
    fn drop(&mut self) {
        let _ = ureq::post(format!("{}/shutdown", self.url()))
            .header(CLIENT_HEADER, "test")
            .send_empty();
        let deadline = Instant::now() + Duration::from_secs(5);
        while std::net::TcpStream::connect(("127.0.0.1", self.port)).is_ok()
            && Instant::now() < deadline
        {
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

fn local_server_is_started_on_demand() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let server = LocalServer::new();
    let nudo = |args: &[&str]| {
        let mut cmd = env.cmd(&repo, args);
        server.apply(&mut cmd);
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
        format!("Stopped nudod at {}", server.url())
    );
    let out = nudo(&["stop"]).output().unwrap();
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("not running"));
    assert!(std::net::TcpStream::connect(("127.0.0.1", server.port)).is_err());

    // And the next command starts it again, with the same data.
    let out = nudo(&["ls", "--json"]).output().unwrap();
    let tasks: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(tasks.as_array().unwrap().len(), 4);

    assert!(env.tmp.path().join("data/nudo/nudo.db").exists());
    let log = std::fs::read_to_string(env.tmp.path().join("state/nudo/nudod.log")).unwrap();
    assert!(log.contains("nudod listening on 127.0.0.1"), "{log}");
}

fn backup_suggests_cloud_folders_and_config_restarts_the_server() {
    let env = Env::new();
    let home = env.path("home");
    let repo = env.repo("home/src/foo", "https://example.com/me/foo.git");
    env.path("home/kDrive");

    let server = LocalServer::new();
    let nudo = |args: &[&str]| {
        // Paths derive from HOME, as on a real machine.
        let out = server
            .apply(&mut env.cmd(&repo, args))
            .env("HOME", &home)
            // The same places on Windows, where the paths come from these instead.
            .env("USERPROFILE", &home)
            .env("APPDATA", home.join(".config"))
            .env("LOCALAPPDATA", home.join(".local/share"))
            .env_remove("NUDO_CONFIG")
            .env_remove("XDG_DATA_HOME")
            .env_remove("XDG_STATE_HOME")
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        // Paths are shown with `\\` on Windows; the checks below spell them with `/`.
        String::from_utf8(out.stdout).unwrap().replace('\\', "/")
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

/// Runs `nudo config set backup.keep 3` with autostart off and returns its stdout.
fn config_set_without_autostart(env: &Env, repo: &Path, server: &LocalServer) -> String {
    let out = server
        .apply(&mut env.cmd(repo, &["config", "set", "backup.keep", "3"]))
        .env("NUDO_AUTOSTART", "0")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

fn config_with_autostart_off_leaves_the_server_running() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let server = LocalServer::new();
    let out = server
        .apply(&mut env.cmd(&repo, &["add", "task"]))
        .output()
        .unwrap();
    assert!(out.status.success());

    let out = config_set_without_autostart(&env, &repo, &server);
    assert!(out.contains("restart the local nudod yourself"), "{out}");
    assert!(!out.contains("Restarted"), "{out}");

    // The server was not stopped, so a command that cannot start one still works.
    let out = server
        .apply(&mut env.cmd(&repo, &["ls", "--json"]))
        .env("NUDO_AUTOSTART", "0")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

fn config_with_autostart_off_and_no_server_prints_no_note() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let server = LocalServer::new();
    let out = config_set_without_autostart(&env, &repo, &server);
    assert!(!out.contains("restart"), "{out}");
    assert!(!out.contains("Restarted"), "{out}");
    assert!(std::net::TcpStream::connect(("127.0.0.1", server.port)).is_err());
}

#[cfg(unix)]
fn the_server_log_is_only_for_its_owner() {
    use std::os::unix::fs::PermissionsExt;

    let mode = |path: &Path| std::fs::metadata(path).unwrap().permissions().mode() & 0o777;
    let start = |env: &Env| {
        let server = LocalServer::new();
        let repo = env.repo("repo", "git@example.com:me/repo.git");
        let out = server
            .apply(&mut env.cmd(&repo, &["add", "a"]))
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    };

    let fresh = Env::new();
    start(&fresh);
    let dir = fresh.tmp.path().join("state/nudo");
    assert_eq!(mode(&dir), 0o700);
    assert_eq!(mode(&dir.join("nudod.log")), 0o600);

    let old = Env::new();
    let dir = old.tmp.path().join("state/nudo");
    let log = dir.join("nudod.log");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(&log, "earlier\n").unwrap();
    std::fs::set_permissions(&log, std::fs::Permissions::from_mode(0o644)).unwrap();
    start(&old);
    assert_eq!(mode(&log), 0o600);
    assert!(
        std::fs::read_to_string(&log)
            .unwrap()
            .starts_with("earlier\n")
    );
}
