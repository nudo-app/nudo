use std::path::PathBuf;

use super::*;
use crate::output::render_json;

/// A machine that records what `nudo upgrade` does to it.
struct Fake {
    channel: Channel,
    latest: Option<String>,
    steps: Option<Vec<Step>>,
    interactive: bool,
    answer: bool,
    fail: Option<Error>,
    restart: Restart,
    calls: Vec<&'static str>,
}

impl Fake {
    fn new() -> Self {
        Self {
            channel: Channel::Homebrew,
            latest: Some("99.0.0".into()),
            steps: Some(vec![Step::Run {
                program: PathBuf::from("/opt/homebrew/bin/brew"),
                args: vec!["upgrade".into(), "nudo".into(), "nudod".into()],
            }]),
            interactive: true,
            answer: true,
            fail: None,
            restart: Restart::Restarted {
                version: "99.0.0".into(),
            },
            calls: Vec::new(),
        }
    }
}

impl Host for Fake {
    fn channel(&self) -> Channel {
        self.channel
    }
    fn latest(&self) -> Option<String> {
        self.latest.clone()
    }
    fn plan(&self) -> Option<Vec<Step>> {
        self.steps.clone()
    }
    fn interactive(&self) -> bool {
        self.interactive
    }
    fn confirm(&mut self, _question: &str) -> Result<bool> {
        self.calls.push("confirm");
        Ok(self.answer)
    }
    fn prepare(&mut self) -> Result<()> {
        self.calls.push("prepare");
        Ok(())
    }
    fn execute(&mut self, _steps: &[Step], _to_stderr: bool) -> Result<()> {
        self.calls.push("execute");
        self.fail.take().map_or(Ok(()), Err)
    }
    fn rollback(&mut self) {
        self.calls.push("rollback");
    }
    fn restart(&mut self) -> Result<Restart> {
        self.calls.push("restart");
        Ok(self.restart.clone())
    }
    fn server(&self) -> String {
        "http://nudod.example".into()
    }
}

fn args(check: bool, yes: bool) -> UpgradeArgs {
    UpgradeArgs { check, yes }
}

fn run(host: &mut Fake, args: &UpgradeArgs, json: bool) -> (Result<Done>, String) {
    let mut out = Vec::new();
    let done = run_with(args, json, &Style::plain(), host, &mut out);
    (done, String::from_utf8(out).unwrap())
}

#[test]
fn check_json_says_what_is_installed_what_is_out_and_what_would_run() {
    let mut host = Fake::new();
    let (done, out) = run(&mut host, &args(true, false), true);
    assert_eq!(done.unwrap(), Done::UpdateAvailable);
    let current = shown(nudo_core::VERSION);
    assert_eq!(
        out.trim_end(),
        format!(
            r#"{{"channel":"homebrew","current":"{current}","latest":"99.0.0","steps":["brew upgrade nudo nudod"],"update_available":true}}"#
        )
    );
    assert_eq!(host.calls, Vec::<&str>::new(), "--check installs nothing");
}

#[test]
fn check_with_nothing_newer_exits_clean_and_with_an_unknown_channel_lists_no_steps() {
    let mut host = Fake::new();
    host.latest = Some(shown(nudo_core::VERSION));
    let (done, out) = run(&mut host, &args(true, false), false);
    assert_eq!(done.unwrap(), Done::Finished);
    assert!(out.contains("is up to date"), "{out}");

    let mut host = Fake::new();
    host.channel = Channel::Unknown;
    host.steps = None;
    let (done, out) = run(&mut host, &args(true, false), true);
    assert_eq!(done.unwrap(), Done::UpdateAvailable);
    assert!(
        out.contains(r#""steps":[]"#) && out.contains(r#""channel":"unknown""#),
        "{out}"
    );
}

#[test]
fn check_in_text_lists_the_commands() {
    let mut host = Fake::new();
    let (_, out) = run(&mut host, &args(true, false), false);
    assert!(out.contains("v99.0.0 is available"), "{out}");
    assert!(out.contains("\n  brew upgrade nudo nudod"), "{out}");
}

#[test]
fn json_never_asks_and_runs_in_order() {
    let mut host = Fake::new();
    let (done, out) = run(&mut host, &args(false, false), true);
    assert_eq!(done.unwrap(), Done::Finished);
    assert_eq!(host.calls, ["prepare", "execute", "restart"]);
    let current = shown(nudo_core::VERSION);
    assert_eq!(
        out.trim_end(),
        format!(
            r#"{{"channel":"homebrew","from":"{current}","server":"restarted","server_version":"99.0.0","to":"99.0.0","upgraded":true}}"#
        )
    );
}

#[test]
fn yes_never_asks_either_and_a_terminal_without_it_does() {
    let mut host = Fake::new();
    host.answer = false;
    let (done, _) = run(&mut host, &args(false, true), false);
    assert!(done.is_ok());
    assert_eq!(host.calls, ["prepare", "execute", "restart"]);

    let mut host = Fake::new();
    let (done, out) = run(&mut host, &args(false, false), false);
    assert!(done.is_ok());
    assert_eq!(host.calls, ["confirm", "prepare", "execute", "restart"]);
    assert!(
        out.contains("nudo v99.0.0 · nudod v99.0.0 running"),
        "{out}"
    );
}

#[test]
fn a_no_changes_nothing() {
    let mut host = Fake::new();
    host.answer = false;
    let (done, out) = run(&mut host, &args(false, false), false);
    assert_eq!(done.unwrap(), Done::Finished);
    assert_eq!(host.calls, ["confirm"]);
    assert!(out.contains("Nothing was changed"), "{out}");
}

#[test]
fn without_a_terminal_it_asks_for_yes_instead_of_guessing() {
    let mut host = Fake::new();
    host.interactive = false;
    let (done, _) = run(&mut host, &args(false, false), false);
    let err = done.unwrap_err();
    assert_eq!(err.code(), "usage");
    assert!(err.to_string().contains("-y"), "{err}");
    assert_eq!(host.calls, Vec::<&str>::new());
}

#[test]
fn a_failing_child_stops_there_and_never_touches_nudod() {
    let mut host = Fake::new();
    host.fail = Some(Error::Child {
        exit: 5,
        message: "boom".into(),
    });
    let (done, out) = run(&mut host, &args(false, true), false);
    let err = done.unwrap_err();
    assert_eq!(err.exit_code(), 5);
    assert_eq!(host.calls, ["prepare", "execute", "rollback"]);
    assert!(!host.calls.contains(&"restart"));
    assert!(!out.contains("running"), "{out}");
}

#[test]
fn nothing_newer_installs_nothing() {
    let mut host = Fake::new();
    host.latest = Some(shown(nudo_core::VERSION));
    let (done, out) = run(&mut host, &args(false, true), true);
    assert_eq!(done.unwrap(), Done::Finished);
    assert_eq!(host.calls, Vec::<&str>::new());
    assert!(
        out.contains(r#""upgraded":false"#) && !out.contains("server"),
        "{out}"
    );
}

#[test]
fn an_unknown_channel_is_refused_and_a_missing_release_is_an_error() {
    let mut host = Fake::new();
    host.channel = Channel::Unknown;
    host.steps = None;
    let (done, _) = run(&mut host, &args(false, true), false);
    assert_eq!(done.unwrap_err().code(), "upgrade_unsupported");
    assert_eq!(host.calls, Vec::<&str>::new());

    let mut host = Fake::new();
    host.latest = None;
    let (done, _) = run(&mut host, &args(false, true), false);
    assert_eq!(done.unwrap_err().code(), "transport");
}

#[test]
fn the_summary_says_what_became_of_the_server() {
    let cases = [
        (Restart::NotRunning, "not running", "not_running"),
        (Restart::Manual, "autostart is off", "restart_yourself"),
        (Restart::Remote, "http://nudod.example", "remote"),
        (
            Restart::Restarted {
                version: "98.0.0".into(),
            },
            "the nudod that runs is v98.0.0",
            "restarted",
        ),
    ];
    for (restart, text, code) in cases {
        let mut host = Fake::new();
        host.restart = restart;
        let (_, human) = run(&mut host, &args(false, true), false);
        assert!(human.contains(text), "{human}");
        let (_, json) = run(&mut host, &args(false, true), true);
        assert!(json.contains(&format!(r#""server":"{code}""#)), "{json}");
    }
}

#[test]
fn the_json_types_keep_their_layout() {
    let checked = Checked {
        channel: "crates",
        current: "0.2.0".into(),
        latest: "0.3.0".into(),
        steps: vec!["cargo install nudo --locked".into()],
        update_available: true,
    };
    assert_eq!(
        render_json(&checked),
        r#"{"channel":"crates","current":"0.2.0","latest":"0.3.0","steps":["cargo install nudo --locked"],"update_available":true}"#
    );
}

#[test]
fn channels_have_stable_names() {
    assert_eq!(channel_name(Channel::Homebrew), "homebrew");
    assert_eq!(channel_name(Channel::Crates), "crates");
    assert_eq!(channel_name(Channel::DistInstaller), "installer");
    assert_eq!(channel_name(Channel::Unknown), "unknown");
}
