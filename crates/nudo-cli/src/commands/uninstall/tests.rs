use std::path::PathBuf;

use super::*;
use crate::uninstall::plan::Remover;

/// A machine that records what `nudo uninstall` does to it.
struct Fake {
    plan: Plan,
    link: Option<PathBuf>,
    kept: Vec<PathBuf>,
    interactive: bool,
    answer: bool,
    server: Server,
    still_running: bool,
    fail: Option<Error>,
    calls: Vec<&'static str>,
    purge_asked: Option<bool>,
}

impl Fake {
    fn new() -> Self {
        Self {
            plan: Plan {
                remover: Remover::Brew,
                steps: vec![Step::Run(crate::upgrade::plan::Step::Run {
                    program: PathBuf::from("/opt/homebrew/bin/brew"),
                    args: vec!["uninstall".into(), "nudod".into(), "nudo".into()],
                })],
                deferred: None,
                left: Vec::new(),
            },
            link: Some(PathBuf::from("/home/a/.claude/skills/nudo")),
            kept: vec![PathBuf::from("/home/a/.local/share/nudo")],
            interactive: true,
            answer: true,
            server: Server::Stopped,
            still_running: false,
            fail: None,
            calls: Vec::new(),
            purge_asked: None,
        }
    }
}

impl Host for Fake {
    fn plan(&self, purge: bool) -> Plan {
        assert!(self.purge_asked.is_none_or(|asked| asked == purge));
        self.plan.clone()
    }
    fn skill_link(&self) -> Option<PathBuf> {
        self.link.clone()
    }
    fn kept(&self) -> Vec<PathBuf> {
        self.kept.clone()
    }
    fn interactive(&self) -> bool {
        self.interactive
    }
    fn confirm(&mut self, _question: &str) -> Result<bool> {
        self.calls.push("confirm");
        Ok(self.answer)
    }
    fn unlink(&mut self, _link: &Path) -> Result<()> {
        self.calls.push("unlink");
        Ok(())
    }
    fn stop_server(&mut self) -> Result<Server> {
        self.calls.push("stop");
        Ok(self.server.clone())
    }
    fn execute(&mut self, _steps: &[Step], _to_stderr: bool) -> Result<()> {
        self.calls.push("execute");
        self.fail.take().map_or(Ok(()), Err)
    }
    fn defer(&mut self, _deferred: &Deferred) -> Result<()> {
        self.calls.push("defer");
        Ok(())
    }
    fn server_still_running(&self) -> bool {
        self.still_running
    }
    fn server(&self) -> String {
        "http://127.0.0.1:7878".into()
    }
}

fn args(purge: bool, yes: bool, dry_run: bool) -> UninstallArgs {
    UninstallArgs {
        purge,
        yes,
        dry_run,
    }
}

fn run(host: &mut Fake, args: &UninstallArgs, json: bool) -> (Result<()>, String) {
    let mut out = Vec::new();
    let done = run_with(args, json, host, &mut out);
    (done, String::from_utf8(out).unwrap())
}

#[test]
fn it_asks_then_unlinks_stops_removes_in_that_order() {
    let mut host = Fake::new();
    let (done, out) = run(&mut host, &args(false, false, false), false);
    done.unwrap();
    assert_eq!(host.calls, ["confirm", "unlink", "stop", "execute"]);
    assert!(out.contains("nudo is uninstalled"), "{out}");
    assert!(out.contains("/home/a/.local/share/nudo"), "{out}");
}

#[test]
fn dry_run_touches_nothing_and_lists_every_step() {
    let mut host = Fake::new();
    let (done, out) = run(&mut host, &args(false, false, true), true);
    done.unwrap();
    assert!(host.calls.is_empty(), "{:?}", host.calls);
    assert_eq!(
        out.trim_end(),
        r#"{"channel":"homebrew","dry_run":true,"kept":["/home/a/.local/share/nudo"],"left":[],"purge":false,"server_still_running":false,"steps":["rm /home/a/.claude/skills/nudo","brew uninstall nudod nudo"]}"#
    );
}

#[test]
fn without_a_terminal_or_with_json_it_needs_yes() {
    let mut host = Fake::new();
    host.interactive = false;
    let (done, _) = run(&mut host, &args(false, false, false), false);
    assert!(matches!(done, Err(Error::Usage(_))));

    let mut host = Fake::new();
    let (done, _) = run(&mut host, &args(false, false, false), true);
    assert!(
        matches!(done, Err(Error::Usage(_))),
        "--json is no consent to remove"
    );
    assert!(host.calls.is_empty(), "{:?}", host.calls);
}

#[test]
fn a_no_removes_nothing() {
    let mut host = Fake::new();
    host.answer = false;
    let (done, out) = run(&mut host, &args(false, false, false), false);
    done.unwrap();
    assert_eq!(host.calls, ["confirm"]);
    assert!(out.contains("Nothing was removed"), "{out}");
}

#[test]
fn yes_with_json_reports_what_was_done() {
    let mut host = Fake::new();
    host.purge_asked = Some(true);
    host.link = None;
    host.plan.left = vec![PathBuf::from("/home/a/Dropbox/nudo")];
    let (done, out) = run(&mut host, &args(true, true, false), true);
    done.unwrap();
    assert_eq!(host.calls, ["stop", "execute"]);
    assert_eq!(
        out.trim_end(),
        r#"{"channel":"homebrew","dry_run":false,"kept":[],"left":["/home/a/Dropbox/nudo"],"purge":true,"server":"stopped","server_still_running":false,"steps":["brew uninstall nudod nudo"]}"#
    );
}

#[test]
fn a_remote_or_container_server_is_left_alone_and_said() {
    let mut host = Fake::new();
    host.server = Server::Remote;
    host.still_running = true;
    let (done, out) = run(&mut host, &args(false, true, false), false);
    done.unwrap();
    assert!(out.contains("nudo device revoke"), "{out}");
    assert!(
        !out.contains("still answers"),
        "a remote server is expected to answer: {out}"
    );

    let mut host = Fake::new();
    host.server = Server::Container;
    let (_, out) = run(&mut host, &args(false, true, false), false);
    assert!(out.contains("docker compose stop"), "{out}");
}

#[test]
fn a_local_server_that_came_back_is_reported() {
    let mut host = Fake::new();
    host.still_running = true;
    let (_, out) = run(&mut host, &args(false, true, false), true);
    assert!(out.contains(r#""server_still_running":true"#), "{out}");
}

#[test]
fn windows_defers_nudo_after_the_rest() {
    let mut host = Fake::new();
    host.plan.deferred = Some(Deferred::Remove(PathBuf::from(r"C:\b\nudo.exe")));
    let (done, out) = run(&mut host, &args(false, true, false), false);
    done.unwrap();
    assert_eq!(host.calls, ["unlink", "stop", "execute", "defer"]);
    assert!(out.contains(r"rm C:\b\nudo.exe"), "{out}");
}

#[test]
fn a_failing_step_stops_there() {
    let mut host = Fake::new();
    host.plan.deferred = Some(Deferred::Remove(PathBuf::from(r"C:\b\nudo.exe")));
    host.fail = Some(Error::Io("boom".into()));
    let (done, _) = run(&mut host, &args(false, true, false), false);
    assert!(done.is_err());
    assert_eq!(
        host.calls,
        ["unlink", "stop", "execute"],
        "nothing is deferred"
    );
}
