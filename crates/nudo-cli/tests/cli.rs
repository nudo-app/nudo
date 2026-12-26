//! End to end: the real `nudo` binary against a real nudod on a free local port.

mod common;

use std::path::{Path, PathBuf};

use chrono::NaiveDate;
use common::{Env, real};
use nudo_core::api::CLIENT_HEADER;
use nudo_core::model::{
    Comment, InitOutcome, LabelSummary, Project, ProjectSummary, SearchHit, Task, TaskLink,
};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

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
fn plain_directories_need_init_and_can_nest() {
    let env = Env::new();
    let notes = env.path("docs/notes");
    let deep = env.path("docs/notes/2026/oct");

    let err = env.fails(&notes, &["add", "idea"]);
    assert!(err.contains("nudo init"), "{err}");

    env.ok(&notes, &["init"]);
    env.ok(&deep, &["add", "idea"]);
    assert_eq!(titles(&env.json(&notes, &["ls"])), ["idea"]);

    let out = env.ok(&deep, &["init"]);
    assert!(out.contains("inside project"), "{out}");
    assert!(out.contains("notes"), "{out}");
    env.ok(&deep, &["add", "deeper"]);
    assert_eq!(titles(&env.json(&deep, &["ls"])), ["deeper"]);
    assert_eq!(titles(&env.json(&notes, &["ls"])), ["idea"]);

    let docs = env.path("docs");
    let out = env.ok(&docs, &["init"]);
    assert!(out.contains("keep their own tasks"), "{out}");
    assert_eq!(env.json(&docs, &["ls"]), serde_json::json!([]));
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
    assert_eq!(titles(&env.json(&repo, &["ls"])), Vec::<&str>::new());
    assert_eq!(titles(&env.json(&repo, &["ls", "--done"])), ["ship it"]);

    env.ok(&repo, &["undo", &id]);
    assert_eq!(titles(&env.json(&repo, &["ls"])), ["ship it"]);

    let out = env.ok(&repo, &["rm", &id]);
    assert!(out.starts_with("Deleted"), "{out}");
    assert_eq!(
        titles(&env.json(&repo, &["ls", "--done"])),
        Vec::<&str>::new()
    );
    env.fails(&repo, &["done", &id]);
}

#[test]
fn done_at_sets_a_past_completion_time() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let id = short(&env.json(&repo, &["add", "ship it"]));

    let done = env.json(&repo, &["done", &id, "--at", "2020-01-02T10:00:00Z"]);
    assert_eq!(done[0]["completed_at"], "2020-01-02T10:00:00Z");
    assert_eq!(titles(&env.json(&repo, &["ls", "--done"])), ["ship it"]);
    // Unlike a plain `done`, an explicit time replaces the one already set.
    let done = env.json(&repo, &["done", &id, "--at", "2020-01-03T08:00:00Z"]);
    assert_eq!(done[0]["completed_at"], "2020-01-03T08:00:00Z");

    let other = short(&env.json(&repo, &["add", "review it"]));
    let done = env.json(&repo, &["done", &other, "--at", "yesterday"]);
    let at = chrono::DateTime::parse_from_rfc3339(done[0]["completed_at"].as_str().unwrap());
    assert!(at.unwrap() < chrono::Utc::now());

    let open = short(&env.json(&repo, &["add", "still open"]));
    let err = env.fails(&repo, &["done", &open, "--at", "someday"]);
    assert!(err.contains("unrecognized time"), "{err}");
    let err = env.fails(&repo, &["done", &open, "--at", "2999-01-01"]);
    assert!(err.contains("cannot be in the future"), "{err}");
    assert_eq!(titles(&env.json(&repo, &["ls"])), ["still open"]);
}

#[test]
fn ls_due_filters() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    env.ok(&repo, &["add", "late", "--due", "2020-01-01"]);
    env.ok(&repo, &["add", "now", "--due", "today"]);
    env.ok(&repo, &["add", "soon", "--due", "+3d"]);
    env.ok(&repo, &["add", "someday"]);

    assert_eq!(titles(&env.json(&repo, &["ls", "--overdue"])), ["late"]);
    assert_eq!(titles(&env.json(&repo, &["ls", "--today"])), ["now"]);
    assert_eq!(titles(&env.json(&repo, &["ls", "--upcoming"])), ["soon"]);
    assert_eq!(titles(&env.json(&repo, &["ls", "--no-date"])), ["someday"]);
    // The global view takes the same filters.
    let plain = env.path("elsewhere");
    assert_eq!(
        titles(&env.json(&plain, &["ls", "--all", "--overdue"])),
        ["late"]
    );

    let err = env.fails(&repo, &["ls", "--overdue", "--upcoming"]);
    assert!(err.contains("cannot be used with"), "{err}");
}

#[test]
fn a_closed_pipe_ends_the_listing_without_an_error() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    for title in ["one", "two", "three"] {
        env.ok(&repo, &["add", title]);
    }
    for args in [&["ls", "--all"][..], &["ls", "--all", "--json"]] {
        // The reader is gone before the command starts, so its first write fails.
        let (reader, writer) = std::io::pipe().unwrap();
        drop(reader);
        let out = env.cmd(&repo, args).stdout(writer).output().unwrap();
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            out.status.success(),
            "nudo {args:?}: {:?}\n{stderr}",
            out.status
        );
        assert!(!stderr.contains("panicked"), "{stderr}");
        assert!(!stderr.contains("Broken pipe"), "{stderr}");
    }
}

#[test]
fn due_dates_may_be_in_the_past() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    // Same "today" as the CLI: the local date of this machine.
    let today = chrono::Local::now().date_naive();
    let ago = |days| (today - chrono::Days::new(days)).to_string();

    let past = env.json(&repo, &["add", "past", "--due", "-1"]);
    assert_eq!(past["due_date"], ago(1));
    let older = env.json(&repo, &["add", "older", "--due", "yesterday"]);
    assert_eq!(older["due_date"], ago(1));
    let spanish = env.json(&repo, &["add", "anteayer", "-d", "anteayer"]);
    assert_eq!(spanish["due_date"], ago(2));
    let edited = env.json(&repo, &["edit", &short(&older), "-d", "-2"]);
    assert_eq!(edited["due_date"], ago(2));
    let weeks = env.json(&repo, &["edit", &short(&past), "--due", "-1w"]);
    assert_eq!(weeks["due_date"], ago(7));

    let overdue = env.json(&repo, &["ls", "--overdue"]);
    let mut overdue = titles(&overdue);
    overdue.sort_unstable();
    assert_eq!(overdue, ["anteayer", "older", "past"]);

    let err = env.fails(&repo, &["add", "bad", "--due", "-3x"]);
    assert!(err.contains("unrecognized date"), "{err}");
}

#[test]
fn no_project_errors_carry_a_hint_in_json() {
    let env = Env::new();
    let plain = env.path("notes");

    let cases: [(&[&str], &str); 2] = [
        (&["add", "idea", "--json"], "--inbox"),
        (&["ls", "--json"], "nudo ls --all"),
    ];
    for (args, alternative) in cases {
        let out = env.run(&plain, args);
        assert!(!out.status.success());
        let err: Value = serde_json::from_slice(&out.stderr).unwrap();
        assert_eq!(err["code"], "no_project");
        assert_ne!(err["error"].as_str().unwrap(), "");
        let hint = err["hint"].as_str().unwrap();
        assert!(
            hint.contains("nudo init") && hint.contains(alternative),
            "{hint}"
        );
    }

    let err = env.fails(&plain, &["add", "idea"]);
    assert!(err.contains("\nhint: run `nudo init`"), "{err}");
}

#[test]
fn init_below_a_repo_root_stays_on_the_repo() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let sub = repo.join("docs");
    std::fs::create_dir_all(&sub).unwrap();

    let out = env.ok(&sub, &["init"]);
    assert!(out.contains("is a git repo"), "{out}");
    assert_eq!(env.json(&sub, &["projects"]).as_array().unwrap().len(), 1);
}

#[test]
fn a_project_moved_into_another_is_still_pointed_to_itself() {
    let env = Env::new();
    let old = env.path("docs/notes");
    env.ok(&old, &["init"]);
    let areas = env.path("areas");
    env.ok(&areas, &["init"]);

    let new = areas.join("notes");
    std::fs::rename(&old, &new).unwrap();

    // `areas` covers it, so nothing fails until a project would be duplicated.
    let out = env.run(&new, &["init", "--json"]);
    assert!(!out.status.success());
    let err: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(err["code"], "project_moved");

    let out = env.ok(&new, &["init", "--new"]);
    assert!(out.contains("inside project"), "{out}");
}

#[test]
fn link_says_when_a_project_landed_inside_another() {
    let env = Env::new();
    let old = env.path("docs/notes");
    env.ok(&old, &["init"]);
    let areas = env.path("areas");
    env.ok(&areas, &["init"]);
    let new = areas.join("notes");
    std::fs::rename(&old, &new).unwrap();

    let out = env.ok(&new, &["link", "notes"]);
    assert!(out.contains("is now at"), "{out}");
    assert!(out.contains("inside project areas"), "{out}");
}

#[test]
fn rename_changes_the_current_project_or_the_one_given() {
    let env = Env::new();
    let dir = env.path("docs/notes");
    env.ok(&dir, &["init"]);
    let other = env.path("areas/notes");
    env.ok(&other, &["init"]);

    // Both are called notes: by name it is ambiguous, from the directory it is not.
    let out = env.ok(&dir, &["rename", "My", "notes"]);
    assert!(out.contains("Renamed notes to"), "{out}");
    assert!(out.contains("My notes"), "{out}");

    let out = env.ok(&dir, &["rename", "--project", "notes", "Area notes"]);
    assert!(out.contains("Area notes"), "{out}");
    let out = env.ok(&dir, &["projects"]);
    assert!(out.contains("My notes"), "{out}");
    assert!(out.contains("Area notes"), "{out}");

    // A later command in the directory does not bring the old name back.
    env.ok(&dir, &["add", "a task"]);
    assert!(env.ok(&dir, &["projects"]).contains("My notes"));
}

#[test]
fn projects_lists_paths_only_when_asked_and_always_in_json() {
    let env = Env::new();
    let dir = env.path("notes");
    env.ok(&dir, &["init"]);
    let path = real(&dir).to_string_lossy().into_owned();

    let line = format!("  {path}");
    assert!(!env.ok(&dir, &["projects"]).lines().any(|l| l == line));
    let out = env.ok(&dir, &["projects", "--paths"]);
    assert!(out.lines().any(|l| l == line), "{out}");

    let projects = env.json(&dir, &["projects"]);
    let notes = projects
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["name"] == "notes");
    assert_eq!(notes.unwrap()["paths"], serde_json::json!([path]));
}

#[test]
fn link_outside_any_project_gives_no_notice() {
    let env = Env::new();
    let old = env.path("docs/notes");
    env.ok(&old, &["init"]);
    let new = env.path("areas").join("notes");
    std::fs::rename(&old, &new).unwrap();

    let out = env.ok(&new, &["link", "notes"]);
    assert!(!out.contains("inside project"), "{out}");
}

#[test]
fn init_in_a_repo_tells_which_projects_it_took_over() {
    let env = Env::new();
    let docs = env.path("docs");
    env.ok(&docs, &["init"]);
    let notes = env.path("docs/notes");
    env.ok(&notes, &["init"]);

    env.repo("docs", "https://forgejo.example.com/xleon/docs.git");
    let out = env.ok(&docs, &["init"]);
    assert!(out.contains("is a git repo"), "{out}");
    assert!(out.contains("global views"), "{out}");
    let nested = Path::new("docs").join("notes");
    assert!(out.contains(nested.to_str().unwrap()), "{out}");
}

#[test]
fn a_moved_directory_is_pointed_to_its_project_again() {
    let env = Env::new();
    let old = env.path("docs/notes");
    env.ok(&old, &["init"]);
    env.ok(&old, &["add", "idea"]);

    let new = env.path("areas").join("notes");
    std::fs::rename(&old, &new).unwrap();

    let out = env.run(&new, &["ls", "--json"]);
    assert!(!out.status.success());
    let err: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(err["code"], "no_project");
    let hint = err["hint"].as_str().unwrap();
    assert!(hint.contains("`nudo link notes`"), "{hint}");

    let out = env.run(&new, &["init", "--json"]);
    assert!(!out.status.success());
    let err: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(err["code"], "project_moved");
    let projects = env.json(&new, &["projects"]);
    assert_eq!(projects.as_array().unwrap().len(), 1);
    assert_eq!(projects[0]["missing_path"], true);
    assert!(env.ok(&new, &["projects"]).contains("(path missing"));

    let moved = env.json(&new, &["link", "NOTES"]);
    assert_eq!(moved["key"], real(&new).to_str().unwrap());

    assert_eq!(titles(&env.json(&new, &["ls"])), ["idea"]);
    assert_eq!(env.json(&new, &["projects"])[0]["missing_path"], false);
    // Already a project: nothing to warn about, and init stays idempotent.
    env.ok(&new, &["init"]);
    assert_eq!(env.json(&new, &["projects"]).as_array().unwrap().len(), 1);
}

#[test]
fn a_renamed_directory_gets_no_hint_but_can_be_linked() {
    let env = Env::new();
    let old = env.path("notes");
    env.ok(&old, &["init"]);
    let new = env.tmp.path().join("journal");
    std::fs::rename(&old, &new).unwrap();

    let err = env.fails(&new, &["ls"]);
    assert!(!err.contains("nudo link"), "{err}");

    assert_eq!(env.json(&new, &["link", "notes"])["name"], "journal");
    env.ok(&new, &["ls"]);
}

#[test]
fn a_moved_repo_without_a_remote_gets_no_new_project() {
    let env = Env::new();
    let old = env.path("foo");
    common::git(&old, &["init", "-q", "-b", "main"]);
    env.ok(&old, &["add", "idea"]);

    let new = env.path("elsewhere").join("foo");
    std::fs::rename(&old, &new).unwrap();

    let err = env.fails(&new, &["ls"]);
    assert!(err.contains("`nudo link foo`"), "{err}");
    let err = env.fails(&new, &["add", "another"]);
    assert!(err.contains("`nudo link foo`"), "{err}");
    assert_eq!(env.json(&new, &["projects"]).as_array().unwrap().len(), 1);

    env.ok(&new, &["link", "foo"]);
    assert_eq!(titles(&env.json(&new, &["ls"])), ["idea"]);
    assert_eq!(env.json(&new, &["projects"]).as_array().unwrap().len(), 1);
}

#[test]
fn a_server_that_cannot_answer_the_paths_creates_no_new_project() {
    let env = Env::with_failing_paths();
    let repo = env.repo_without_remote("foo");

    // The repo is identified by its path, so the client has to know whether it moved
    // before it creates a project for it. While the server cannot say, no project is
    // created.
    let err = env.fails(&repo, &["add", "idea"]);
    assert!(err.contains("500"), "{err}");
    assert_eq!(env.json(&repo, &["projects"]).as_array().unwrap().len(), 0);
}

#[test]
fn a_repo_without_a_remote_still_becomes_a_project_on_its_own() {
    let env = Env::new();
    let repo = env.path("foo");
    common::git(&repo, &["init", "-q", "-b", "main"]);

    env.ok(&repo, &["add", "idea"]);

    assert_eq!(titles(&env.json(&repo, &["ls"])), ["idea"]);
}

#[test]
fn init_new_creates_a_project_despite_a_lookalike() {
    let env = Env::new();
    let old = env.path("docs/notes");
    env.ok(&old, &["init"]);
    std::fs::remove_dir_all(&old).unwrap();

    let new = env.path("areas/notes");
    env.ok(&new, &["init", "--new"]);

    assert_eq!(env.json(&new, &["projects"]).as_array().unwrap().len(), 2);
    assert_eq!(titles(&env.json(&new, &["ls"])), Vec::<&str>::new());
}

#[test]
fn a_directory_with_a_lookalike_alive_is_not_a_move() {
    let env = Env::new();
    env.ok(&env.path("docs/notes"), &["init"]);

    let new = env.path("areas/notes");
    let err = env.fails(&new, &["ls"]);
    assert!(!err.contains("nudo link"), "{err}");
    env.ok(&new, &["init"]);
}

#[test]
fn link_needs_one_project_and_one_missing_path() {
    let env = Env::new();
    let here = env.path("here");

    let err = env.fails(&here, &["link", "ghost"]);
    assert!(err.contains("no project named 'ghost'"), "{err}");

    // Nothing missing: a live directory keeps its project.
    env.ok(&env.path("a/notes"), &["init"]);
    let err = env.fails(&here, &["link", "notes"]);
    assert!(err.contains("no missing path"), "{err}");

    // Two projects with the same name need the id.
    let second = env.path("b/notes");
    env.ok(&second, &["init"]);
    let err = env.fails(&here, &["link", "notes"]);
    assert!(err.contains("use its id"), "{err}");

    let id = env.json(&second, &["projects"])[1]["id"]
        .as_str()
        .unwrap()
        .to_string();
    std::fs::remove_dir_all(env.path("b/notes")).unwrap();
    env.ok(&here, &["link", &id]);
}

/// A project with an open and a completed task in a repo called `foo`.
fn project_with_two_tasks(env: &Env) -> std::path::PathBuf {
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let open = env.json(&repo, &["add", "open one"]);
    env.ok(&repo, &["add", "done one"]);
    let done = env.json(&repo, &["ls"]);
    let done = done
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["title"] == "done one")
        .unwrap();
    env.ok(&repo, &["done", &short(done)]);
    assert_eq!(open["title"], "open one");
    repo
}

#[test]
fn projects_rm_deletes_by_name_or_id_with_its_tasks() {
    let env = Env::new();
    let repo = project_with_two_tasks(&env);
    let elsewhere = env.path("elsewhere");

    let out = env.json(&elsewhere, &["projects", "rm", "FOO", "--yes"]);

    assert_eq!(out["project"]["name"], "foo");
    assert_eq!(out["open_tasks"], 1);
    assert_eq!(out["completed_tasks"], 1);
    let names = env.json(&elsewhere, &["projects"]);
    assert!(names.as_array().unwrap().iter().all(|p| p["name"] != "foo"));
    assert_eq!(
        env.json(&elsewhere, &["export"])["tasks"],
        serde_json::json!([])
    );

    // By id, and in words; the next command in the repo makes the project again, empty.
    env.ok(&repo, &["add", "again"]);
    let id = env.json(&repo, &["projects"]).as_array().unwrap()[0]["id"]
        .as_str()
        .unwrap()
        .to_string();
    let line = env.ok(&elsewhere, &["projects", "rm", &id, "-y"]);
    assert!(line.contains("Deleted project foo"), "{line}");
}

#[test]
fn projects_rm_needs_yes_without_a_terminal() {
    let env = Env::new();
    let repo = project_with_two_tasks(&env);

    let err = env.fails(&repo, &["projects", "rm", "foo"]);
    assert!(err.contains("needs confirmation"), "{err}");
    assert!(err.contains("hint: add `--yes`"), "{err}");
    let out = env.run(&repo, &["projects", "rm", "foo", "--json"]);
    assert!(!out.status.success());
    let err: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(err["code"], "confirm_required");

    // Nothing was deleted.
    assert_eq!(env.json(&repo, &["ls"]).as_array().unwrap().len(), 1);
}

#[test]
fn projects_rm_refuses_the_inbox_and_unknown_projects() {
    let env = Env::new();
    let repo = project_with_two_tasks(&env);
    env.ok(&repo, &["add", "--inbox", "idea"]);

    let err = env.fails(&repo, &["projects", "rm", "inbox", "--yes"]);
    assert!(err.contains("inbox can't be deleted"), "{err}");
    let err = env.fails(&repo, &["projects", "rm", "nope", "--yes"]);
    assert!(err.contains("no project named 'nope'"), "{err}");
    let err = env.fails(&repo, &["projects", "rm"]);
    assert!(err.contains("<PROJECT>"), "{err}");
    assert_eq!(
        env.json(&repo, &["ls", "--all"]).as_array().unwrap().len(),
        2
    );
}

#[test]
fn projects_keeps_listing_without_a_subcommand() {
    let env = Env::new();
    let repo = project_with_two_tasks(&env);

    assert!(env.ok(&repo, &["projects"]).contains("foo"));
    assert!(env.ok(&repo, &["projects", "--paths"]).contains("foo"));
}

#[test]
fn link_refuses_the_inbox() {
    let env = Env::new();
    let here = env.path("here");
    env.ok(
        &env.repo("foo", "https://forgejo.example.com/xleon/foo.git"),
        &["add", "--inbox", "idea"],
    );

    let err = env.fails(&here, &["link", "inbox"]);

    assert!(err.contains("can't be linked"), "{err}");
}

#[test]
fn link_asks_which_path_when_several_are_gone() {
    let env = Env::new();
    let remote = "https://forgejo.example.com/xleon/foo.git";
    let first = env.repo("first/foo", remote);
    let second = env.repo("second/foo", remote);
    env.ok(&first, &["add", "idea"]);
    env.ok(&second, &["ls"]);
    std::fs::remove_dir_all(env.tmp.path().join("first")).unwrap();
    std::fs::remove_dir_all(env.tmp.path().join("second")).unwrap();

    let here = env.path("here");
    let err = env.fails(&here, &["link", "foo"]);
    assert!(err.contains("--from"), "{err}");

    let gone = real(env.tmp.path()).join("first").join("foo");
    env.ok(
        &here,
        &["link", "foo", "--from", &format!("{}/", gone.display())],
    );
    assert_eq!(titles(&env.json(&here, &["ls"])), ["idea"]);

    // The name followed the directory.
    let err = env.fails(&here, &["link", "here", "--from", "/not/one/of/its/paths"]);
    assert!(err.contains("is not a path of"), "{err}");
    let live = real(&here);
    let err = env.fails(&here, &["link", "here", "--from", live.to_str().unwrap()]);
    assert!(err.contains("still exists"), "{err}");
}

#[test]
fn link_refuses_a_repo_whose_remote_already_has_a_project() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    env.ok(&repo, &["add", "idea"]);
    let other = env.repo("bar", "https://forgejo.example.com/xleon/bar.git");
    env.ok(&other, &["add", "another"]);

    let err = env.fails(&repo, &["link", "bar"]);

    assert!(
        err.contains("has a remote that belongs to project foo"),
        "{err}"
    );
}

#[test]
fn link_names_the_project_that_has_the_remote_as_an_alias() {
    let env = Env::new();
    let both = env.path("both");
    common::git(&both, &["init", "-q", "-b", "main"]);
    common::git(
        &both,
        &[
            "remote",
            "add",
            "one",
            "https://forgejo.example.com/xleon/one.git",
        ],
    );
    common::git(
        &both,
        &[
            "remote",
            "add",
            "two",
            "https://host.example.com/xleon/two.git",
        ],
    );
    env.ok(&both, &["add", "idea"]);
    let other = env.repo("other", "https://forgejo.example.com/xleon/other.git");
    env.ok(&other, &["add", "another"]);

    // One of the two remotes is the key and the other an alias: both name the project.
    for (i, url) in [
        "https://forgejo.example.com/xleon/one.git",
        "https://host.example.com/xleon/two.git",
    ]
    .iter()
    .enumerate()
    {
        let clone = env.repo(&format!("clone{i}"), url);
        let err = env.fails(&clone, &["link", "other"]);
        assert!(
            err.contains("has a remote that belongs to project both"),
            "{err}"
        );
    }
}

/// The checkout at `dir` now has the remote `url`.
fn set_remote(dir: &Path, url: &str) {
    common::git(dir, &["remote", "set-url", "origin", url]);
}

#[test]
fn a_renamed_repo_in_a_new_directory_asks_for_link_and_keeps_its_project() {
    let env = Env::new();
    let old = env.repo("old", "https://forgejo.example.com/xleon/old.git");
    env.ok(&old, &["add", "idea"]);
    // The repo is renamed on the forge: the old checkout is told, the new one is a clone.
    set_remote(&old, "https://forgejo.example.com/xleon/new.git");
    let new = env.repo("new", "https://forgejo.example.com/xleon/new.git");

    let out = env.run(&new, &["ls", "--json"]);
    assert!(!out.status.success());
    let err: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(err["code"], "no_project");
    assert!(
        err["hint"].as_str().unwrap().contains("`nudo link old`"),
        "{err}"
    );
    let err = env.fails(&new, &["init"]);
    assert!(err.contains("`nudo link old`"), "{err}");
    assert_eq!(env.json(&new, &["projects"]).as_array().unwrap().len(), 1);

    let linked = env.json(&new, &["link", "old"]);
    assert_eq!(linked["key"], "forgejo.example.com/xleon/new");
    assert_eq!(linked["name"], "new");
    assert_eq!(titles(&env.json(&new, &["ls"])), ["idea"]);
    assert_eq!(titles(&env.json(&old, &["ls"])), ["idea"]);
    assert_eq!(env.json(&new, &["projects"]).as_array().unwrap().len(), 1);
    // A clone still on the old remote finds the project too.
    let stale = env.repo("stale", "https://forgejo.example.com/xleon/old.git");
    assert_eq!(titles(&env.json(&stale, &["ls"])), ["idea"]);
}

#[test]
fn link_replaces_a_vanished_path_with_the_new_checkout() {
    let env = Env::new();
    let old = env.repo("old", "https://forgejo.example.com/xleon/old.git");
    env.ok(&old, &["add", "idea"]);
    std::fs::remove_dir_all(&old).unwrap();
    let new = env.repo("new", "git@github.com:xleon/new.git");

    let said = env.ok(&new, &["link", "old"]);

    assert!(said.contains("Project new is now also at"), "{said}");
    assert!(
        said.contains("It now follows github.com/xleon/new"),
        "{said}"
    );
    assert_eq!(titles(&env.json(&new, &["ls"])), ["idea"]);
    let projects = env.json(&new, &["projects"]);
    assert_eq!(projects.as_array().unwrap().len(), 1);
    assert_eq!(projects[0]["key"], "github.com/xleon/new");
    assert_eq!(projects[0]["missing_path"], false);
}

#[test]
fn init_new_creates_a_project_for_a_repo_that_looks_like_a_rename() {
    let env = Env::new();
    let old = env.repo("old", "https://forgejo.example.com/xleon/old.git");
    env.ok(&old, &["add", "idea"]);
    set_remote(&old, "https://forgejo.example.com/xleon/new.git");
    let new = env.repo("new", "https://forgejo.example.com/xleon/new.git");

    env.ok(&new, &["init", "--new"]);

    assert_eq!(env.json(&new, &["projects"]).as_array().unwrap().len(), 2);
    assert_eq!(titles(&env.json(&new, &["ls"])), Vec::<&str>::new());
}

#[test]
fn a_new_repo_of_the_same_owner_is_not_taken_for_a_move() {
    let env = Env::new();
    let old = env.repo("old", "https://forgejo.example.com/xleon/old.git");
    env.ok(&old, &["add", "idea"]);

    let other = env.repo("other", "https://forgejo.example.com/xleon/other.git");
    env.ok(&other, &["add", "mine"]);

    assert_eq!(env.json(&other, &["projects"]).as_array().unwrap().len(), 2);
}

#[test]
fn a_clone_on_another_path_of_a_known_repo_is_not_a_move() {
    let env = Env::new();
    let first = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    env.ok(&first, &["add", "idea"]);

    let clone = env.repo("elsewhere/foo", "https://forgejo.example.com/xleon/foo.git");
    env.ok(&clone, &["init"]);

    assert_eq!(titles(&env.json(&clone, &["ls"])), ["idea"]);
    assert_eq!(env.json(&clone, &["projects"]).as_array().unwrap().len(), 1);
}

#[test]
fn link_from_a_repo_with_a_remote_needs_a_server_that_knows_rekey() {
    use std::io::{BufRead, BufReader, Write};
    use std::sync::{Arc, Mutex};

    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let server = format!("http://{}", listener.local_addr().unwrap());
    let requests = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&requests);
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut first = String::new();
            reader.read_line(&mut first).unwrap();
            seen.lock().unwrap().push(first.trim().to_string());
            let body = r#"{"status":"ok","version":"0.0.1","api_version":3}"#;
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
        }
    });
    let env = Env::new();
    let repo = env.repo("new", "https://forgejo.example.com/xleon/new.git");

    let out = env
        .cmd(&repo, &["--json", "link", "old"])
        .env("NUDO_SERVER", &server)
        .output()
        .unwrap();

    assert!(!out.status.success());
    let err: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(err["code"], "server_too_old");
    assert_eq!(*requests.lock().unwrap(), ["GET /health HTTP/1.1"]);
}

/// Makes a plain-directory project as another machine would: it has a path there only.
fn init_on_other_machine(env: &Env, root: &Path) -> Value {
    let root = real(root);
    let root = root.to_str().unwrap();
    let identity = serde_json::json!({
        "key": root,
        "name": root.rsplit(['/', '\\']).next().unwrap(),
        "kind": "dir",
        "root": root,
        "machine": "other-machine",
    });
    ureq::post(format!("{}/projects/init", env.server))
        .header(CLIENT_HEADER, "test")
        .send_json(identity)
        .unwrap()
        .body_mut()
        .read_json::<Value>()
        .unwrap()["project"]
        .clone()
}

#[test]
fn link_attaches_a_project_that_has_no_path_on_this_machine() {
    let env = Env::new();
    let here = env.path("notes");
    let project = init_on_other_machine(&env, &here);

    let linked = env.json(&here, &["link", "notes"]);
    assert_eq!(linked["id"], project["id"]);

    env.ok(&here, &["add", "from here"]);
    assert_eq!(titles(&env.json(&here, &["ls"])), ["from here"]);
    let projects = env.ok(&here, &["projects"]);
    assert!(projects.contains("notes"), "{projects}");

    // It has a live path now, so a second link has nothing to move.
    let err = env.fails(&here, &["link", "notes"]);
    assert!(err.contains("no missing path"), "{err}");
}

#[test]
fn link_refuses_a_path_of_another_project() {
    let env = Env::new();
    let other = env.path("other");
    env.ok(&other, &["init"]);
    init_on_other_machine(&env, &env.path("elsewhere/notes"));

    let err = env.fails(&other, &["link", "notes"]);
    assert!(err.contains("already belongs to project"), "{err}");
}

#[test]
fn init_with_the_key_of_a_project_from_another_machine_points_to_link() {
    let env = Env::new();
    let here = env.path("notes");
    init_on_other_machine(&env, &here);

    let err = env.fails(&here, &["init"]);
    assert!(err.contains("already has key"), "{err}");
    assert!(err.contains("nudo link notes"), "{err}");

    env.ok(&here, &["link", "notes"]);
}

#[test]
fn token_is_sent_on_every_method() {
    let env = Env::with_token(Some("s3cret"));
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");

    // POST, GET, PATCH and DELETE all carry the token.
    let id = short(&env.json(&repo, &["add", "guarded"]));
    assert_eq!(titles(&env.json(&repo, &["ls"])), ["guarded"]);
    env.ok(&repo, &["edit", &id, "--title", "renamed"]);
    env.ok(&repo, &["done", &id]);
    env.ok(&repo, &["rm", &id]);

    let out = env
        .cmd(&repo, &["ls", "--json"])
        .env("NUDO_TOKEN", "wrong")
        .output()
        .unwrap();
    assert!(!out.status.success());
    let err: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(err["code"], "unauthorized");
}

#[test]
fn an_unknown_id_among_several_changes_nothing() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let id = short(&env.json(&repo, &["add", "keep me"]));

    for command in ["done", "rm"] {
        let out = env.run(&repo, &[command, &id, "ffffff", "--json"]);
        assert_eq!(out.status.code(), Some(1), "{command}");
        let err: Value = serde_json::from_slice(&out.stderr).unwrap();
        assert_eq!(err["code"], "not_found", "{command}");
        assert!(err.get("applied").is_none(), "{command}: {err}");
        assert_eq!(titles(&env.json(&repo, &["ls"])), ["keep me"], "{command}");
    }
}

#[test]
fn usage_errors_exit_with_2() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    for args in [
        &["-a", "add", "x"][..],
        &["add", "x", "--no-such-option"][..],
    ] {
        let out = env.run(&repo, args);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
    }
}

#[test]
fn repeated_ids_and_a_parent_with_its_subtask() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let parent = env.json(&repo, &["add", "parent"]);
    let id = short(&parent);
    let full_id = parent["id"].as_str().unwrap();
    let sub = short(&env.json(&repo, &["add", "child", "--parent", &id]));

    assert_eq!(
        titles(&env.json(&repo, &["done", &id, &id, full_id])),
        ["parent"]
    );

    // Deleting the parent takes the subtask with it; naming both is no error.
    let deleted = env.json(&repo, &["rm", &id, &sub]);
    assert_eq!(titles(&deleted["deleted"]), ["parent", "child"]);
    assert_eq!(
        titles(&env.json(&repo, &["ls", "--done"])),
        Vec::<&str>::new()
    );
}

#[test]
fn rm_of_a_subtask_before_its_parent_deletes_the_parent_once() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let parent = short(&env.json(&repo, &["add", "parent"]));
    let child = short(&env.json(&repo, &["add", "child", "--parent", &parent]));

    let deleted = env.json(&repo, &["rm", &child, &parent]);
    assert_eq!(titles(&deleted["deleted"]), ["parent", "child"]);
}

#[test]
fn edit_subtasks_and_show() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let parent = env.json(&repo, &["add", "release", "--due", "+3d"]);
    let id = short(&parent);
    env.ok(&repo, &["add", "tag the version", "--parent", &id]);
    let sibling = short(&env.json(&repo, &["add", "announce"]));
    env.ok(&repo, &["add", "write the post", "--parent", &sibling]);

    let edited = env.json(
        &repo,
        &["edit", &id, "--no-due", "--notes", "check the changelog"],
    );
    assert!(edited["due_date"].is_null());

    let shown = env.ok(&repo, &["show", &id]);
    assert!(shown.contains("check the changelog"), "{shown}");
    assert!(shown.contains("tag the version"), "{shown}");
    assert!(!shown.contains("write the post"), "{shown}");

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
fn edit_with_blank_notes_to_add_has_nothing_to_change() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let id = short(&env.json(&repo, &["add", "plain"]));

    let err = env.fails(&repo, &["edit", &id, "--append-notes", "  "]);
    assert!(err.contains("nothing to change"), "{err}");
}

#[test]
fn comments_are_added_listed_and_shown() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let task = short(&env.json(&repo, &["add", "ship it"]));

    assert_eq!(env.ok(&repo, &["comment", "ls", &task]), "No comments.\n");
    assert_eq!(env.json(&repo, &["comment", "ls", &task]), json!([]));
    let shown = env.ok(&repo, &["show", &task]);
    assert!(!shown.contains("Comments"), "{shown}");

    let first = env.json(
        &repo,
        &["comment", "add", &task, "is", "this", "the", "plan?"],
    );
    assert_eq!(first["body_md"], "is this the plan?");
    assert_eq!(first["short_id"], short(&first));
    let out = env.ok(&repo, &["comment", "add", &task, "a *second*\nthought"]);
    assert!(out.starts_with("Added comment "), "{out}");
    assert!(out.ends_with(&format!(" to {task} ship it\n")), "{out}");

    let listed = env.json(&repo, &["comment", "ls", &task]);
    let bodies: Vec<&str> = listed
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["body_md"].as_str().unwrap())
        .collect();
    assert_eq!(bodies, ["is this the plan?", "a *second*\nthought"]);
    let second = short(&listed[1]);
    let text = env.ok(&repo, &["comment", "ls", &task]);
    assert!(text.starts_with(&format!("{}  ", short(&first))), "{text}");
    assert!(
        text.contains(&format!("  is this the plan?\n\n{second}  ")),
        "{text}"
    );
    assert!(text.ends_with("\n  a *second*\n  thought\n"), "{text}");

    let shown = env.ok(&repo, &["show", &task]);
    assert!(shown.contains("\n\nComments\n"), "{shown}");
    assert!(shown.ends_with("  thought\n"), "{shown}");
    let shown = env.json(&repo, &["show", &task]);
    assert_eq!(shown["task"]["comments"][1]["short_id"], second);
}

#[test]
fn questions_are_asked_answered_withdrawn_and_shown() {
    let env = Env::with_db();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    env.ok(&repo, &["ls"]);
    env.give_factory_stages();
    let task = short(&env.json(&repo, &["add", "ship it"]));

    let asked = env.json(
        &repo,
        &[
            "comment", "add", &task, "--author", "Agent", "--option", "yes", "--option", "no",
            "ship", "it?",
        ],
    );
    assert_eq!(asked["kind"], "question");
    assert_eq!(asked["options"], json!(["yes", "no"]));
    let question = short(&asked);
    assert_eq!(
        env.json(&repo, &["show", &task])["task"]["stage"],
        "needs-input"
    );

    let text = env.ok(&repo, &["comment", "ls", &task]);
    assert!(
        text.contains("  ship it?\n  1. yes\n  2. no\n  question \u{b7} unanswered"),
        "{text}"
    );
    let shown = env.ok(&repo, &["show", &task]);
    assert!(
        shown.contains("\n1 unanswered question\nComments\n"),
        "{shown}"
    );
    let line = env.ok(&repo, &["ls"]);
    assert!(line.contains("\u{2047}"), "{line}");

    let err = env.run(&repo, &["edit", &task, "--stage", "in-progress", "--json"]);
    assert!(!err.status.success());
    let err: Value = serde_json::from_slice(&err.stderr).unwrap();
    assert_eq!(err["code"], "open_questions");
    assert!(err["error"].as_str().unwrap().contains(&question), "{err}");
    assert!(
        err["hint"].as_str().unwrap().contains("comment withdraw"),
        "{err}"
    );

    env.ok(&repo, &["edit", &task, "--no-stage"]);
    let parked = env.ok(&repo, &["ls", "--stage", "needs-input"]);
    assert!(!parked.contains(&task), "{parked}");
    assert!(env.ok(&repo, &["ls"]).contains(&task));
    assert!(env.ok(&repo, &["ls"]).contains("\u{2047}"));

    let reply = env.json(
        &repo,
        &[
            "comment",
            "add",
            &task,
            "--reply-to",
            &question,
            "yes",
            "please",
        ],
    );
    assert_eq!(reply["reply_to"], asked["id"]);
    let text = env.ok(&repo, &["comment", "ls", &task]);
    assert!(
        text.contains("question \u{b7} answered with \u{ab}yes please\u{bb}"),
        "{text}"
    );
    assert!(
        text.contains(&format!(
            "  \u{21b3} to #{question} \u{b7} Agent: \u{ab}ship it?\u{bb}\n  yes please"
        )),
        "{text}"
    );
    assert!(
        !env.ok(&repo, &["show", &task])
            .contains("unanswered question")
    );
    env.ok(&repo, &["edit", &task, "--stage", "in-progress"]);

    let again = env.json(
        &repo,
        &["comment", "add", &task, "--question", "and", "then?"],
    );
    let again = short(&again);
    let out = env.ok(&repo, &["comment", "withdraw", &again]);
    assert_eq!(out, format!("Withdrew question {again}\n"));
    let text = env.ok(&repo, &["comment", "ls", &task]);
    assert!(text.ends_with("question \u{b7} withdrawn\n"), "{text}");
    let spanish = stdout_in(&env, "es", &repo, &["comment", "ls", &task]);
    assert!(spanish.contains("pregunta \u{b7} retirada"), "{spanish}");

    let note = short(&env.json(&repo, &["comment", "add", &task, "plain"]));
    let err = env.fails(&repo, &["comment", "withdraw", &note]);
    assert!(err.contains("question"), "{err}");
}

#[test]
fn a_comment_carries_the_author_of_the_flag_the_environment_or_the_config() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let task = short(&env.json(&repo, &["add", "ship it"]));

    let agent = "DeepSeek 4.1 Flash \u{b7} reviewer";
    let flagged = env.json(&repo, &["comment", "add", &task, "--author", agent, "ok"]);
    assert_eq!(flagged["author"], agent);

    // The flag wins over `NUDO_AUTHOR`, which wins over the config file's `author`.
    let config = env.path("author").join("config.toml");
    std::fs::write(&config, "author = \"From config\"\n").unwrap();
    let add = |author_env: Option<&str>, extra: &[&str]| {
        let mut args = vec!["comment", "add", task.as_str(), "--json"];
        args.extend_from_slice(extra);
        args.extend(["--", "hi"]);
        let mut cmd = env.cmd(&repo, &args);
        cmd.env("NUDO_CONFIG", &config);
        if let Some(name) = author_env {
            cmd.env("NUDO_AUTHOR", name);
        }
        let out = cmd.output().unwrap();
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{stderr}");
        serde_json::from_slice::<Value>(&out.stdout).unwrap()
    };
    assert_eq!(add(None, &[])["author"], "From config");
    assert_eq!(add(Some("From env"), &[])["author"], "From env");
    let flag = add(Some("From env"), &["--author", "  Flag "]);
    assert_eq!(flag["author"], "Flag");

    let text = env.ok(&repo, &["comment", "ls", &task]);
    assert!(text.contains(&format!("{agent} \u{b7} 20")), "{text}");
    let listed = env.json(&repo, &["comment", "ls", &task]);
    assert_eq!(listed[0]["author"], agent);
    assert_eq!(listed[3]["author"], "Flag");

    let bell = ["comment", "add", &task, "--author", "a\u{7}b", "x"];
    let err = env.fails(&repo, &bell);
    assert!(
        err.contains("a comment author can't contain control characters"),
        "{err}"
    );
    let long = "x".repeat(101);
    let err = env.fails(&repo, &["comment", "add", &task, "--author", &long, "x"]);
    assert!(err.contains("at most 100 characters"), "{err}");
}

/// `nudo comment edit <id> --json -- <text>`: the flag goes before the `--`.
fn json_edit(env: &Env, repo: &Path, id: &str, text: &str) -> Value {
    let out = env.ok(repo, &["comment", "edit", id, "--json", "--", text]);
    serde_json::from_str(&out).unwrap()
}

#[test]
fn a_comment_is_edited_by_its_id() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let task = short(&env.json(&repo, &["add", "discuss"]));
    let added = env.json(
        &repo,
        &["comment", "add", &task, "--author", "Diego", "first"],
    );
    let id = short(&added);

    let edited = json_edit(&env, &repo, &id, "hello\nworld");
    assert_eq!(edited["id"], added["id"]);
    assert_eq!(edited["author"], "Diego");
    assert_eq!(edited["created_at"], added["created_at"]);
    assert_eq!(edited["body_md"], "hello\nworld");
    let shown = env.json(&repo, &["show", &task]);
    assert_eq!(shown["task"]["comments"][0]["body_md"], "hello\nworld");

    let out = env.ok(&repo, &["comment", "edit", &id, "again", "and", "again"]);
    assert_eq!(out, format!("Edited comment {id}\n"));
    let listed = env.json(&repo, &["comment", "ls", &task]);
    assert_eq!(listed[0]["body_md"], "again and again");

    let stderr = env.fails(&repo, &["comment", "edit", "ffffff", "x"]);
    assert!(stderr.contains("not found: comment ffffff"), "{stderr}");
    let stderr = env.fails(&repo, &["comment", "edit", &id, " "]);
    assert!(stderr.contains("can't be empty"), "{stderr}");
}

#[test]
fn comments_are_all_found_before_any_is_deleted() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let task = short(&env.json(&repo, &["add", "ship it"]));
    let first = env.json(&repo, &["comment", "add", &task, "first"]);
    let second = short(&env.json(&repo, &["comment", "add", &task, "second"]));

    // Made moments apart, both IDs start with the same time stamp.
    let prefix = &first["id"].as_str().unwrap()[..4];
    let out = env.run(&repo, &["comment", "rm", prefix, "--json"]);
    assert_eq!(out.status.code(), Some(1));
    let err: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(err["code"], "ambiguous");
    assert_eq!(
        err["error"],
        format!("prefix '{prefix}' matches more than one comment")
    );
    assert!(err.get("deleted").is_none(), "{err}");
    let stderr = env.fails(&repo, &["comment", "rm", prefix]);
    assert!(stderr.contains("more than one comment"), "{stderr}");

    // A missing one stops the command before any is deleted.
    let out = env.run(
        &repo,
        &["comment", "rm", &second, &second, "ffffff", "--json"],
    );
    assert_eq!(out.status.code(), Some(1));
    let err: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(err["code"], "not_found");
    assert!(err.get("deleted").is_none(), "{err}");
    let listed = env.json(&repo, &["comment", "ls", &task]);
    assert!(
        listed
            .as_array()
            .unwrap()
            .iter()
            .any(|c| short(c) == second)
    );
    let third = short(&env.json(&repo, &["comment", "add", &task, "third"]));
    let out = env.run(&repo, &["comment", "rm", &third, "ffffff"]);
    assert!(!out.status.success());
    assert!(out.stdout.is_empty(), "{:?}", out.stdout);
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(stderr.contains("not found: comment ffffff"), "{stderr}");
    // A comment named twice is deleted once.
    let deleted = env.json(&repo, &["comment", "rm", &second, &second, &third]);
    assert_eq!(deleted["deleted"].as_array().unwrap().len(), 2);

    // After `--`, a comment may start with a hyphen, as a Markdown list does.
    let out = env.ok(
        &repo,
        &["comment", "add", "--json", &task, "--", "- a list"],
    );
    let list: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(list["body_md"], "- a list");

    // Named by its full ID and its short one, or in another case, a comment goes once.
    let first_id = first["id"].as_str().unwrap();
    let list = short(&list);
    let upper = list.to_uppercase();
    let deleted = env.json(
        &repo,
        &["comment", "rm", first_id, &short(&first), &list, &upper],
    );
    assert_eq!(deleted, json!({ "deleted": [first_id, list] }));
    assert_eq!(env.json(&repo, &["comment", "ls", &task]), json!([]));
    let stderr = env.fails(&repo, &["comment", "rm", &short(&first)]);
    assert!(stderr.contains("not found: comment"), "{stderr}");
}

#[test]
fn remote_links_are_added_listed_shown_found_and_removed() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let task = short(&env.json(&repo, &["add", "ship it"]));
    let other = short(&env.json(&repo, &["add", "other"]));
    let url = "https://github.com/acme/app/pull/7";

    assert_eq!(env.ok(&repo, &["remote", "ls", &task]), "No links.\n");
    assert_eq!(env.json(&repo, &["remote", "ls", &task]), json!([]));
    let out = env.ok(&repo, &["remote", "add", &task, url]);
    assert_eq!(out, format!("Linked {task} ship it to {url}\n"));
    // Adding it again is not an error and does not duplicate it.
    let link = env.json(&repo, &["remote", "add", &task, url]);
    assert_eq!(link["source"], "github:github.com/acme/app");
    assert_eq!(link["kind"], "pull_request");
    assert_eq!(link["remote_id"], "7");
    let id = short(&link);

    let listed = env.ok(&repo, &["remote", "ls", &task]);
    assert_eq!(listed, format!("{id}  pull request  {url}\n"));
    assert_eq!(env.json(&repo, &["remote", "ls", &task]), json!([link]));
    let shown = env.ok(&repo, &["show", &task]);
    let heading = format!("\n\nLinks\n  {id}  pull request");
    assert!(shown.contains(&heading), "{shown}");
    let shown = env.json(&repo, &["show", &task]);
    assert_eq!(shown["task"]["links"], json!([link]));

    // Another task links the same item with a link of its own: the note names the first,
    // and `find` lists both, the oldest link first.
    let shared = env.json(&repo, &["remote", "add", &other, url]);
    assert_ne!(shared["id"], link["id"]);
    let any_form = "https://github.com/acme/app/pulls/7";
    let found = env.json(&repo, &["remote", "find", any_form]);
    assert_eq!(found.as_array().unwrap().len(), 2);
    assert_eq!(short(&found[0]), task);

    // A host nudo does not know needs its service.
    let unknown = "https://git.example.com/a/b/issues/3";
    let stderr = env.fails(&repo, &["remote", "add", &task, unknown]);
    assert!(stderr.contains("--service"), "{stderr}");
    let second = env.json(
        &repo,
        &["remote", "add", &task, unknown, "--service", "forgejo"],
    );
    assert_eq!(second["source"], "forgejo:git.example.com/a/b");

    // Made moments apart, both IDs start with the same time stamp.
    let prefix = &link["id"].as_str().unwrap()[..4];
    let out = env.run(&repo, &["remote", "rm", &task, prefix, "--json"]);
    let err: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(err["code"], "ambiguous");
    assert_eq!(
        err["error"],
        format!("prefix '{prefix}' matches more than one link")
    );

    let removed = env.json(&repo, &["remote", "rm", &task, &id, &short(&second)]);
    assert_eq!(removed, json!({ "detached": [id, short(&second)] }));
    assert_eq!(env.json(&repo, &["remote", "ls", &task]), json!([]));
    assert_eq!(short(&env.json(&repo, &["remote", "find", url])[0]), other);
    env.json(&repo, &["remote", "rm", &other, &short(&shared)]);
    assert_eq!(env.json(&repo, &["remote", "find", url]), json!([]));
    assert_eq!(
        env.ok(&repo, &["remote", "find", url]),
        "No task links that item.\n"
    );
    let stderr = env.fails(&repo, &["remote", "rm", &task, &id]);
    assert!(stderr.contains("not found: link"), "{stderr}");
}

#[test]
fn a_shared_item_is_named_by_add_and_listed_by_find() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let task = short(&env.json(&repo, &["add", "ship it"]));
    let other = short(&env.json(&repo, &["add", "other"]));
    let url = "https://github.com/acme/app/pull/7";

    // Nothing links it yet.
    assert_eq!(env.json(&repo, &["remote", "find", url]), json!([]));
    let none = env.ok(&repo, &["remote", "find", url]);
    assert_eq!(none, "No task links that item.\n");

    // The first task has nobody to name; the second names the first.
    let out = env.ok(&repo, &["remote", "add", &task, url]);
    assert_eq!(out, format!("Linked {task} ship it to {url}\n"));
    let out = env.ok(&repo, &["remote", "add", &other, url]);
    let head = format!("Linked {other} other to {url}\n");
    assert_eq!(out, format!("{head}Also linked by:\n  {task}  ship it\n"));
    // The notes are not part of `--json`.
    let link = env.json(&repo, &["remote", "add", &task, url]);
    assert_eq!(link["remote_id"], "7");

    // The service given to `add` is the one used to find the others.
    let unknown = "https://git.example.com/a/b/issues/3";
    let args = ["remote", "add", &task, unknown, "--service", "forgejo"];
    env.json(&repo, &args);
    let args = ["remote", "add", &other, unknown, "--service", "forgejo"];
    let out = env.ok(&repo, &args);
    assert!(
        out.contains(&format!("Also linked by:\n  {task}  ship it")),
        "{out}"
    );

    let found = env.json(&repo, &["remote", "find", url]);
    let ids: Vec<String> = found.as_array().unwrap().iter().map(short).collect();
    assert_eq!(ids, [task, other]);
    let lines = env.ok(&repo, &["remote", "find", url]);
    assert_eq!(lines.lines().count(), 2, "{lines}");
    assert!(
        lines.contains("ship it") && lines.contains("other"),
        "{lines}"
    );
}

#[test]
fn links_are_all_found_before_any_is_unlinked() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let task = short(&env.json(&repo, &["add", "ship it"]));
    let add = |n: u32| {
        let url = format!("https://github.com/acme/app/issues/{n}");
        env.json(&repo, &["remote", "add", &task, &url])
    };
    let (first_link, second_link) = (add(1), add(2));
    let (first, second) = (short(&first_link), short(&second_link));

    // A missing one stops everything: nothing is unlinked, not even what came before.
    let upper = second.to_uppercase();
    let out = env.run(
        &repo,
        &[
            "remote", "rm", &task, &second, &upper, "ffffff", &first, "--json",
        ],
    );
    assert!(!out.status.success());
    let err: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(err["code"], "not_found");
    assert!(err.get("detached").is_none(), "{err}");
    let listed = env.json(&repo, &["remote", "ls", &task]);
    assert_eq!(listed.as_array().unwrap().len(), 2);

    // An ambiguous prefix next to a valid reference removes nothing either.
    let prefix = &first_link["id"].as_str().unwrap()[..4];
    let out = env.run(&repo, &["remote", "rm", &task, &first, prefix, "--json"]);
    let err: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(err["code"], "ambiguous");
    assert_eq!(env.json(&repo, &["remote", "ls", &task]), listed);

    // A link named by its ID and by a fragment of it is unlinked once, without error.
    let id = first_link["id"].as_str().unwrap();
    let removed = env.json(&repo, &["remote", "rm", &task, id, &first]);
    assert_eq!(removed, json!({ "detached": [id] }));
    let left = env.json(&repo, &["remote", "ls", &task]);
    assert_eq!(left.as_array().unwrap().len(), 1);
    assert_eq!(left[0]["id"], second_link["id"]);
}

#[test]
fn edit_adds_to_the_notes_without_replacing_them() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let task = env.json(&repo, &["add", "write", "--notes", "first"]);
    let id = short(&task);

    let edited = env.json(&repo, &["edit", &id, "--append-notes", "- last"]);
    assert_eq!(edited["notes_md"], "first\n\n- last");
    let edited = env.json(&repo, &["edit", &id, "--prepend-notes", "zero"]);
    assert_eq!(edited["notes_md"], "zero\n\nfirst\n\n- last");
    // Together with a stage, in one call; blank text alone changes nothing to ask for.
    let edited = env.json(
        &repo,
        &[
            "edit",
            &id,
            "--append-notes",
            "more",
            "--stage",
            "needs-input",
        ],
    );
    assert_eq!(edited["notes_md"], "zero\n\nfirst\n\n- last\n\nmore");
    assert_eq!(edited["stage"], "needs-input");
    let err = env.fails(&repo, &["edit", &id, "--append-notes", "  "]);
    assert!(err.contains("--append-notes"), "{err}");

    let out = env.run(&repo, &["edit", &id, "--notes", "x", "--append-notes", "y"]);
    assert_eq!(out.status.code(), Some(2));
    let shown = env.json(&repo, &["show", &id]);
    assert_eq!(shown["task"]["notes_md"], "zero\n\nfirst\n\n- last\n\nmore");
}

#[test]
fn edit_refuses_notes_that_changed_since_they_were_read() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let task = env.json(&repo, &["add", "write", "--notes", "first"]);
    let id = short(&task);
    let shown = env.json(&repo, &["show", &id]);
    let hash = shown["task"]["notes_hash"].as_str().unwrap().to_string();
    assert_eq!(hash, nudo_core::model::notes_hash("first"));

    // A change of stage in between does not matter: only the notes are compared.
    env.json(&repo, &["edit", &id, "--stage", "needs-input"]);
    let edited = env.json(
        &repo,
        &["edit", &id, "--notes", "second", "--if-unchanged", &hash],
    );
    assert_eq!(edited["notes_md"], "second");
    assert_eq!(edited["notes_hash"], nudo_core::model::notes_hash("second"));

    // The hash is stale now.
    let out = env.run(
        &repo,
        &[
            "--json",
            "edit",
            &id,
            "--notes",
            "third",
            "--if-unchanged",
            &hash,
        ],
    );
    assert_eq!(out.status.code(), Some(1));
    let err: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(err["code"], "notes_changed");
    assert!(
        err["hint"].as_str().unwrap().contains("notes_hash"),
        "{err}"
    );
    let shown = env.json(&repo, &["show", &id]);
    assert_eq!(shown["task"]["notes_md"], "second");

    let out = env.run(
        &repo,
        &["edit", &id, "--title", "x", "--if-unchanged", &hash],
    );
    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn notes_history_lists_shows_and_restores_versions() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let task = env.json(&repo, &["add", "write", "--notes", "first"]);
    let id = short(&task);
    assert_eq!(env.json(&repo, &["notes", "history", &id]), json!([]));
    assert!(
        env.ok(&repo, &["notes", "history", &id])
            .contains("No earlier")
    );

    env.ok(
        &repo,
        &["edit", &id, "--notes", "second", "--author", "Opus"],
    );
    env.ok(
        &repo,
        &["edit", &id, "--append-notes", "tail", "--author", "Sonnet"],
    );
    let list = env.json(&repo, &["notes", "history", &id]);
    let list = list.as_array().unwrap();
    assert_eq!(list.len(), 2);
    assert_eq!(
        (list[0]["seq"].as_u64(), list[0]["notes_md"].as_str()),
        (Some(2), Some("second"))
    );
    assert_eq!(list[1]["replaced_by"], "Opus");
    let text = env.ok(&repo, &["notes", "history", &id]);
    assert!(
        text.contains("v2") && text.contains("Opus") && text.contains("first"),
        "{text}"
    );
    let one = env.json(&repo, &["notes", "history", &id, "v1"]);
    assert_eq!(one["notes_md"], "first");
    assert!(
        env.ok(&repo, &["notes", "history", &id, "1"])
            .contains("first")
    );

    // Restoring keeps the notes it replaces, so it can be undone.
    let restored = env.json(&repo, &["notes", "restore", &id, "1", "--author", "me"]);
    assert_eq!(restored["notes_md"], "first");
    let list = env.json(&repo, &["notes", "history", &id]);
    assert_eq!(list[0]["seq"], 3);
    assert_eq!(list[0]["notes_md"], "second\n\ntail");
    assert_eq!(list[0]["replaced_by"], "me");
    env.json(&repo, &["notes", "restore", &id, "v3"]);
    assert_eq!(
        env.json(&repo, &["show", &id])["task"]["notes_md"],
        "second\n\ntail"
    );

    let out = env.run(&repo, &["--json", "notes", "restore", &id, "9"]);
    assert_eq!(out.status.code(), Some(1));
    let err: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(err["code"], "not_found");
    let out = env.run(&repo, &["notes", "history", &id, "x"]);
    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn edit_changes_the_parent() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let parent = env.json(&repo, &["add", "release"]);
    let id = short(&parent);
    env.ok(&repo, &["add", "tag the version", "--parent", &id]);
    let task = env.json(&repo, &["add", "write the post"]);
    let task_id = short(&task);

    let moved = env.json(&repo, &["edit", &task_id, "--parent", &id]);
    assert_eq!(moved["parent_id"], parent["id"]);
    assert_eq!(moved["id"], task["id"]);
    let shown = env.json(&repo, &["show", &id]);
    assert_eq!(
        titles(&shown["subtasks"]),
        ["tag the version", "write the post"]
    );

    let back = env.json(&repo, &["edit", &task_id, "--no-parent"]);
    assert!(back["parent_id"].is_null());
    let shown = env.ok(&repo, &["show", &id]);
    assert!(!shown.contains("write the post"), "{shown}");

    // The server's rules come back as its errors: not under one of its own subtasks.
    let child = short(&env.json(&repo, &["add", "child", "--parent", &task_id]));
    let other = short(&env.json(&repo, &["add", "other"]));
    let err = env.fails(&repo, &["edit", &task_id, "--parent", &child]);
    assert!(err.contains("its own subtasks"), "{err}");

    let err = env.fails(&repo, &["edit", &other, "--parent", &id, "--no-parent"]);
    assert!(err.contains("--no-parent"), "{err}");
    let err = env.fails(&repo, &["edit", &other]);
    assert!(err.contains("--parent, --no-parent"), "{err}");
}

/// Five tasks, `a` to `e`, each a subtask of the one before. Their short ids.
fn five_levels(env: &Env, repo: &std::path::Path) -> [String; 5] {
    let mut above: Option<String> = None;
    ["a", "b", "c", "d", "e"].map(|title| {
        let task = match &above {
            Some(parent) => env.json(repo, &["add", title, "--parent", parent]),
            None => env.json(repo, &["add", title]),
        };
        above = Some(short(&task));
        short(&task)
    })
}

#[test]
fn ls_and_show_go_down_five_levels() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let ids = five_levels(&env, &repo);

    let listed = env.ok(&repo, &["ls"]);
    for (depth, (id, title)) in ids.iter().zip(["a", "b", "c", "d", "e"]).enumerate() {
        let line = format!("\n{}○ {id} {title}", "    ".repeat(depth));
        assert!(listed.contains(&line), "{listed}");
    }
    let shown = env.ok(&repo, &["show", &ids[0]]);
    for (depth, (id, title)) in ids
        .iter()
        .zip(["a", "b", "c", "d", "e"])
        .skip(1)
        .enumerate()
    {
        let line = format!("\n{}○ {id} {title}", "    ".repeat(depth));
        assert!(shown.contains(&line), "{shown}");
    }
    let shown = env.json(&repo, &["show", &ids[0]]);
    assert_eq!(titles(&shown["subtasks"]), ["b", "c", "d", "e"]);
}

#[test]
fn rm_of_a_task_and_one_far_below_it_deletes_the_tree_once() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let [a, _, _, d, _] = five_levels(&env, &repo);

    let deleted = env.json(&repo, &["rm", &d, &a]);
    assert_eq!(titles(&deleted["deleted"]), ["a", "d"]);
    assert_eq!(titles(&env.json(&repo, &["ls"])), Vec::<&str>::new());
}

#[test]
fn edit_project_five_levels_down_points_at_the_top_task() {
    let env = Env::new();
    let (home, _away) = two_projects(&env);
    let [a, _, _, _, e] = five_levels(&env, &home);

    let out = env.run(&home, &["edit", &e, "--project", "bar", "--json"]);
    assert!(!out.status.success());
    let err: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert!(err["hint"].as_str().unwrap().contains(&a), "{err}");

    let moved = env.json(&home, &["edit", &a, "--project", "bar"]);
    let deepest = env.json(&home, &["show", &e]);
    assert_eq!(deepest["task"]["project_id"], moved["project_id"]);
}

/// Two projects, `home` and `away`, each with its repository, already known to the server.
fn two_projects(env: &Env) -> (PathBuf, PathBuf) {
    let home = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let away = env.repo("bar", "https://forgejo.example.com/xleon/bar.git");
    env.ok(&home, &["ls"]);
    env.ok(&away, &["ls"]);
    (home, away)
}

#[test]
fn edit_project_moves_a_task_with_its_subtasks() {
    let env = Env::new();
    let (home, away) = two_projects(&env);
    let parent = env.json(&home, &["add", "release"]);
    let id = short(&parent);
    env.ok(&home, &["add", "tag the version", "--parent", &id]);
    let bar_id = env.json(&away, &["add", "anchor"])["project_id"].clone();

    let text = env.ok(&home, &["edit", &id, "--project", "bar"]);
    assert!(text.contains("moved to bar"), "{text}");
    let shown = env.json(&home, &["show", &id]);
    assert_eq!(shown["task"]["project_id"], bar_id);
    assert_eq!(titles(&shown["subtasks"]), ["tag the version"]);
    assert_eq!(shown["subtasks"][0]["project_id"], bar_id);
    assert!(!env.ok(&home, &["ls"]).contains("release"));
    assert!(env.ok(&away, &["ls"]).contains("release"));

    // Moving to the project it is already in changes nothing and says nothing.
    let json = env.json(&away, &["edit", &id, "--project", "bar"]);
    assert_eq!(json["project_id"], bar_id);
    let text = env.ok(&away, &["edit", &id, "--project", "bar"]);
    assert!(!text.contains("moved"), "{text}");
}

#[test]
fn edit_project_takes_a_name_an_id_or_the_inbox() {
    let env = Env::new();
    let (home, away) = two_projects(&env);
    let task = short(&env.json(&home, &["add", "wander"]));
    let bar_id = env.json(&away, &["add", "anchor"])["project_id"]
        .as_str()
        .unwrap()
        .to_string();

    let moved = env.json(&home, &["edit", &task, "--project", &bar_id]);
    assert_eq!(moved["project_id"], bar_id);
    let moved = env.json(&home, &["edit", &task, "--project", "BAR"]);
    assert_eq!(moved["project_id"], bar_id);
    env.ok(&home, &["add", "--inbox", "idea"]);
    let inbox = env.ok(&home, &["edit", &task, "--project", "inbox"]);
    assert!(inbox.contains("moved to"), "{inbox}");
    let shown = env.json(&home, &["show", &task]);
    assert_ne!(shown["task"]["project_id"], bar_id);
}

#[test]
fn edit_project_refuses_a_subtask() {
    let env = Env::new();
    let (home, _away) = two_projects(&env);
    let parent = short(&env.json(&home, &["add", "release"]));
    let child = env.json(&home, &["add", "tag", "--parent", &parent]);
    let child_id = short(&child);

    let out = env.run(&home, &["edit", &child_id, "--project", "bar", "--json"]);
    assert!(!out.status.success());
    let err: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(err["code"], "invalid");
    assert!(err["hint"].as_str().unwrap().contains(&parent), "{err}");
    let shown = env.json(&home, &["show", &child_id]);
    assert_eq!(shown["task"]["project_id"], child["project_id"]);
}

#[test]
fn edit_project_conflicts_with_parent() {
    let env = Env::new();
    let (home, _away) = two_projects(&env);
    let task = short(&env.json(&home, &["add", "one"]));
    let other = short(&env.json(&home, &["add", "two"]));
    let err = env.fails(
        &home,
        &["edit", &task, "--project", "bar", "--parent", &other],
    );
    assert!(err.contains("cannot be used with"), "{err}");
    let err = env.fails(&home, &["edit", &task, "--project", "bar", "--no-parent"]);
    assert!(err.contains("cannot be used with"), "{err}");
}

#[test]
fn edit_project_checks_the_stage_against_the_target() {
    let env = Env::with_db();
    let home = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    env.ok(&home, &["ls"]);
    // Only `home` has a factory; `away` keeps the two default stages.
    env.give_factory_stages();
    let away = env.repo("bar", "https://forgejo.example.com/xleon/bar.git");
    env.ok(&away, &["ls"]);
    let task = short(&env.json(&home, &["add", "ship it"]));
    let err = env.fails(
        &home,
        &["edit", &task, "--project", "bar", "--stage", "ready"],
    );
    assert!(err.contains("ready"), "{err}");
    let shown = env.json(&home, &["show", &task]);
    assert!(
        shown["task"]["stage"].is_null() || shown["task"]["stage"] == "open",
        "{shown}"
    );

    // Without `--stage`, a stage the target lacks is cleared and one it has is kept.
    env.ok(&home, &["edit", &task, "--stage", "on-review"]);
    let moved = env.json(&home, &["edit", &task, "--project", "bar"]);
    assert!(moved["stage"].is_null(), "{moved}");
    env.ok(&away, &["edit", &task, "--stage", "needs-input"]);
    let back = env.json(&away, &["edit", &task, "--project", "foo"]);
    assert_eq!(back["stage"], "needs-input");
}

#[test]
fn edit_project_keeps_labels_by_name_and_adds_new_ones_there() {
    let env = Env::new();
    let (home, away) = two_projects(&env);
    let task = short(&env.json(&home, &["add", "fix", "-l", "ui", "-l", "type/bug"]));
    env.ok(&away, &["add", "other", "-l", "ui"]);

    let moved = env.json(&home, &["edit", &task, "--project", "bar", "-l", "later"]);
    assert_eq!(label_names(&moved), ["later", "type/bug", "ui"]);
    let labels = env.json(&away, &["labels"]);
    let names: Vec<&str> = labels
        .as_array()
        .unwrap()
        .iter()
        .map(|l| l["name"].as_str().unwrap())
        .collect();
    assert!(
        names.contains(&"later") && names.contains(&"type/bug"),
        "{labels}"
    );
}

#[test]
fn edit_project_unknown_is_not_found() {
    let env = Env::new();
    let (home, _away) = two_projects(&env);
    let task = short(&env.json(&home, &["add", "one"]));
    let out = env.run(&home, &["edit", &task, "--project", "nowhere", "--json"]);
    assert!(!out.status.success());
    let err: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(err["code"], "not_found");
}

fn label_names(task: &Value) -> Vec<&str> {
    task["labels"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| l["name"].as_str().unwrap())
        .collect()
}

#[test]
fn labels_are_added_removed_and_listed() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let task = env.json(
        &repo,
        &["add", "fix the crash", "-l", "type/bug", "--label", "ui"],
    );
    assert_eq!(label_names(&task), ["type/bug", "ui"]);
    assert_eq!(task["labels"][0]["color"].as_str().unwrap().len(), 6);
    let id = short(&task);
    let plain = env.json(&repo, &["add", "no labels"]);
    assert_eq!(plain["labels"], serde_json::json!([]));

    // Names match ignoring case and keep their first spelling; adding twice is a no-op.
    let edited = env.json(
        &repo,
        &[
            "edit",
            &id,
            "-l",
            "later",
            "-l",
            "UI",
            "--unlabel",
            "TYPE/BUG",
        ],
    );
    assert_eq!(label_names(&edited), ["later", "ui"]);
    let line = env.ok(&repo, &["edit", &id, "--unlabel", "later"]);
    assert!(line.contains("fix the crash [ui]"), "{line}");
    assert!(env.ok(&repo, &["ls"]).contains("fix the crash [ui]"));
    assert!(env.ok(&repo, &["show", &id]).contains("fix the crash [ui]"));

    // A label the project doesn't have is a typo, refused with nothing applied.
    let out = env.run(&repo, &["edit", &id, "--unlabel", "uii", "--json"]);
    assert!(!out.status.success());
    let err: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(err["code"], "not_found");
    let out = env.run(&repo, &["edit", &id, "-l", "x", "--unlabel", "x", "--json"]);
    let err: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(err["code"], "invalid");
    assert_eq!(
        label_names(&env.json(&repo, &["show", &id])["task"]),
        ["ui"]
    );

    // Labels with no open task left stay listed, so their color stays theirs.
    let labels = env.json(&repo, &["labels"]);
    let listed: Vec<(&str, u64)> = labels
        .as_array()
        .unwrap()
        .iter()
        .map(|l| {
            (
                l["name"].as_str().unwrap(),
                l["open_tasks"].as_u64().unwrap(),
            )
        })
        .collect();
    assert_eq!(listed, [("later", 0), ("type/bug", 0), ("ui", 1)]);
    let text = env.ok(&repo, &["labels"]);
    assert_eq!(
        text,
        "foo\n[later]       0\n[type/bug]    0\n[ui]          1\n"
    );

    // Another project's labels by name, and a directory that is no project.
    let docs = env.path("docs");
    env.ok(&docs, &["init"]);
    assert_eq!(env.ok(&docs, &["labels"]), "docs\nNo labels.\n");
    assert_eq!(env.json(&docs, &["labels", "-p", "foo"]), labels);
    let elsewhere = env.path("elsewhere");
    let err = env.fails(&elsewhere, &["labels"]);
    assert!(err.contains("--project"), "{err}");
}

#[test]
fn labels_are_renamed_recolored_and_deleted_by_name() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let task = env.json(&repo, &["add", "fix", "-l", "bug", "-l", "ui"]);
    let id = short(&task);

    // Names match ignoring case; the label keeps its id, so it stays on its task.
    let renamed = env.json(&repo, &["labels", "rename", "BUG", "defect"]);
    assert_eq!(renamed["name"], "defect");
    assert_eq!(
        label_names(&env.json(&repo, &["show", &id])["task"]),
        ["defect", "ui"]
    );
    assert_eq!(
        env.ok(&repo, &["labels", "rename", "ui", "look"]),
        "Renamed label ui to [look]\n"
    );

    let recolored = env.json(&repo, &["labels", "color", "defect", "#ABCDEF"]);
    assert_eq!(recolored["color"], "abcdef");
    assert_eq!(
        env.ok(&repo, &["labels", "color", "look", "112233"]),
        "Label [look] is now 112233\n"
    );
    let err = env.fails(&repo, &["labels", "color", "look", "blue"]);
    assert!(err.contains("blue"), "{err}");

    // Another project's labels by name, with `-p` before or after the subcommand.
    let docs = env.path("docs");
    env.ok(&docs, &["init"]);
    let renamed = env.json(&docs, &["labels", "-p", "foo", "rename", "look", "view"]);
    assert_eq!(renamed["name"], "view");
    env.ok(&docs, &["labels", "rename", "-p", "foo", "view", "ui"]);

    // Unknown names and name clashes are refused, with nothing changed.
    let unknown: [&[&str]; 3] = [
        &["labels", "rename", "nope", "x"],
        &["labels", "color", "nope", "000000"],
        &["labels", "rm", "nope"],
    ];
    for args in unknown {
        let mut args = args.to_vec();
        args.push("--json");
        let out = env.run(&repo, &args);
        assert!(!out.status.success());
        let err: Value = serde_json::from_slice(&out.stderr).unwrap();
        assert_eq!(err["code"], "not_found", "{args:?}");
    }
    let out = env.run(&repo, &["labels", "rename", "defect", "UI", "--json"]);
    assert!(!out.status.success());
    let err: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(err["code"], "label_exists");

    // Removing takes the label off its tasks.
    let gone = env.json(&repo, &["labels", "rm", "DEFECT"]);
    assert_eq!(gone["name"], "defect");
    assert_eq!(
        env.ok(&repo, &["labels", "rm", "ui"]),
        "Deleted label [ui]\n"
    );
    assert_eq!(env.ok(&repo, &["labels"]), "foo\nNo labels.\n");
    assert_eq!(
        label_names(&env.json(&repo, &["show", &id])["task"]),
        [] as [&str; 0]
    );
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
    // Inside one it lists that project, unless `-a` asks for every one.
    assert_eq!(titles(&env.json(&repo, &[])), ["fix the build"]);
    assert_eq!(env.ok(&repo, &["-a"]), all);

    assert_eq!(
        titles(&env.json(&outside, &["search", "BUILD"])),
        ["fix the build"]
    );
    let dump = env.json(&outside, &["export"]);
    assert_eq!(dump["tasks"].as_array().unwrap().len(), 2);
}

#[test]
fn search_filters_by_project_and_status() {
    let env = Env::new();
    let outside = env.path("random");
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    env.ok(&outside, &["add", "build a shed", "--inbox"]);
    env.ok(&repo, &["add", "fix the build"]);
    let done = env.json(&repo, &["add", "build docs"]);
    env.ok(&repo, &["done", &short(&done)]);

    let search = |dir: &Path, args: &[&str]| {
        let found = env.json(dir, &[&["search", "build"], args].concat());
        let mut titles = titles(&found)
            .into_iter()
            .map(String::from)
            .collect::<Vec<_>>();
        titles.sort();
        titles
    };
    assert_eq!(search(&outside, &[]).len(), 3);
    assert_eq!(search(&repo, &["--here"]), ["build docs", "fix the build"]);
    assert_eq!(search(&repo, &["--here", "--open"]), ["fix the build"]);
    assert_eq!(search(&outside, &["--done"]), ["build docs"]);
    let err = env.fails(&outside, &["search", "build", "--here"]);
    assert!(err.contains("without `--here`"), "{err}");
}

#[test]
fn search_shows_where_the_notes_match() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let task = env.json(
        &repo,
        &["add", "Deploy", "--notes", "Push the docker image"],
    );
    env.ok(&repo, &["add", "Docker cleanup"]);

    let found = env.json(&repo, &["search", "docker"]);
    assert_eq!(titles(&found), ["Docker cleanup", "Deploy"]);
    assert_eq!(found[1]["snippet"], "Push the **docker** image");

    let out = env.ok(&repo, &["search", "docker", "--here"]);
    let indent = " ".repeat(3 + short(&task).len());
    assert!(
        out.contains(&format!("Deploy ≡\n{indent}Push the docker image")),
        "{out}"
    );
}

#[test]
fn search_aligns_the_snippet_of_a_subtask_with_its_title() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let parent = env.json(&repo, &["add", "Docker release"]);
    let id = short(&parent);
    let child = env.json(
        &repo,
        &[
            "add",
            "Build",
            "--parent",
            &id,
            "--notes",
            "the docker image",
        ],
    );

    let out = env.ok(&repo, &["search", "docker", "--here"]);
    let indent = " ".repeat(7 + short(&child).len());
    assert!(
        out.contains(&format!("Build ≡\n{indent}the docker image")),
        "{out}"
    );
}

#[test]
fn stop_refuses_remote_servers() {
    let env = Env::new();
    let out = env
        .cmd(env.tmp.path(), &["stop"])
        .env("NUDO_SERVER", "http://host.example.ts.net:7878")
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("not on this machine"));

    let out = env
        .cmd(env.tmp.path(), &["stop", "--json"])
        .env("NUDO_SERVER", "http://host.example.ts.net:7878")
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

    let out = env
        .cmd(&repo, &["ls", "--json"])
        .env("NUDO_SERVER", "http://127.0.0.1:9")
        .output()
        .unwrap();
    assert!(!out.status.success());
    let err: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(err["code"], "transport");
}

#[test]
#[cfg(unix)]
fn a_deleted_current_directory_is_named_as_such() {
    let env = Env::new();
    let base = env.cmd(&env.path("."), &["ls"]);
    // The shell enters a directory and deletes it from under itself, as a user would.
    let mut cmd = std::process::Command::new("sh");
    cmd.arg("-c")
        .arg(r#"mkdir gone && cd gone && rmdir ../gone && exec "$0" "$@""#)
        .arg(base.get_program())
        // Everything but `-C <dir>`, which would hide the failure.
        .args(base.get_args().skip(2))
        .current_dir(env.path("."));
    for (key, value) in base.get_envs() {
        match value {
            Some(value) => cmd.env(key, value),
            None => cmd.env_remove(key),
        };
    }
    let out = cmd.output().unwrap();
    assert!(!out.status.success());
    let err = String::from_utf8(out.stderr).unwrap();
    assert!(err.contains("current directory does not exist"), "{err}");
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

    let out = env
        .cmd(&repo, &["ls", "--json"])
        .env("NUDO_SERVER", format!("http://127.0.0.1:{port}"))
        .env("NUDO_AUTOSTART", "1")
        .env("NUDO_NUDOD", env.tmp.path().join("does-not-exist"))
        .output()
        .unwrap();
    assert!(!out.status.success());
    let err: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(err["code"], "transport");
    let message = err["error"].as_str().unwrap();
    assert!(!message.contains("could not be started"), "{message}");
    assert!(!message.contains("started nudod"), "{message}");
}

#[test]
fn a_request_to_a_down_local_server_tries_to_start_it() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    // A free port: bound and released, so nothing listens there.
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();

    let out = env
        .cmd(&repo, &["ls", "--json"])
        .env("NUDO_SERVER", format!("http://127.0.0.1:{port}"))
        .env("NUDO_AUTOSTART", "1")
        .env("NUDO_NUDOD", env.tmp.path().join("does-not-exist"))
        .output()
        .unwrap();
    assert!(!out.status.success());
    let err: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(err["code"], "io");
    let message = err["error"].as_str().unwrap();
    assert!(message.contains("could not be started"), "{message}");
}

#[test]
fn concurrent_config_sets_keep_every_key() {
    let env = Env::new();
    let config = env.tmp.path().join("conf/config.toml");
    let nudo = |args: &[&str]| {
        let mut cmd = env.cmd(env.tmp.path(), args);
        cmd.env("NUDO_CONFIG", &config)
            .env_remove("NUDO_SERVER")
            .env_remove("NUDO_AUTOSTART");
        cmd
    };
    let pairs = [
        ("lang", "en"),
        ("author", "Someone"),
        ("tui.theme", "mono"),
        ("tui.icons", "false"),
    ];
    let children: Vec<_> = pairs
        .iter()
        .map(|(key, value)| nudo(&["config", "set", key, value]).spawn().unwrap())
        .collect();
    for mut child in children {
        assert!(child.wait().unwrap().success());
    }
    let read: Vec<(String, String)> = pairs
        .iter()
        .map(|(key, _)| {
            let out = nudo(&["config", "get", key]).output().unwrap();
            (
                key.to_string(),
                String::from_utf8(out.stdout).unwrap().trim().to_string(),
            )
        })
        .collect();
    let expected: Vec<(String, String)> = pairs
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    assert_eq!(read, expected);
}

#[test]
fn config_ignores_and_keeps_keys_written_by_another_version() {
    let env = Env::new();
    let config = env.tmp.path().join("conf/config.toml");
    std::fs::create_dir_all(config.parent().unwrap()).unwrap();
    std::fs::write(&config, "future_key = 1\n[tui]\nicon = true\n").unwrap();
    let nudo = |args: &[&str]| {
        env.cmd(env.tmp.path(), args)
            .env("NUDO_CONFIG", &config)
            .env_remove("NUDO_SERVER")
            .env_remove("NUDO_AUTOSTART")
            .env_remove("NUDO_LANG")
            .output()
            .unwrap()
    };

    let set = nudo(&["config", "set", "lang", "es"]);
    assert!(
        set.status.success(),
        "{}",
        String::from_utf8_lossy(&set.stderr)
    );
    let text = std::fs::read_to_string(&config).unwrap();
    assert!(
        text.contains("future_key = 1") && text.contains("icon = true"),
        "{text}"
    );

    let shown = nudo(&["config", "--json"]);
    let json: serde_json::Value = serde_json::from_slice(&shown.stdout).unwrap();
    assert_eq!(
        json["unknown_keys"],
        serde_json::json!(["future_key", "tui.icon"])
    );
    let plain = nudo(&["config"]);
    let stderr = String::from_utf8_lossy(&plain.stderr);
    assert!(stderr.contains("future_key, tui.icon"), "{stderr}");
}

#[test]
fn config_set_get_unset_keeps_comments() {
    let env = Env::new();
    let config = env.tmp.path().join("conf/config.toml");
    let nudo = |args: &[&str]| {
        env.cmd(env.tmp.path(), args)
            .env("NUDO_CONFIG", &config)
            .env_remove("NUDO_SERVER")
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
    let json: Value =
        serde_json::from_str(&ok(&["--json", "config", "get", "backup.keep"])).unwrap();
    assert_eq!(json["source"], "file");
    assert_eq!(ok(&["config", "get", "autostart"]).trim(), "false");

    let text = std::fs::read_to_string(&config).unwrap();
    assert!(text.starts_with("# my settings\n"), "{text}");
    assert!(text.contains("[backup]"), "{text}");

    ok(&["config", "unset", "backup.dir"]);
    ok(&["config", "unset", "backup.keep"]);
    assert_eq!(
        ok(&["config", "get", "backup.dir"]).trim(),
        "(not set; nudod uses backups/ next to its database)"
    );
    assert_eq!(ok(&["config", "get", "backup.keep"]).trim(), "10 (default)");
    assert_eq!(
        ok(&["config", "get", "backup.enabled"]).trim(),
        "true (default)"
    );
    let json: Value =
        serde_json::from_str(&ok(&["--json", "config", "get", "backup.keep"])).unwrap();
    assert_eq!(json["value"], "10");
    assert_eq!(json["source"], "default");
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

/// Runs `nudo` against the config file at `config`, with no server in the environment.
fn nudo_with_config(env: &Env, config: &std::path::Path, args: &[&str]) -> std::process::Output {
    env.cmd(env.tmp.path(), args)
        .env("NUDO_CONFIG", config)
        .env_remove("NUDO_SERVER")
        .env_remove("NUDO_AUTOSTART")
        .output()
        .unwrap()
}

#[test]
fn config_set_refuses_a_server_url_with_a_query() {
    let env = Env::new();
    let config = env.tmp.path().join("conf/config.toml");
    std::fs::create_dir_all(config.parent().unwrap()).unwrap();
    std::fs::write(&config, "autostart = true\n").unwrap();

    let out = nudo_with_config(
        &env,
        &config,
        &["config", "set", "server", "https://h/x?y", "--json"],
    );
    assert!(!out.status.success());
    let err: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(err["code"], "config");
    assert_eq!(
        std::fs::read_to_string(&config).unwrap(),
        "autostart = true\n"
    );
}

#[test]
fn config_unset_repairs_a_server_url_written_by_hand() {
    let env = Env::new();
    let config = env.tmp.path().join("conf/config.toml");
    std::fs::create_dir_all(config.parent().unwrap()).unwrap();
    std::fs::write(&config, "server = \"https://h/x?y\"\n").unwrap();

    let out = nudo_with_config(&env, &config, &["config", "unset", "server"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(!std::fs::read_to_string(&config).unwrap().contains("server"));
}

#[test]
fn config_errors_follow_the_language() {
    let env = Env::new();
    let config = env.tmp.path().join("conf/config.toml");
    std::fs::create_dir_all(config.parent().unwrap()).unwrap();
    std::fs::write(&config, "autostart = 3\n").unwrap();
    let run = |lang: &str, args: &[&str]| {
        let out = env
            .cmd(env.tmp.path(), args)
            .env("NUDO_CONFIG", &config)
            .env("NUDO_LANG", lang)
            .env_remove("NUDO_SERVER")
            .env_remove("NUDO_AUTOSTART")
            .output()
            .unwrap();
        assert!(!out.status.success());
        String::from_utf8_lossy(&out.stderr).into_owned()
    };

    assert!(run("es", &["ls"]).contains("no es válido"));
    assert!(run("es", &["config", "get", "autostart"]).contains("no es válido"));
    let json = run("es", &["ls", "--json"]);
    assert!(json.contains("invalid "), "{json}");

    std::fs::write(&config, "").unwrap();
    let out = env
        .cmd(env.tmp.path(), &["ls"])
        .env("NUDO_CONFIG", &config)
        .env("NUDO_LANG", "es")
        .env("NUDO_SERVER", "http://h/?x")
        .output()
        .unwrap();
    assert!(String::from_utf8_lossy(&out.stderr).contains("no puede llevar query"));
}

#[test]
fn invalid_errors_follow_the_language() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");

    let spanish = run_in(&env, "es", &repo, &["add", " "]);
    assert!(!spanish.status.success());
    let stderr = String::from_utf8_lossy(&spanish.stderr);
    assert!(stderr.contains("una tarea necesita un título"), "{stderr}");

    let english = run_in(&env, "es", &repo, &["add", " ", "--json"]);
    let stderr = String::from_utf8_lossy(&english.stderr);
    assert!(stderr.contains("\"code\":\"invalid\""), "{stderr}");
    assert!(stderr.contains("a task needs a title"), "{stderr}");
    assert!(!stderr.contains("reason"), "{stderr}");
}

#[test]
fn config_shows_a_file_that_does_not_load() {
    let env = Env::new();
    let config = env.tmp.path().join("conf/config.toml");
    std::fs::create_dir_all(config.parent().unwrap()).unwrap();
    std::fs::write(&config, "server = \"https://h/x?y\"\n").unwrap();

    let out = nudo_with_config(&env, &config, &["config"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stdout).contains("https://h/x?y"));
}

#[test]
fn config_get_reports_the_server_in_use_and_its_source() {
    let env = Env::new();
    let config = env.tmp.path().join("config.toml");
    let get = |server_env: Option<&str>, args: &[&str]| {
        let mut cmd = env.cmd(env.tmp.path(), args);
        cmd.env("NUDO_CONFIG", &config).env_remove("NUDO_SERVER");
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
fn config_lang_is_set_from_the_file_or_the_environment() {
    let env = Env::new();
    let config = env.tmp.path().join("config.toml");
    let get = |lang_env: Option<&str>| {
        let mut cmd = env.cmd(env.tmp.path(), &["config", "get", "lang"]);
        cmd.env("NUDO_CONFIG", &config);
        if let Some(lang) = lang_env {
            cmd.env("NUDO_LANG", lang);
        }
        let out = cmd.output().unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap().trim().to_string()
    };
    let set = |value: &str| {
        let mut cmd = env.cmd(env.tmp.path(), &["config", "set", "lang", value]);
        assert!(cmd.env("NUDO_CONFIG", &config).status().unwrap().success());
    };

    set("es");
    assert_eq!(get(None), "es");
    assert_eq!(get(Some("it")), "it (from NUDO_LANG)");
}

#[test]
fn config_tui_theme_is_the_environments_over_the_files_over_the_default() {
    let env = Env::new();
    let config = env.tmp.path().join("config.toml");
    let get = |theme_env: Option<&str>| {
        let mut cmd = env.cmd(env.tmp.path(), &["config", "get", "tui.theme"]);
        cmd.env("NUDO_CONFIG", &config);
        if let Some(theme) = theme_env {
            cmd.env("NUDO_TUI_THEME", theme);
        }
        let out = cmd.output().unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap().trim().to_string()
    };

    assert_eq!(get(None), "default (default)");
    let mut set = env.cmd(env.tmp.path(), &["config", "set", "tui.theme", "mine"]);
    assert!(set.env("NUDO_CONFIG", &config).status().unwrap().success());
    assert_eq!(get(None), "mine");
    assert_eq!(get(Some("other")), "other (from NUDO_TUI_THEME)");
}

#[test]
fn config_tui_density_takes_only_its_words_from_the_file_and_the_environment() {
    let env = Env::new();
    let config = env.tmp.path().join("config.toml");
    let run = |args: &[&str], density_env: Option<&str>| {
        let mut cmd = env.cmd(env.tmp.path(), args);
        cmd.env("NUDO_CONFIG", &config).env("NUDO_LANG", "en");
        if let Some(density) = density_env {
            cmd.env("NUDO_TUI_DENSITY", density);
        }
        let out = cmd.output().unwrap();
        let text = |b: Vec<u8>| String::from_utf8(b).unwrap().trim().to_string();
        (out.status.success(), text(out.stdout), text(out.stderr))
    };
    let get = |density_env| run(&["config", "get", "tui.density"], density_env);

    assert_eq!(get(None).1, "compact (default)");
    let (ok, _, err) = run(&["config", "set", "tui.density", "cozy"], None);
    assert!(!ok);
    assert!(err.contains("compact, comfortable"), "{err}");
    assert!(run(&["config", "set", "tui.density", "comfortable"], None).0);
    assert_eq!(get(None).1, "comfortable");
    assert_eq!(get(Some("compact")).1, "compact (from NUDO_TUI_DENSITY)");
    // A word that is not a density stops only the TUI, which reads it: the rest of the
    // CLI, agents included, goes on.
    assert_eq!(get(Some("cozy")).1, "cozy (from NUDO_TUI_DENSITY)");
    let (ok, _, err) = run(&["config", "unset", "tui.density"], Some("cozy"));
    assert!(ok, "{err}");
}

#[test]
fn yes_no_variables_take_the_config_words() {
    let env = Env::new();
    let config = env.tmp.path().join("config.toml");
    let out = env
        .cmd(env.tmp.path(), &["config", "get", "autostart"])
        .env("NUDO_CONFIG", &config)
        .env("NUDO_AUTOSTART", "OFF")
        .output()
        .unwrap();
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).starts_with("false"));

    let out = env
        .cmd(env.tmp.path(), &["--json", "ls"])
        .env("NUDO_CONFIG", &config)
        .env("NUDO_TUI_ICONS", "maybe")
        .output()
        .unwrap();
    assert!(!out.status.success());
    let err: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(err["code"], "config");
    assert!(err["error"].to_string().contains("NUDO_TUI_ICONS"), "{err}");
}

/// `--json` is for scripts: stdout and stderr are the same bytes in every language.
#[test]
fn json_output_does_not_depend_on_the_language() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let plain = env.path("notes");
    env.ok(&repo, &["add", "write", "--due", "today"]);

    let with_lang = |dir: &Path, lang: &str, args: &[&str]| {
        let mut cmd = env.cmd(dir, args);
        let out = cmd.env("NUDO_LANG", lang).output().unwrap();
        (out.status.code(), out.stdout, out.stderr)
    };
    let cases: [(&Path, &[&str]); 4] = [
        (&repo, &["ls", "--json"]),
        (&repo, &["show", "nonexistent", "--json"]),
        (&plain, &["ls", "--json"]),
        (&repo, &["config", "get", "nonsense", "--json"]),
    ];
    for (dir, args) in cases {
        // "xx" is no bundled language; the check keeps holding as languages are added.
        let english = with_lang(dir, "en", args);
        for lang in ["xx", "es", "ko"] {
            assert_eq!(with_lang(dir, lang, args), english, "{args:?} in {lang}");
        }
    }
}

/// `nudo standup --json`, as the CLI declares it, to read its output back.
#[derive(Serialize, Deserialize)]
struct Standup {
    yesterday: Yesterday,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    weekend: Option<Weekend>,
    today: Today,
    tomorrow: Tomorrow,
}

#[derive(Serialize, Deserialize)]
struct Weekend {
    from: NaiveDate,
    to: NaiveDate,
    completed: Vec<Task>,
}

#[derive(Serialize, Deserialize)]
struct Yesterday {
    date: NaiveDate,
    completed: Vec<Task>,
}

#[derive(Serialize, Deserialize)]
struct Today {
    date: NaiveDate,
    completed: Vec<Task>,
    overdue: Vec<Task>,
    due: Vec<Task>,
}

#[derive(Serialize, Deserialize)]
struct Tomorrow {
    date: NaiveDate,
    due: Vec<Task>,
}

/// A project in `nudo projects --json`, as the CLI declares it.
#[derive(Serialize, Deserialize)]
struct ProjectRow {
    #[serde(flatten)]
    summary: ProjectSummary,
    paths: Vec<String>,
    missing_path: bool,
}

/// A project in `nudo projects rm --json`, as the CLI declares it.
#[derive(Serialize, Deserialize)]
struct DeletedProject {
    project: Project,
    open_tasks: u64,
    completed_tasks: u64,
}

/// `out` is `T` printed pretty, its fields in the order `T` declares them.
fn in_declaration_order<T: Serialize + DeserializeOwned>(out: &str) -> T {
    let value: T = serde_json::from_str(out).unwrap();
    assert_eq!(
        out,
        format!("{}\n", serde_json::to_string_pretty(&value).unwrap())
    );
    value
}

/// `out` is printed pretty, with the keys of every object sorted.
fn pretty_and_sorted(out: &str) {
    let value: Value = serde_json::from_str(out).unwrap();
    assert_eq!(
        out,
        format!("{}\n", serde_json::to_string_pretty(&value).unwrap())
    );
}

/// `out` is one line, with the keys of every object sorted.
fn compact_and_sorted(out: &str) {
    let value: Value = serde_json::from_str(out).unwrap();
    assert_eq!(out, format!("{value}\n"));
}

/// `--json` output keeps its bytes, which scripts and agents may compare. Each command
/// prints in one of three layouts, checked by printing the parsed output back in it.
#[test]
fn json_output_keeps_its_layout() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let json = |dir: &Path, args: &[&str]| env.ok(dir, &[args, &["--json"]].concat());

    // Pretty, fields in the order their type declares them.
    let added = json(
        &repo,
        &["add", "parent", "--due", "today", "-n", "release notes"],
    );
    let id = in_declaration_order::<Task>(&added).short_id();
    let child = json(&repo, &["add", "child", "--parent", &id]);
    let child = in_declaration_order::<Task>(&child).short_id();
    let child2 = json(&repo, &["add", "child 2", "--parent", &id]);
    let child2 = in_declaration_order::<Task>(&child2).short_id();
    in_declaration_order::<Task>(&json(&repo, &["reorder", &child2, "--before", &child]));
    in_declaration_order::<Task>(&json(&repo, &["edit", &id, "--title", "the parent"]));
    in_declaration_order::<Vec<Task>>(&json(&repo, &["ls"]));
    in_declaration_order::<Vec<Task>>(&json(&repo, &[]));
    in_declaration_order::<Vec<SearchHit>>(&json(&repo, &["search", "release"]));
    in_declaration_order::<Vec<Task>>(&json(&repo, &["done", &child]));
    in_declaration_order::<Vec<Task>>(&json(&repo, &["undo", &child]));
    in_declaration_order::<Standup>(&json(&repo, &["standup"]));
    in_declaration_order::<Vec<ProjectRow>>(&json(&repo, &["projects", "--paths"]));
    json(&repo, &["edit", &child, "-l", "ui"]);
    in_declaration_order::<Vec<LabelSummary>>(&json(&repo, &["labels"]));
    let comment = json(&repo, &["comment", "add", &id, "why?"]);
    let comment = in_declaration_order::<Comment>(&comment).short_id();
    in_declaration_order::<Vec<Comment>>(&json(&repo, &["comment", "ls", &id]));
    let edit = env.ok(&repo, &["comment", "edit", &comment, "--json", "--", "new"]);
    in_declaration_order::<Comment>(&edit);
    let item = "https://github.com/acme/foo/issues/1";
    let link = json(&repo, &["remote", "add", &id, item]);
    let link = in_declaration_order::<TaskLink>(&link).short_id();
    in_declaration_order::<Vec<TaskLink>>(&json(&repo, &["remote", "ls", &id]));
    in_declaration_order::<Vec<Task>>(&json(&repo, &["remote", "find", item]));
    let old = env.path("docs/notes");
    in_declaration_order::<InitOutcome>(&json(&old, &["init"]));
    in_declaration_order::<Project>(&json(&old, &["rename", "journal"]));
    let new = env.path("areas").join("notes");
    std::fs::rename(&old, &new).unwrap();
    in_declaration_order::<Project>(&json(&new, &["link", "journal"]));
    let gone = env.ok(&new, &["projects", "rm", "journal", "--yes", "--json"]);
    in_declaration_order::<DeletedProject>(&gone);

    // Pretty, with the keys of every object sorted, tasks' fields too.
    pretty_and_sorted(&json(&repo, &["show", &id]));
    pretty_and_sorted(&json(&repo, &["export"]));
    pretty_and_sorted(&json(&repo, &["backup", "--status"]));
    pretty_and_sorted(&json(&repo, &["comment", "rm", &comment]));
    pretty_and_sorted(&json(&repo, &["remote", "rm", &id, &link]));
    pretty_and_sorted(&json(&repo, &["rm", &id]));

    devices_keep_their_layout();

    // One line with sorted keys: `stop`, `config` and errors, on stderr.
    let config = env.tmp.path().join("layout.toml");
    let run = |server: &str, args: &[&str]| {
        env.cmd(env.tmp.path(), &[args, &["--json"]].concat())
            .env("NUDO_CONFIG", &config)
            .env("NUDO_SERVER", server)
            .output()
            .unwrap()
    };
    // Nothing listens on port 1: a local server that is down.
    let down = "http://127.0.0.1:1";
    let stopped = run(down, &["stop"]);
    assert_eq!(
        String::from_utf8(stopped.stdout).unwrap(),
        "{\"stopped\":false}\n"
    );
    let config_cases: [(&str, &[&str]); 8] = [
        (down, &["config"]),
        (down, &["config", "set", "backup.keep", "5"]),
        (
            "http://remote.example:7878",
            &["config", "set", "backup.keep", "6"],
        ),
        (down, &["config", "set", "lang", "es"]),
        (down, &["config"]),
        (down, &["config", "get", "server"]),
        (down, &["config", "get", "backup.dir"]),
        (down, &["config", "unset", "backup.keep"]),
    ];
    for (server, args) in config_cases {
        let out = run(server, args);
        assert!(out.status.success(), "{args:?}");
        compact_and_sorted(&String::from_utf8(out.stdout).unwrap());
    }
    let plain = env.path("plain");
    let error_cases: [(&Path, &[&str]); 3] = [
        (&repo, &["show", "zzzz"]),
        (&plain, &["ls"]),
        (&repo, &["backup"]),
    ];
    for (dir, args) in error_cases {
        let out = env.run(dir, &[args, &["--json"]].concat());
        assert!(!out.status.success(), "{args:?}");
        compact_and_sorted(&String::from_utf8(out.stderr).unwrap());
    }
}

/// Runs `nudo` with `NUDO_LANG` set; returns the output, which may be a failure.
fn run_in(env: &Env, lang: &str, dir: &Path, args: &[&str]) -> std::process::Output {
    env.cmd(dir, args).env("NUDO_LANG", lang).output().unwrap()
}

fn stdout_in(env: &Env, lang: &str, dir: &Path, args: &[&str]) -> String {
    let out = run_in(env, lang, dir, args);
    assert!(
        out.status.success(),
        "nudo {args:?} failed:\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn nudo_lang_es_shows_spanish_text() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let plain = env.path("notes");

    assert_eq!(
        stdout_in(&env, "es", &repo, &["ls"]).trim(),
        "foo\nSin tareas."
    );
    assert_eq!(
        stdout_in(&env, "en", &repo, &["ls"]).trim(),
        "foo\nNo tasks."
    );

    // The inbox exists once something is added to it. It is shown translated, and still
    // named `Inbox` in English.
    env.ok(&plain, &["add", "--inbox", "idea"]);
    let projects = stdout_in(&env, "es", &repo, &["projects"]);
    assert!(projects.contains("Bandeja de entrada"), "{projects}");
    assert!(!projects.contains("Inbox"), "{projects}");
    assert!(stdout_in(&env, "en", &repo, &["projects"]).contains("Inbox"));

    // Errors and their hints too.
    let out = run_in(&env, "es", &plain, &["add", "idea"]);
    let err = String::from_utf8(out.stderr).unwrap();
    assert!(err.starts_with("error: "), "{err}");
    // The server's error is translated even under the hint the CLI adds to it.
    assert!(
        err.contains("no está dentro de un repositorio git"),
        "{err}"
    );
    assert!(err.contains("\npista: ejecuta `nudo init`"), "{err}");
    assert!(err.contains("`--inbox`"), "{err}");

    // A task in the inbox is listed under the translated name.
    let all = stdout_in(&env, "es", &repo, &["ls", "--all"]);
    assert!(
        all.contains("idea") && all.contains("Bandeja de entrada"),
        "{all}"
    );
}

#[test]
fn the_inbox_is_found_by_its_english_or_translated_name() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    env.ok(&repo, &["add", "--inbox", "idea"]);
    // The inbox cannot be renamed, but the lookup must find it before the server says so.
    for (lang, name) in [
        ("es", "Bandeja de entrada"),
        ("es", "inbox"),
        ("en", "Inbox"),
    ] {
        let out = run_in(&env, lang, &repo, &["rename", "--project", name, "Other"]);
        let err = String::from_utf8(out.stderr).unwrap();
        assert!(!out.status.success(), "{lang} {name}");
        assert!(
            !err.contains("no hay ningún proyecto") && !err.contains("no project named"),
            "{lang} {name}: {err}"
        );
    }
    // In English the translated name means nothing.
    let args = ["rename", "--project", "Bandeja de entrada", "Other"];
    let err = String::from_utf8(run_in(&env, "en", &repo, &args).stderr).unwrap();
    assert!(err.contains("no project named"), "{err}");
}

#[test]
fn json_is_identical_in_every_language() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let plain = env.path("notes");
    env.ok(&repo, &["add", "write the cli", "--due", "today"]);
    env.ok(&plain, &["add", "--inbox", "idea"]);

    let same = |dir: &Path, args: &[&str]| {
        let mut args = args.to_vec();
        args.push("--json");
        let english = run_in(&env, "en", dir, &args);
        let spanish = run_in(&env, "es", dir, &args);
        assert_eq!(english.status.code(), spanish.status.code(), "{args:?}");
        assert_eq!(english.stdout, spanish.stdout, "{args:?}");
        assert_eq!(english.stderr, spanish.stderr, "{args:?}");
        english
    };
    same(&repo, &["ls"]);
    same(&repo, &["ls", "--all"]);
    same(&repo, &["projects"]);
    // An error reaches stderr as the same JSON.
    let failed = same(&plain, &["ls"]);
    assert!(!failed.status.success());

    // The inbox keeps its stored name.
    let projects = env.json(&repo, &["projects"]);
    let inbox = projects
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["kind"] == "inbox")
        .unwrap();
    assert_eq!(inbox["name"], "Inbox");
}

#[test]
fn a_project_named_like_the_inbox_wins_over_it() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    env.ok(&repo, &["add", "--inbox", "idea"]);
    let name = "Bandeja de entrada";
    let rename = |new: &str| run_in(&env, "es", &repo, &["rename", "--project", name, new]);

    // Without such a project the translated name selects the inbox, which the server
    // refuses to rename: the lookup itself did not fail.
    let out = rename("Other");
    let err = String::from_utf8(out.stderr).unwrap();
    assert!(!out.status.success());
    assert!(
        !err.contains("no hay ningún proyecto") && !err.contains("varios proyectos"),
        "{err}"
    );

    // With a project of that name, the stored name wins and there is no ambiguity.
    env.ok(&repo, &["rename", name]);
    let out = rename("Renamed");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let projects = env.json(&repo, &["projects"]);
    let names: Vec<&str> = projects
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["name"].as_str().unwrap())
        .collect();
    assert!(
        names.contains(&"Renamed") && names.contains(&"Inbox"),
        "{names:?}"
    );
}

/// Runs `nudo` with the client in time zone `tz`; returns stdout.
fn ok_in_tz(env: &Env, tz: &str, dir: &Path, args: &[&str]) -> String {
    let out = env.cmd(dir, args).env("TZ", tz).output().unwrap();
    assert!(
        out.status.success(),
        "nudo {args:?} failed:\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

/// A Tuesday: the standup of a fixed day does not depend on the weekday the tests run on
/// (a Monday shows Friday and the weekend).
const TUESDAY: &str = "2026-11-10";

#[cfg(unix)]
fn standup_in_tz(env: &Env, tz: &str, dir: &Path) -> Value {
    let args = ["standup", "--date", TUESDAY, "--json"];
    serde_json::from_str(&ok_in_tz(env, tz, dir, &args)).unwrap()
}

/// Adds a task in the client's time zone `tz`, with `extra` arguments; returns its short id.
fn add_in_tz(env: &Env, tz: &str, dir: &Path, title: &str, extra: &[&str]) -> String {
    let mut args = vec!["add", title, "--json"];
    args.extend_from_slice(extra);
    short(&serde_json::from_str(&ok_in_tz(env, tz, dir, &args)).unwrap())
}

fn done_at_in_tz(env: &Env, tz: &str, dir: &Path, title: &str, at: &str) {
    let id = add_in_tz(env, tz, dir, title, &[]);
    ok_in_tz(env, tz, dir, &["done", &id, "--at", at]);
}

#[test]
// Unix only: the test sets the time zone with `TZ`, which Windows does not read.
#[cfg(unix)]
fn standup_splits_tasks_by_the_client_s_dates_east_of_utc() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    // UTC+14: the local date is ahead of the UTC date for most of the day.
    let tz = "Etc/GMT-14";
    let today: chrono::NaiveDate = TUESDAY.parse().unwrap();
    let day = |offset: i64| (today + chrono::Duration::days(offset)).to_string();

    done_at_in_tz(
        &env,
        tz,
        &repo,
        "too old",
        &format!("{}T23:59:59+14:00", day(-2)),
    );
    done_at_in_tz(
        &env,
        tz,
        &repo,
        "early yesterday",
        &format!("{}T00:00:00+14:00", day(-1)),
    );
    done_at_in_tz(
        &env,
        tz,
        &repo,
        "late yesterday",
        &format!("{}T23:59:59+14:00", day(-1)),
    );
    done_at_in_tz(
        &env,
        tz,
        &repo,
        "first today",
        &format!("{}T00:00:00+14:00", day(0)),
    );
    for (title, offset) in [
        ("overdue", -1),
        ("due today", 0),
        ("due tomorrow", 1),
        ("later", 2),
    ] {
        add_in_tz(&env, tz, &repo, title, &["--due", &day(offset)]);
    }
    add_in_tz(&env, tz, &repo, "no date", &[]);

    let s = standup_in_tz(&env, tz, &repo);
    assert_eq!(s["yesterday"]["date"], day(-1));
    assert_eq!(s["today"]["date"], day(0));
    assert_eq!(s["tomorrow"]["date"], day(1));
    assert_eq!(
        titles(&s["yesterday"]["completed"]),
        ["early yesterday", "late yesterday"]
    );
    assert_eq!(titles(&s["today"]["completed"]), ["first today"]);
    assert_eq!(titles(&s["today"]["overdue"]), ["overdue"]);
    assert_eq!(titles(&s["today"]["due"]), ["due today"]);
    assert_eq!(titles(&s["tomorrow"]["due"]), ["due tomorrow"]);

    let text = ok_in_tz(&env, tz, &repo, &["standup", "--date", TUESDAY]);
    assert!(
        text.starts_with(&format!("Yesterday {}\n", day(-1))),
        "{text}"
    );
    assert!(text.contains(&format!("\n\nToday {}\n", day(0))), "{text}");
    assert!(
        text.contains(&format!("\n\nTomorrow {}\n", day(1))),
        "{text}"
    );
    assert!(text.contains("[foo] [overdue] ○ "), "{text}");
    assert!(
        !text.contains("later") && !text.contains("too old"),
        "{text}"
    );
}

#[test]
fn standup_on_a_monday_shows_friday_and_the_weekend() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let tz = "Etc/GMT-2";
    // 2026-11-09 is a Monday.
    for (title, at) in [
        ("thursday", "2026-11-05T12:00:00+02:00"),
        ("friday", "2026-11-06T12:00:00+02:00"),
        ("saturday", "2026-11-07T09:00:00+02:00"),
        ("sunday", "2026-11-08T23:59:59+02:00"),
        ("monday", "2026-11-09T07:00:00+02:00"),
    ] {
        done_at_in_tz(&env, tz, &repo, title, at);
    }
    let run = |args: &[&str]| ok_in_tz(&env, tz, &repo, args);

    let s: Value =
        serde_json::from_str(&run(&["standup", "--date", "2026-11-09", "--json"])).unwrap();
    assert_eq!(s["yesterday"]["date"], "2026-11-06");
    assert_eq!(titles(&s["yesterday"]["completed"]), ["friday"]);
    assert_eq!(s["weekend"]["from"], "2026-11-07");
    assert_eq!(s["weekend"]["to"], "2026-11-08");
    assert_eq!(titles(&s["weekend"]["completed"]), ["saturday", "sunday"]);
    assert_eq!(titles(&s["today"]["completed"]), ["monday"]);
    assert_eq!(s["tomorrow"]["date"], "2026-11-10");

    let text = run(&["standup", "--date", "2026-11-09"]);
    assert!(text.starts_with("Friday 2026-11-06\n"), "{text}");
    assert!(
        text.contains("\n\nWeekend 2026-11-07 – 2026-11-08\n"),
        "{text}"
    );
    assert!(text.contains("\n\nToday 2026-11-09\n"), "{text}");
    assert!(text.contains("\n\nTomorrow 2026-11-10"), "{text}");

    // Any other day keeps its layout: no weekend key at all.
    let tuesday: Value =
        serde_json::from_str(&run(&["standup", "--date", "2026-11-10", "--json"])).unwrap();
    assert!(tuesday.get("weekend").is_none(), "{tuesday}");
    assert_eq!(tuesday["yesterday"]["date"], "2026-11-09");
    assert_eq!(titles(&tuesday["yesterday"]["completed"]), ["monday"]);

    let err = env.fails(&repo, &["standup", "--date", "nope"]);
    assert!(err.contains("nope"), "{err}");
}

#[test]
fn standup_date_accepts_a_negative_relative_date_without_an_equals_sign() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let tz = "Etc/UTC";
    let expected = (chrono::Utc::now().date_naive() - chrono::Duration::days(1)).to_string();
    let s: Value = serde_json::from_str(&ok_in_tz(
        &env,
        tz,
        &repo,
        &["standup", "--date", "-1", "--json"],
    ))
    .unwrap();
    assert_eq!(s["today"]["date"], expected);
}

#[test]
// Unix only: the test sets the time zone with `TZ`, which Windows does not read.
#[cfg(unix)]
fn standup_splits_tasks_by_the_client_s_dates_west_of_utc() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    // UTC−12: the local date is behind the UTC date for most of the day.
    let tz = "Etc/GMT+12";
    let today: chrono::NaiveDate = TUESDAY.parse().unwrap();
    let day = |offset: i64| (today + chrono::Duration::days(offset)).to_string();

    done_at_in_tz(
        &env,
        tz,
        &repo,
        "late yesterday",
        &format!("{}T23:59:59-12:00", day(-1)),
    );
    done_at_in_tz(
        &env,
        tz,
        &repo,
        "first today",
        &format!("{}T00:00:00-12:00", day(0)),
    );
    add_in_tz(&env, tz, &repo, "due tomorrow", &["--due", &day(1)]);

    let s = standup_in_tz(&env, tz, &repo);
    assert_eq!(s["today"]["date"], day(0));
    assert_eq!(titles(&s["yesterday"]["completed"]), ["late yesterday"]);
    assert_eq!(titles(&s["today"]["completed"]), ["first today"]);
    assert_eq!(titles(&s["tomorrow"]["due"]), ["due tomorrow"]);
}

#[test]
fn standup_limits_to_the_projects_given() {
    let env = Env::new();
    let api = env.repo("api", "https://forgejo.example.com/xleon/api.git");
    let web = env.repo("web", "https://forgejo.example.com/xleon/web.git");
    env.ok(&api, &["add", "fix api", "--due", "today"]);
    env.ok(&web, &["add", "fix web", "--due", "today"]);
    let parent = short(&env.json(&web, &["add", "release"]));
    env.ok(
        &web,
        &[
            "add",
            "write changelog",
            "--parent",
            &parent,
            "--due",
            "today",
        ],
    );
    let elsewhere = env.path("elsewhere");

    let all = env.ok(&elsewhere, &["standup"]);
    assert!(all.contains("[api] ○ "), "{all}");
    assert!(all.contains("[web] ○ "), "{all}");
    assert!(all.contains("release › write changelog | today"), "{all}");

    let one = env.json(&elsewhere, &["standup", "API"]);
    assert_eq!(titles(&one["today"]["due"]), ["fix api"]);
    let text = env.ok(&elsewhere, &["standup", "api"]);
    assert!(text.contains("\n○ ") && !text.contains("[api]"), "{text}");
    assert!(!text.contains("fix web"), "{text}");

    let both = env.ok(&elsewhere, &["standup", "api", "web"]);
    assert!(
        both.contains("[api] ○ ") && both.contains("[web] ○ "),
        "{both}"
    );

    let projects = env.json(&elsewhere, &["projects"]);
    let web_id = projects
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["name"] == "web")
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string();
    let by_id = env.json(&elsewhere, &["standup", &web_id]);
    assert_eq!(
        titles(&by_id["today"]["due"]),
        ["fix web", "write changelog"]
    );

    let err = env.fails(&elsewhere, &["standup", "nope"]);
    assert!(err.contains("nope"), "{err}");
    let out = env.run(&elsewhere, &["standup", "nope", "--json"]);
    let failure: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(failure["code"], "not_found");
}

#[test]
fn standup_translates_its_text_but_not_its_json() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    env.ok(&repo, &["add", "late", "--due", "2026-11-09"]);

    let text = stdout_in(&env, "es", &repo, &["standup", "--date", TUESDAY]);
    assert!(text.starts_with("Ayer "), "{text}");
    assert!(
        text.contains("\n\nHoy ") && text.contains("\n\nMañana "),
        "{text}"
    );
    assert!(text.contains("[vencida] ○ "), "{text}");

    let json: Value = serde_json::from_str(&stdout_in(
        &env,
        "es",
        &repo,
        &["standup", "--date", TUESDAY, "--json"],
    ))
    .unwrap();
    assert_eq!(titles(&json["today"]["overdue"]), ["late"]);
    assert_eq!(json["yesterday"]["completed"], serde_json::json!([]));
}

// ---- Control characters ----

#[test]
fn control_characters_are_refused_with_their_own_code() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let id = short(&env.json(&repo, &["add", "fine"]));

    let hostile = "a\u{1b}[2Jb";
    let cases: [(&[&str], &str); 5] = [
        (&["add", hostile], "a task title"),
        (&["comment", "add", &id, hostile], "a comment"),
        (&["edit", &id, "--title", hostile], "a task title"),
        (
            &["add", "ok", "--notes", "x\u{1b}]0;pwned\u{7}"],
            "task notes",
        ),
        (&["rename", hostile], "a project name"),
    ];
    for (args, field) in cases {
        let out = env.run(&repo, &[args, &["--json"]].concat());
        assert!(!out.status.success(), "{args:?}");
        let err: Value = serde_json::from_slice(&out.stderr).unwrap();
        assert_eq!(err["code"], "control_character", "{args:?}");

        let shown = format!("{field} can't contain control characters");
        let stderr = env.fails(&repo, args);
        assert!(stderr.contains(&shown), "{args:?}: {stderr}");
        assert!(stderr.contains("(found U+001B)"), "{args:?}: {stderr}");
        assert!(!stderr.contains('\u{1b}'), "{args:?}: {stderr:?}");
    }
    assert_eq!(titles(&env.json(&repo, &["ls"])), ["fine"]);

    // A directory with control characters in its name cannot become a project. Unix
    // only: Windows does not allow such a name, so there is no directory to try.
    #[cfg(unix)]
    {
        let dir = env.path("no\u{1b}[2Jtes");
        let out = env.run(&dir, &["init", "--json"]);
        let err: Value = serde_json::from_slice(&out.stderr).unwrap();
        assert_eq!(err["code"], "control_character");
        let stderr = env.fails(&dir, &["init"]);
        assert!(stderr.contains("a project name can't"), "{stderr}");
        assert!(!stderr.contains('\u{1b}'), "{stderr:?}");
    }

    let spanish = run_in(&env, "es", &repo, &["add", hostile]);
    let stderr = String::from_utf8(spanish.stderr).unwrap();
    assert!(
        stderr.contains("no puede contener caracteres de control (se encontró U+001B)"),
        "{stderr}"
    );
}

/// No byte of `text` starts an escape sequence or rings the bell.
#[track_caller]
fn assert_no_control_bytes(text: &str, what: &str) {
    assert!(
        !text.contains(['\u{1b}', '\u{7}', '\u{9b}']),
        "{what}: {text:?}"
    );
}

#[test]
fn text_stored_before_the_rule_prints_escaped_and_can_still_be_edited() {
    let env = Env::with_db();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let id = short(&env.json(&repo, &["add", "placeholder"]));
    // As an older nudod could have stored them.
    let title = "x\u{1b}]0;pwned\u{7}y\u{1b}[2Jz\u{1b}[31mfake";
    let notes = "notes \u{1b}[2J here\n\tindented";
    env.sql("UPDATE tasks SET title = ?1, notes_md = ?2", [title, notes]);
    env.sql(
        "UPDATE projects SET name = ?1 WHERE key <> 'inbox'",
        ["fo\u{1b}[31mo"],
    );

    let escaped = "x\\u{1b}]0;pwned\\u{7}y\\u{1b}[2Jz\\u{1b}[31mfake";
    let name = "fo\\u{1b}[31mo";
    let cases: [&[&str]; 5] = [
        &["ls"],
        &["ls", "--all"],
        &["search", "pwned"],
        &["search", "--here", "pwned"],
        &["show", &id],
    ];
    for args in cases {
        let out = env.ok(&repo, args);
        assert!(out.contains(escaped), "{args:?}: {out}");
        assert!(out.contains(name), "{args:?}: {out}");
        assert_no_control_bytes(&out, &format!("{args:?}"));
    }
    let show = env.ok(&repo, &["show", &id]);
    assert!(
        show.ends_with("\nnotes \\u{1b}[2J here\n\tindented\n"),
        "{show}"
    );
    let snippet = env.ok(&repo, &["search", "here"]);
    assert!(snippet.contains("notes \\u{1b}[2J here"), "{snippet}");
    assert_no_control_bytes(&snippet, "search here");
    let projects = env.ok(&repo, &["projects"]);
    assert!(projects.contains(name), "{projects}");
    assert_no_control_bytes(&projects, "projects");

    // Editing another field does not trip over the old text, and --json keeps it as stored.
    let edited = env.ok(&repo, &["edit", &id, "--due", "tomorrow"]);
    assert!(edited.contains(escaped), "{edited}");
    assert_no_control_bytes(&edited, "edit");
    let tasks = env.json(&repo, &["ls"]);
    assert_eq!(titles(&tasks), [title]);
    assert_eq!(tasks[0]["notes_md"], notes);

    let deleted = env.ok(&repo, &["rm", &id]);
    assert!(deleted.contains(escaped), "{deleted}");
    assert_no_control_bytes(&deleted, "rm");
}

/// Runs `args` with a config file whose `themes` folder holds `files` (name, text).
fn theme_cmd(env: &Env, files: &[(&str, &str)], args: &[&str]) -> std::process::Output {
    let themes = env.tmp.path().join("conf").join("themes");
    std::fs::create_dir_all(&themes).unwrap();
    for (name, text) in files {
        std::fs::write(themes.join(format!("{name}.toml")), text).unwrap();
    }
    env.cmd(env.tmp.path(), args)
        .env("NUDO_CONFIG", env.tmp.path().join("conf/config.toml"))
        .env("NUDO_LANG", "en")
        .output()
        .unwrap()
}

#[test]
fn theme_list_shows_the_embedded_and_the_user_themes() {
    let env = Env::new();
    let files = [("mine", ""), ("mono", "")];
    let out = theme_cmd(&env, &files, &["theme", "list"]);
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap();
    let themes = env.tmp.path().join("conf").join("themes");
    let lines: Vec<&str> = text.lines().collect();
    // `default` and `mono`, the catalog's twenty and the user's two.
    assert_eq!(lines.len(), 22 + 1);
    for expected in [
        "default (embedded)".to_string(),
        "dracula (embedded)".to_string(),
        "tokyonight-day (embedded)".to_string(),
        format!("mine ({})", themes.join("mine.toml").display()),
        format!(
            "mono ({}, replaces the embedded one)",
            themes.join("mono.toml").display()
        ),
    ] {
        assert!(lines.contains(&expected.as_str()), "{expected}: {text}");
    }
    assert_eq!(lines[0], "catppuccin-frappe (embedded)");

    let out = theme_cmd(&env, &files, &["--json", "theme", "list"]);
    let json: Value = serde_json::from_slice(&out.stdout).unwrap();
    let named = |name: &str| json.as_array().unwrap().iter().find(|e| e["name"] == name);
    let default = named("default").unwrap();
    assert_eq!(default["source"], "embedded");
    assert_eq!(default["path"], Value::Null);
    assert_eq!(named("nord").unwrap()["source"], "embedded");
    assert_eq!(named("mine").unwrap()["source"], "user");
    assert_eq!(named("mine").unwrap()["replaces_embedded"], false);
    assert_eq!(named("mono").unwrap()["replaces_embedded"], true);
}

#[test]
fn theme_check_accepts_a_theme_that_loads_and_names_the_fault_of_one_that_does_not() {
    let env = Env::new();
    let good = env.tmp.path().join("good.toml");
    std::fs::write(&good, "extends = \"mono\"\n[palette]\naccent = \"red\"\n").unwrap();
    let bad = env.tmp.path().join("bad.toml");
    std::fs::write(&bad, "extends = \"default\"\n[palette]\nacent = \"red\"\n").unwrap();
    let looped = env.tmp.path().join("conf/themes/loop.toml");

    let out = theme_cmd(&env, &[], &["theme", "check", good.to_str().unwrap()]);
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap();
    assert_eq!(text, format!("{}: the theme is valid\n", good.display()));
    let args = ["--json", "theme", "check", good.to_str().unwrap()];
    let json: Value = serde_json::from_slice(&theme_cmd(&env, &[], &args).stdout).unwrap();
    assert_eq!(json["valid"], true);
    assert_eq!(json["path"], good.to_str().unwrap());

    let out = theme_cmd(&env, &[], &["theme", "check", bad.to_str().unwrap()]);
    assert!(!out.status.success());
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(stderr.contains(bad.to_str().unwrap()), "{stderr}");
    assert!(stderr.contains("acent"), "{stderr}");

    // The parents of a file are found in the themes folder, loops included.
    let files = [("loop", "extends = \"loop\"\n")];
    let args = ["--json", "theme", "check", looped.to_str().unwrap()];
    let out = theme_cmd(&env, &files, &args);
    assert!(!out.status.success());
    let err: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(err["code"], "config");
    let message = err["error"].as_str().unwrap();
    assert!(message.contains("loop → loop"), "{message}");

    let missing = env.tmp.path().join("missing.toml");
    let out = theme_cmd(&env, &[], &["theme", "check", missing.to_str().unwrap()]);
    assert!(!out.status.success());
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(stderr.contains("the file does not exist"), "{stderr}");
}

#[test]
fn theme_show_tells_the_background_of_a_theme() {
    let env = Env::new();
    let show = |files: &[(&str, &str)], args: &[&str]| {
        let mut all = vec!["--json", "theme", "show"];
        all.extend_from_slice(args);
        theme_cmd(&env, files, &all)
    };

    let out = show(&[], &["catppuccin-frappe"]);
    assert!(out.status.success());
    let json: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["name"], "catppuccin-frappe");
    assert_eq!(json["source"], "embedded");
    assert_eq!(json["path"], Value::Null);
    assert_eq!(json["background"], "303446");
    assert_eq!(json["light"], false);

    // A theme without `[background]` is not an error.
    let out = show(&[], &["mono"]);
    assert!(out.status.success());
    let json: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["background"], Value::Null);
    assert_eq!(json["light"], Value::Null);

    // A user theme in place of an embedded one says where it is.
    let mine = "extends = \"mono\"\n[background]\ncolor = \"#fafafa\"\n";
    let out = show(&[("mono", mine)], &["mono"]);
    let json: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["source"], "user");
    let path = env.tmp.path().join("conf").join("themes").join("mono.toml");
    assert_eq!(json["path"], path.to_str().unwrap());
    assert_eq!(json["background"], "fafafa");
    assert_eq!(json["light"], true);

    // With no name, the TUI's theme.
    let mut cmd = env.cmd(env.tmp.path(), &["--json", "theme", "show"]);
    let out = cmd
        .env("NUDO_CONFIG", env.tmp.path().join("conf/config.toml"))
        .env("NUDO_TUI_THEME", "dracula")
        .output()
        .unwrap();
    let json: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["name"], "dracula");
    assert_eq!(json["background"], "282a36");

    let out = show(&[], &["nope"]);
    assert!(!out.status.success());
    let err: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(err["code"], "config");
}

#[test]
fn theme_show_text_says_the_background_and_its_mode() {
    let env = Env::new();
    let out = theme_cmd(&env, &[], &["theme", "show", "catppuccin-frappe"]);
    let text = String::from_utf8(out.stdout).unwrap();
    assert_eq!(text, "catppuccin-frappe: background #303446 (dark)\n");
    let out = theme_cmd(&env, &[], &["theme", "show", "catppuccin-latte"]);
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.ends_with("(light)\n"), "{text}");
    let out = theme_cmd(&env, &[], &["theme", "show", "mono"]);
    let text = String::from_utf8(out.stdout).unwrap();
    assert_eq!(text, "mono: no background of its own\n");
}

/// Pretty, fields in declaration order: the devices, on a server that requires sessions.
fn devices_keep_their_layout() {
    #[derive(Serialize, Deserialize)]
    struct Outcome {
        revoked: String,
        id: Option<String>,
        device_name: Option<String>,
        current: bool,
    }
    let env = guarded();
    let dir = env.path("here");
    in_declaration_order::<Pairing>(&env.ok(&dir, &["device", "add", "tablet", "--json"]));
    pair_device(&env, "phone");
    in_declaration_order::<Vec<nudo_core::api::Device>>(&env.ok(&dir, &["device", "ls", "--json"]));
    let revoked = env.ok(&dir, &["device", "revoke", "phone", "--json"]);
    let phone_id = in_declaration_order::<Outcome>(&revoked).id.unwrap();
    let again = env.ok(&dir, &["device", "revoke", &phone_id, "--json"]);
    assert!(in_declaration_order::<Outcome>(&again).id.is_none());
}

/// What `nudo device add --json` prints.
#[derive(Serialize, Deserialize)]
struct Pairing {
    device_name: String,
    code: String,
    expires_at: String,
    link: String,
}

/// What `nudo login --json` prints.
#[derive(Serialize, Deserialize)]
struct LoggedIn {
    server: String,
    device: String,
}

/// A server that requires `NUDO_TOKEN`, which is this one.
fn guarded() -> Env {
    Env::with_token(Some("s3cret"))
}

/// Pairs a device called `name`, as `nudo login` will, and returns its token.
fn pair_device(env: &Env, name: &str) -> String {
    let agent = ureq::Agent::new_with_defaults();
    let call = |path: &str, bearer: Option<&str>, body: Value| -> Value {
        let mut request = agent
            .post(format!("{}{path}", env.server))
            .header(CLIENT_HEADER, "test");
        if let Some(token) = bearer {
            request = request.header("Authorization", format!("Bearer {token}"));
        }
        request
            .send_json(body)
            .unwrap()
            .body_mut()
            .read_json()
            .unwrap()
    };
    let created = call(
        "/devices/pairings",
        Some("s3cret"),
        json!({ "device_name": name }),
    );
    let paired = call("/pair", None, json!({ "code": created["code"] }));
    paired["token"].as_str().unwrap().to_string()
}

#[test]
fn device_ls_lists_the_devices_and_marks_this_one() {
    let env = guarded();
    let dir = env.path("here");
    pair_device(&env, "phone");

    let list = env.ok(&dir, &["device", "ls"]);
    let lines: Vec<&str> = list.lines().collect();
    assert_eq!(lines.len(), 2, "{list}");
    assert!(lines[0].contains("NUDO_TOKEN"), "{list}");
    assert!(lines[0].contains("this device"), "{list}");
    assert!(lines[0].contains("last used"), "ls itself used it: {list}");
    assert!(lines[1].contains("phone"), "{list}");
    assert!(lines[1].contains("never used"), "{list}");
    assert!(!lines[1].contains("this device"), "{list}");

    let json = env.ok(&dir, &["device", "ls", "--json"]);
    let devices = in_declaration_order::<Vec<nudo_core::api::Device>>(&json);
    assert_eq!(devices.len(), 2);
    assert!(devices[0].current && !devices[1].current);
    assert_eq!(devices[1].device_name, "phone");
}

#[test]
fn user_invite_makes_a_code_that_creates_the_user_and_ls_lists_them() {
    let env = guarded();
    let dir = env.path("here");

    let out = env.ok(&dir, &["user", "invite", "ana", "--json"]);
    let invitation: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(invitation["user_name"], "ana");
    let code = invitation["code"].as_str().unwrap().to_string();
    assert!(
        invitation["link"]
            .as_str()
            .unwrap()
            .starts_with("nudo://pair?"),
        "{out}"
    );
    assert!(invitation["expires_at"].is_string(), "{out}");
    let text = env.ok(&dir, &["user", "invite", "bob"]);
    assert!(text.contains("bob"), "{text}");
    assert!(text.contains("nudo login "), "{text}");

    // Nobody but the admin exists until a code is redeemed.
    let ls = env.ok(&dir, &["user", "ls"]);
    assert_eq!(ls.lines().count(), 1, "{ls}");
    assert!(ls.contains("admin"), "{ls}");

    let agent = ureq::Agent::new_with_defaults();
    let paired: Value = agent
        .post(format!("{}/pair", env.server))
        .header(CLIENT_HEADER, "test")
        .send_json(json!({ "code": code }))
        .unwrap()
        .body_mut()
        .read_json()
        .unwrap();
    assert_eq!(paired["device"], "ana");

    let ls = env.ok(&dir, &["user", "ls"]);
    let lines: Vec<&str> = ls.lines().collect();
    assert_eq!(lines.len(), 2, "{ls}");
    assert!(lines[0].contains("admin"), "{ls}");
    assert!(
        lines[1].contains("ana") && !lines[1].contains("admin"),
        "{ls}"
    );
    let json = env.ok(&dir, &["user", "ls", "--json"]);
    let users = in_declaration_order::<Vec<nudo_core::api::User>>(&json);
    assert_eq!(users.len(), 2);
    assert!(users[0].is_admin && !users[1].is_admin);

    // With two users, `device ls` says whose sessions it lists.
    let devices = env.ok(&dir, &["device", "ls"]);
    assert!(
        devices.lines().next().unwrap().contains("admin"),
        "{devices}"
    );
    let err = env.fails(&dir, &["user", "invite", "ANA"]);
    assert!(err.contains("already exists"), "{err}");
}

/// Creates the user `name` through an invitation, as `nudo login` will redeem it.
/// Answers the token of their first device.
fn add_user(env: &Env, dir: &std::path::Path, name: &str) -> String {
    let out = env.ok(dir, &["user", "invite", name, "--json"]);
    let invitation: Value = serde_json::from_str(&out).unwrap();
    ureq::Agent::new_with_defaults()
        .post(format!("{}/pair", env.server))
        .header(CLIENT_HEADER, "test")
        .send_json(json!({ "code": invitation["code"] }))
        .unwrap()
        .body_mut()
        .read_json::<Value>()
        .unwrap()["token"]
        .as_str()
        .unwrap()
        .to_string()
}

#[test]
fn user_rm_removes_a_user_by_name_or_id_and_refuses_the_admin() {
    let env = guarded();
    let dir = env.path("here");
    add_user(&env, &dir, "ana");
    add_user(&env, &dir, "bob");
    let ls = env.ok(&dir, &["user", "ls"]);
    assert_eq!(ls.lines().count(), 3, "{ls}");

    let text = env.ok(&dir, &["user", "rm", "ANA"]);
    assert!(text.contains("ana"), "{text}");
    let json = env.ok(&dir, &["user", "rm", "bob", "--json"]);
    assert_eq!(
        serde_json::from_str::<Value>(&json).unwrap()["user"]["name"],
        "bob"
    );
    let ls = env.ok(&dir, &["user", "ls"]);
    assert_eq!(ls.lines().count(), 1, "{ls}");

    let err = env.fails(&dir, &["user", "rm", "ana"]);
    assert!(err.contains("no user named"), "{err}");
    let err = env.fails(&dir, &["user", "rm", "admin"]);
    assert!(err.contains("themself"), "{err}");
    // The name is free again.
    env.ok(&dir, &["user", "invite", "ana"]);
}

/// Runs `nudo` as the user of `token`: whether it succeeded, and what it said.
fn as_user(env: &Env, dir: &std::path::Path, token: &str, args: &[&str]) -> (bool, String) {
    let out = env
        .cmd(dir, args)
        .env("NUDO_TOKEN", token)
        .output()
        .unwrap();
    let ok = out.status.success();
    let text = if ok { out.stdout } else { out.stderr };
    (ok, String::from_utf8(text).unwrap())
}

#[test]
fn an_invitation_is_listed_declined_and_accepted_by_name() {
    let env = guarded();
    let dir = env.path("here");
    env.ok(&dir, &["init"]);
    let token = add_user(&env, &dir, "ana");
    let as_ana = |args: &[&str]| as_user(&env, &dir, &token, args);
    env.ok(&dir, &["project", "share", "ana"]);

    let (_, listed) = as_ana(&["project", "invitations", "--json"]);
    let listed = in_declaration_order::<Vec<nudo_core::api::ProjectInvitation>>(&listed);
    let invitation = &listed[0];
    let (_, text) = as_ana(&["project", "invitations"]);
    assert!(text.contains(&invitation.keys[0]), "{text}");
    assert!(!as_ana(&["project", "accept", "nothing"]).0);
    assert!(as_ana(&["project", "decline", &invitation.name]).0);
    assert_eq!(
        as_ana(&["project", "invitations"]).1.trim(),
        "No invitations"
    );
    env.ok(&dir, &["project", "share", "ana"]);
    // With nobody to ask it shows the keys and accepts nothing.
    let (ok, refused) = as_ana(&["project", "accept", &invitation.name]);
    assert!(!ok && refused.contains(&invitation.keys[0]), "{refused}");
    assert!(refused.contains("--yes"), "{refused}");
    let name = invitation.name.to_uppercase();
    let (ok, joined) = as_ana(&["project", "accept", &name, "--yes"]);
    assert!(ok && joined.contains(&invitation.keys[0]), "{joined}");
}

#[test]
fn project_share_unshare_and_members() {
    let env = guarded();
    let dir = env.path("here");
    env.ok(&dir, &["init"]);
    let ana_token = add_user(&env, &dir, "ana");

    let members = env.ok(&dir, &["project", "members"]);
    assert_eq!(members.lines().count(), 1, "{members}");
    assert!(members.contains("owner"), "{members}");
    assert!(!env.ok(&dir, &["projects"]).contains("shared"));

    let shared = env.ok(&dir, &["project", "share", "ANA"]);
    assert!(
        shared.contains("ana") && shared.contains("editor"),
        "{shared}"
    );
    assert!(shared.contains("nudo project accept"), "{shared}");
    let again = env.ok(&dir, &["project", "share", "ana", "--role", "editor"]);
    assert!(again.contains("already invited"), "{again}");
    let members = env.ok(&dir, &["project", "members"]);
    assert!(
        members.lines().nth(1).unwrap().contains("invited"),
        "{members}"
    );
    assert!(!env.ok(&dir, &["projects"]).contains("shared"));

    let accepted = as_user(
        &env,
        &dir,
        &ana_token,
        &["project", "accept", "here", "--yes"],
    );
    assert!(accepted.0, "{}", accepted.1);
    let again = env.ok(&dir, &["project", "share", "ana"]);
    assert!(again.contains("already a member"), "{again}");

    let members = env.ok(&dir, &["project", "members"]);
    let lines: Vec<&str> = members.lines().collect();
    assert_eq!(lines.len(), 2, "{members}");
    assert!(
        lines[0].contains("owner") && lines[1].contains("ana"),
        "{members}"
    );
    assert!(lines[1].contains("editor"), "{members}");
    let json = env.ok(&dir, &["project", "members", "--json"]);
    let listed = in_declaration_order::<Vec<nudo_core::api::ProjectMember>>(&json);
    assert_eq!(listed.len(), 2);
    assert_eq!(listed[1].role, nudo_core::model::Role::Editor);
    assert!(env.ok(&dir, &["projects"]).contains("shared"));

    // A name that is no user, and the fragment of an ID that is.
    let err = env.fails(&dir, &["project", "share", "nobody"]);
    assert!(err.contains("no user named 'nobody'"), "{err}");
    let users = env.ok(&dir, &["user", "ls", "--json"]);
    let ana = in_declaration_order::<Vec<nudo_core::api::User>>(&users)[1]
        .id
        .to_string();
    let out = env.ok(
        &dir,
        &["project", "unshare", &ana[ana.len() - 8..], "--json"],
    );
    let removed: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(removed["user"]["name"], "ana");
    assert_eq!(env.ok(&dir, &["project", "members"]).lines().count(), 1);
    assert!(!env.ok(&dir, &["projects"]).contains("shared"));

    // The owner can't leave their own project.
    let admin = in_declaration_order::<Vec<nudo_core::api::User>>(&users)[0]
        .name
        .clone();
    let err = env.fails(&dir, &["project", "unshare", &admin]);
    assert!(err.contains("without deleting it"), "{err}");
}

#[test]
fn user_invite_needs_a_server_that_requires_sessions() {
    let env = Env::new();
    let dir = env.path("here");
    let err = env.fails(&dir, &["user", "invite", "ana"]);
    assert!(err.contains("requires no session"), "{err}");
}

#[test]
fn device_ls_needs_a_server_that_requires_sessions() {
    let env = Env::new();
    let dir = env.path("here");
    let err = env.fails(&dir, &["device", "ls"]);
    assert!(err.contains("requires no session"), "{err}");
    let out = env.run(&dir, &["device", "ls", "--json"]);
    let err: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(err["code"], "auth_disabled");
}

#[test]
fn device_revoke_takes_a_name_an_id_or_a_fragment() {
    let env = guarded();
    let dir = env.path("here");
    let phone = pair_device(&env, "phone");
    pair_device(&env, "tablet");
    pair_device(&env, "beef");
    let devices = env.json(&dir, &["device", "ls"]);
    let id_of = |name: &str| {
        let device = devices
            .as_array()
            .unwrap()
            .iter()
            .find(|d| d["device_name"] == name)
            .unwrap();
        device["id"].as_str().unwrap().to_string()
    };

    // By name.
    let out = env.ok(&dir, &["device", "revoke", "phone"]);
    assert!(out.starts_with("Revoked device phone ("), "{out}");
    assert!(!out.contains("nudod device add"), "{out}");
    let mut ls = env.cmd(&dir, &["--json", "ls", "--all"]);
    let refused = ls.env("NUDO_TOKEN", &phone).output().unwrap();
    let err: Value = serde_json::from_slice(&refused.stderr).unwrap();
    assert_eq!(err["code"], "session_revoked");

    // By the end of its id, and by the whole id.
    let tablet = id_of("tablet");
    env.ok(&dir, &["device", "revoke", &tablet[tablet.len() - 6..]]);
    // A name that looks like a fragment of an id is a name first.
    let out = env.json(&dir, &["device", "revoke", "beef"]);
    assert_eq!(out["device_name"], "beef");
    assert_eq!(out["id"], id_of("beef"));
    assert_eq!(out["current"], false);

    // Twice is not an error, and says only what the user typed.
    let out = env.json(&dir, &["device", "revoke", &id_of("phone")]);
    assert_eq!(out["id"], Value::Null);
    assert_eq!(out["revoked"], id_of("phone"));

    let left = env.json(&dir, &["device", "ls"]);
    assert_eq!(left.as_array().unwrap().len(), 1, "{left}");
}

#[test]
fn device_revoke_refuses_what_is_missing_or_ambiguous() {
    let env = guarded();
    let dir = env.path("here");
    pair_device(&env, "phone");
    pair_device(&env, "phone");

    let out = env.run(&dir, &["device", "revoke", "phone", "--json"]);
    assert!(!out.status.success());
    let err: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(err["code"], "ambiguous");
    assert!(err["error"].as_str().unwrap().contains("'phone'"), "{err}");
    let err = env.fails(&dir, &["device", "revoke", "phone"]);
    assert!(err.contains("revoke one by its ID"), "{err}");
    assert_eq!(err.matches("phone").count(), 3, "two candidates: {err}");

    let err = env.fails(&dir, &["device", "revoke", "ffffff"]);
    assert!(err.contains("not found"), "{err}");
    assert_eq!(
        env.json(&dir, &["device", "ls"]).as_array().unwrap().len(),
        3
    );
}

#[test]
fn revoking_this_device_says_how_to_get_back() {
    let env = guarded();
    let dir = env.path("here");
    let out = env.ok(&dir, &["device", "revoke", "NUDO_TOKEN"]);
    assert!(out.contains("Revoked device NUDO_TOKEN"), "{out}");
    assert!(out.contains("nudod device add"), "{out}");
    let err = env.fails(&dir, &["device", "ls"]);
    assert!(err.contains("session was revoked"), "{err}");
}

#[test]
fn a_due_date_may_carry_a_time() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let today = chrono::Local::now().date_naive();
    let tomorrow = (today + chrono::Days::new(1)).to_string();

    let task = env.json(&repo, &["add", "call", "--due", "tomorrow 10:00"]);
    assert_eq!(task["due_date"], tomorrow);
    assert_eq!(task["due_time"], "10:00:00");
    let id = short(&task);

    let line = env.ok(&repo, &["ls"]);
    assert!(line.contains("10:00"), "{line}");

    // A bare time is today.
    let edited = env.json(&repo, &["edit", &id, "--due", "9:15"]);
    assert_eq!(edited["due_date"], today.to_string());
    assert_eq!(edited["due_time"], "09:15:00");

    // `--due` writes the whole value: a day alone removes the time.
    let edited = env.json(&repo, &["edit", &id, "--due", "tomorrow 18:30"]);
    assert_eq!(edited["due_time"], "18:30:00");
    let edited = env.json(&repo, &["edit", &id, "--due", "tomorrow"]);
    assert_eq!(edited["due_date"], tomorrow);
    assert!(edited["due_time"].is_null());

    // `--no-due` removes both.
    env.json(&repo, &["edit", &id, "--due", "tomorrow 18:30"]);
    let edited = env.json(&repo, &["edit", &id, "--no-due"]);
    assert!(edited["due_date"].is_null());
    assert!(edited["due_time"].is_null());

    let err = env.fails(&repo, &["add", "bad", "--due", "tomorrow 25:00"]);
    assert_ne!(err, "");
}

/// `nudo <args>` as a machine that has never logged in: no `NUDO_SERVER` and no
/// `NUDO_TOKEN`, so that only what `nudo login` saved in `NUDO_CONFIG` tells where to go.
fn fresh_machine(env: &Env, dir: &Path, args: &[&str]) -> std::process::Command {
    let mut cmd = env.cmd(dir, args);
    cmd.env_remove("NUDO_SERVER").env_remove("NUDO_TOKEN");
    cmd
}

/// A code made by `nudo device add`, as the user would read it off the screen.
fn device_code(env: &Env, dir: &Path, name: &str) -> String {
    let added = env.json(dir, &["device", "add", name]);
    added["code"].as_str().unwrap().to_string()
}

#[test]
fn device_add_gives_a_code_and_the_link_that_carries_it() {
    use nudo_core::api::{PairLink, normalize_pairing_code};

    let env = guarded();
    let dir = env.path("here");
    let added = env.json(&dir, &["device", "add", " phone "]);
    assert_eq!(added["device_name"], "phone");
    let code = added["code"].as_str().unwrap();
    assert_eq!(code.len(), 9, "{code}");
    assert!(added["expires_at"].as_str().is_some(), "{added}");
    let link = PairLink::parse(added["link"].as_str().unwrap()).unwrap();
    assert_eq!(link.server, env.server);
    assert_eq!(link.code, normalize_pairing_code(code));

    // On loopback no other device can use the address, so there is no QR code.
    let text = env.ok(&dir, &["device", "add", "tablet"]);
    assert!(
        text.starts_with("Pairing code for tablet, valid once until "),
        "{text}"
    );
    assert!(
        text.contains(&format!("nudo login {} ", env.server)),
        "{text}"
    );
    assert!(text.contains("no other device can reach"), "{text}");
    assert!(!text.contains(['█', '▀', '▄']), "{text}");
}

#[test]
fn device_add_needs_a_server_that_requires_sessions() {
    let env = Env::new();
    let dir = env.path("here");
    let out = env.run(&dir, &["device", "add", "phone", "--json"]);
    assert!(!out.status.success());
    let err: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(err["code"], "auth_disabled");
}

#[test]
fn login_pairs_this_machine_and_a_code_works_once() {
    let env = guarded();
    let dir = env.path("here");
    let code = device_code(&env, &dir, "laptop");

    // A trailing slash is not part of the server.
    let url = format!("{}/", env.server);
    let out = fresh_machine(&env, &dir, &["login", &url, &code, "--json"])
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{stderr}");
    assert!(stderr.is_empty(), "{stderr}");
    let stdout = String::from_utf8(out.stdout).unwrap();
    let logged_in = in_declaration_order::<LoggedIn>(&stdout);
    assert_eq!(logged_in.server, env.server);
    assert_eq!(logged_in.device, "laptop");
    assert!(!stdout.contains("token"), "{stdout}");

    // The file has the server and a device token, and is private to the user.
    let config = env.tmp.path().join("no-config.toml");
    let saved = std::fs::read_to_string(&config).unwrap();
    assert!(
        saved.contains(&format!("server = \"{}\"", env.server)),
        "{saved}"
    );
    // The token is in the entry of its URL, and no loose `token` is written (ADR 0124).
    let file = nudo_core::config::parse(&saved).unwrap();
    assert!(file.token.is_none(), "{saved}");
    assert_eq!(file.remote.len(), 1, "{saved}");
    assert_eq!(file.remote[0].url, env.server);
    assert!(
        file.remote[0]
            .token
            .as_deref()
            .unwrap()
            .starts_with("nudo_"),
        "{saved}"
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&config).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
    }

    // With nothing but that file, nudo is this device.
    let listed = fresh_machine(&env, &dir, &["device", "ls", "--json"])
        .output()
        .unwrap();
    assert!(
        listed.status.success(),
        "{}",
        String::from_utf8_lossy(&listed.stderr)
    );
    let devices: Value = serde_json::from_slice(&listed.stdout).unwrap();
    let current = devices
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["current"] == true)
        .unwrap();
    assert_eq!(current["device_name"], "laptop");

    // Another login to the same server updates its entry instead of adding one.
    let code2 = device_code(&env, &dir, "desktop");
    let second = fresh_machine(&env, &dir, &["login", &env.server, &code2, "--json"])
        .output()
        .unwrap();
    assert!(second.status.success());
    let file = nudo_core::config::parse(&std::fs::read_to_string(&config).unwrap()).unwrap();
    assert_eq!(file.remote.len(), 1);
    assert!(file.token.is_none());

    // The same code a second time is refused.
    let again = fresh_machine(&env, &dir, &["login", &env.server, &code, "--json"])
        .output()
        .unwrap();
    assert!(!again.status.success());
    let err: Value = serde_json::from_slice(&again.stderr).unwrap();
    assert_eq!(err["code"], "invalid_code");
    let human = fresh_machine(&env, &dir, &["login", &env.server, &code])
        .output()
        .unwrap();
    let human = String::from_utf8(human.stderr).unwrap();
    assert!(human.contains("nudo device add"), "{human}");
}

#[test]
fn login_asks_for_the_code_on_standard_input() {
    use std::io::Write;
    use std::process::Stdio;

    let env = guarded();
    let dir = env.path("here");
    let code = device_code(&env, &dir, "laptop");
    let mut child = fresh_machine(&env, &dir, &["login", &env.server])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // Lowercase and with a space, as somebody may type it.
    let typed = format!("{}\n", code.to_lowercase().replace('-', " "));
    child
        .stdin
        .take()
        .unwrap()
        .write_all(typed.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{stderr}");
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert_eq!(stdout, format!("Logged in to {} as laptop\n", env.server));
    // Not a terminal: no prompt.
    assert!(stderr.is_empty(), "{stderr}");

    // Nothing to read is a usage error, not a request.
    let mut child = fresh_machine(&env, &dir, &["login", &env.server, "--json"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    drop(child.stdin.take());
    let out = child.wait_with_output().unwrap();
    assert!(!out.status.success());
    let err: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(err["code"], "usage");
}

#[test]
fn login_warns_about_what_the_environment_will_override() {
    let env = guarded();
    let dir = env.path("here");
    let code = device_code(&env, &dir, "laptop");
    // `Env::cmd` sets both variables, which is what this needs.
    let out = env.run(&dir, &["login", &env.server, &code]);
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(out.status.success(), "{stderr}");
    assert!(stderr.contains("warning: NUDO_SERVER is set"), "{stderr}");
    assert!(stderr.contains("warning: NUDO_TOKEN is set"), "{stderr}");
    // It was saved all the same.
    let saved = std::fs::read_to_string(env.tmp.path().join("no-config.toml")).unwrap();
    assert!(saved.contains("token = \"nudo_"), "{saved}");
}

#[test]
fn login_refuses_a_server_without_devices_before_spending_the_code() {
    use std::io::{BufRead, BufReader, Write};
    use std::sync::{Arc, Mutex};

    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let server = format!("http://{}", listener.local_addr().unwrap());
    let requests = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&requests);
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut first = String::new();
            reader.read_line(&mut first).unwrap();
            seen.lock().unwrap().push(first.trim().to_string());
            let body = r#"{"status":"ok","version":"0.0.1"}"#;
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
        }
    });
    let env = Env::new();
    let dir = env.path("here");
    let out = fresh_machine(&env, &dir, &["login", &server, "ABCD-EFGH", "--json"])
        .output()
        .unwrap();
    assert!(!out.status.success());
    let err: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(err["code"], "server_too_old");
    assert_eq!(*requests.lock().unwrap(), ["GET /health HTTP/1.1"]);
    assert!(!env.tmp.path().join("no-config.toml").exists());
}

#[test]
fn login_refuses_what_is_not_a_server_address() {
    let env = Env::new();
    let dir = env.path("here");
    for url in [
        "nudo.example",
        "ftp://nudo.example",
        "https://nudo.example/?x=1",
        "https://",
    ] {
        let out = fresh_machine(&env, &dir, &["login", url, "ABCD-EFGH", "--json"])
            .output()
            .unwrap();
        assert!(!out.status.success(), "{url}");
        let err: Value = serde_json::from_slice(&out.stderr).unwrap();
        assert_eq!(err["code"], "usage", "{url}");
    }
    assert!(!env.tmp.path().join("no-config.toml").exists());
}

#[cfg(unix)]
#[test]
fn login_that_cannot_save_says_so_and_leaves_no_file() {
    use std::os::unix::fs::PermissionsExt;

    let env = guarded();
    let dir = env.path("here");
    let code = device_code(&env, &dir, "laptop");
    // A folder nobody can write to, so the config file cannot be created.
    let locked = env.path("locked");
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o555)).unwrap();
    let config = locked.join("config.toml");
    let out = fresh_machine(&env, &dir, &["login", &env.server, &code])
        .env("NUDO_CONFIG", &config)
        .output()
        .unwrap();
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o755)).unwrap();
    // Running as root, a read-only folder is no obstacle.
    if out.status.success() {
        return;
    }
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(
        stderr.contains("the code is used up and nothing was saved"),
        "{stderr}"
    );
    assert!(!config.exists());
}

#[test]
fn dependencies_are_added_shown_filtered_and_removed() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let first = short(&env.json(&repo, &["add", "first"]));
    let second = short(&env.json(&repo, &["add", "second"]));

    let out = env.ok(&repo, &["dep", "add", &second, &first]);
    assert_eq!(
        out,
        format!("{second} second now depends on {first} first\n")
    );
    // Adding it again is not an error, and says so.
    let again = env.ok(&repo, &["dep", "add", &second, &first]);
    assert_eq!(
        again,
        format!("{second} second already depends on {first} first\n")
    );
    let updated = env.json(&repo, &["dep", "add", &second, &first]);
    assert_eq!(updated["created"], false);
    assert_eq!(updated["blocked"], true);
    assert_eq!(short(&updated["depends_on"][0]), first);

    let shown = env.ok(&repo, &["show", &second]);
    assert!(
        shown.contains(&format!("\n\nDepends on\n  ○ {first} first")),
        "{shown}"
    );
    let shown = env.ok(&repo, &["show", &first]);
    assert!(
        shown.contains(&format!("\n\nBlocks\n  ○ {second} second")),
        "{shown}"
    );
    assert!(env.ok(&repo, &["ls"]).contains("second (waiting)"));

    let free = env.json(&repo, &["ls", "--unblocked"]);
    let ids: Vec<String> = free.as_array().unwrap().iter().map(short).collect();
    assert_eq!(ids, std::slice::from_ref(&first));
    env.ok(&repo, &["done", &first]);
    let free = env.json(&repo, &["ls", "--unblocked"]);
    assert_eq!(short(&free[0]), second);
    assert_eq!(free[0]["blocked"], false);

    let removed = env.json(&repo, &["dep", "rm", &second, &first]);
    assert_eq!(removed["task"], updated["id"]);
    let added = env.json(&repo, &["dep", "add", &second, &first]);
    assert_eq!(added["created"], true);
    let out = env.ok(&repo, &["dep", "rm", &second, &first]);
    assert!(out.contains("no longer depends on"), "{out}");
    let stderr = env.fails(&repo, &["dep", "rm", &second, &first]);
    assert!(
        stderr.contains(&format!("task {second} does not depend on task {first}")),
        "{stderr}"
    );
    let stderr = env.fails(&repo, &["--json", "dep", "rm", &second, &first]);
    let err: Value = serde_json::from_str(&stderr).unwrap();
    assert_eq!(err["code"], "not_found");
}

#[test]
fn a_dependency_on_itself_or_in_a_cycle_is_refused() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let first = short(&env.json(&repo, &["add", "first"]));
    let second = short(&env.json(&repo, &["add", "second"]));
    env.ok(&repo, &["dep", "add", &second, &first]);

    let stderr = env.fails(&repo, &["dep", "add", &first, &first]);
    assert!(stderr.contains("cannot depend on itself"), "{stderr}");
    let stderr = env.fails(&repo, &["dep", "add", &first, &second]);
    assert!(stderr.contains("that would be a cycle"), "{stderr}");
    let stderr = env.fails(&repo, &["--json", "dep", "add", &first, &second]);
    let err: Value = serde_json::from_str(&stderr).unwrap();
    assert_eq!(err["code"], "dependency_cycle");
    let stderr = env.fails(&repo, &["ls", "--unblocked", "--done"]);
    assert!(stderr.contains("cannot be used with"), "{stderr}");
}

#[test]
fn a_short_id_fragment_names_the_minimum() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let first = short(&env.json(&repo, &["add", "first"]));

    let stderr = env.fails(&repo, &["dep", "add", &first, "d9"]);
    assert!(stderr.contains("'d9' is too short"), "{stderr}");
    assert!(stderr.contains("at least 4 characters"), "{stderr}");
    let stderr = env.fails(&repo, &["dep", "add", &first, "zz99"]);
    assert!(stderr.contains("invalid ID: 'zz99'"), "{stderr}");
    let stderr = env.fails(&repo, &["--json", "dep", "add", &first, "d9"]);
    let err: Value = serde_json::from_str(&stderr).unwrap();
    assert_eq!(err["code"], "invalid");
}

#[test]
fn dependencies_need_a_server_that_knows_them() {
    use std::io::{BufRead, BufReader, Write};
    use std::sync::{Arc, Mutex};

    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let server = format!("http://{}", listener.local_addr().unwrap());
    let requests = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&requests);
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut first = String::new();
            reader.read_line(&mut first).unwrap();
            seen.lock().unwrap().push(first.trim().to_string());
            let body = r#"{"status":"ok","version":"0.0.1","api_version":1}"#;
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
        }
    });
    let env = Env::new();
    let dir = env.path("here");
    for args in [
        &["dep", "add", "aaa", "bbb"][..],
        &["dep", "rm", "aaa", "bbb"],
        &["ls", "--all", "--unblocked"],
        &["edit", "aaa", "--append-notes", "x"],
        &["notes", "history", "aaa"],
        &["notes", "restore", "aaa", "1"],
        &[
            "edit",
            "aaa",
            "--notes",
            "x",
            "--if-unchanged",
            "0123456789abcdef",
        ],
        &["remote", "find", "https://github.com/acme/app/issues/1"],
        &[
            "remote",
            "add",
            "aaa",
            "https://github.com/acme/app/issues/1",
            "--name",
            "x",
        ],
    ] {
        let mut cmd = env.cmd(&dir, &[&["--json"], args].concat());
        let out = cmd.env("NUDO_SERVER", &server).output().unwrap();
        assert!(!out.status.success());
        let err: Value = serde_json::from_slice(&out.stderr).unwrap();
        assert_eq!(err["code"], "server_too_old", "{args:?}");
    }
    assert!(
        requests
            .lock()
            .unwrap()
            .iter()
            .all(|r| r == "GET /health HTTP/1.1")
    );
}

#[test]
fn reorder_places_a_subtask_before_and_after_a_sibling() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let parent = short(&env.json(&repo, &["add", "release"]));
    let a = short(&env.json(&repo, &["add", "a", "--parent", &parent]));
    let b = short(&env.json(&repo, &["add", "b", "--parent", &parent]));
    let c = short(&env.json(&repo, &["add", "c", "--parent", &parent]));
    let order = || {
        let shown = env.json(&repo, &["show", &parent]);
        titles(&shown["subtasks"])
            .into_iter()
            .map(str::to_string)
            .collect::<Vec<_>>()
    };
    assert_eq!(order(), ["a", "b", "c"]);

    let moved = env.json(&repo, &["reorder", &c, "--before", &a]);
    assert_eq!(moved["title"], "c");
    assert_eq!(order(), ["c", "a", "b"]);
    env.json(&repo, &["reorder", &c, "--after", &b]);
    assert_eq!(order(), ["a", "b", "c"]);
    let text = env.ok(&repo, &["reorder", &a, "--after", &b]);
    assert!(text.contains("after"), "{text}");
    assert_eq!(order(), ["b", "a", "c"]);
}

#[test]
fn reorder_refuses_the_task_itself_and_a_task_that_is_not_a_sibling() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let parent = short(&env.json(&repo, &["add", "release"]));
    let child = short(&env.json(&repo, &["add", "child", "--parent", &parent]));
    let other = short(&env.json(&repo, &["add", "other"]));

    let err = env.fails(&repo, &["reorder", &child, "--before", &child]);
    assert!(err.contains("cannot be placed next to itself"), "{err}");
    let out = env.run(&repo, &["reorder", &child, "--after", &other, "--json"]);
    let err: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(err["code"], "invalid");
    assert!(
        err["error"].as_str().unwrap().contains("not siblings"),
        "{err}"
    );
    let out = env.run(&repo, &["reorder", &child, "--after", &child, "--json"]);
    let err: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(err["code"], "invalid");
}

#[test]
fn reorder_needs_exactly_one_of_before_and_after() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let a = short(&env.json(&repo, &["add", "a"]));
    let b = short(&env.json(&repo, &["add", "b"]));

    let err = env.fails(&repo, &["reorder", &a]);
    assert!(err.contains("required"), "{err}");
    let err = env.fails(&repo, &["reorder", &a, "--before", &b, "--after", &b]);
    assert!(err.contains("cannot be used with"), "{err}");
}

#[test]
fn stages_are_set_changed_cleared_and_filtered() {
    let env = Env::with_db();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    env.ok(&repo, &["ls"]);
    env.give_factory_stages();

    let added = env.json(&repo, &["add", "first", "--stage", "on-review"]);
    assert_eq!(added["stage"], "on-review");
    env.ok(&repo, &["add", "second", "--stage", "needs-input"]);
    env.ok(&repo, &["add", "third"]);
    let id = short(&added);

    let text = env.ok(&repo, &["ls"]);
    assert!(text.contains("first (in review)"), "{text}");
    assert!(text.contains("second (needs input)"), "{text}");
    assert!(!text.contains("third ("), "{text}");
    assert_eq!(
        titles(&env.json(&repo, &["ls", "--stage", "on-review"])),
        ["first"]
    );
    assert_eq!(
        titles(&env.json(&repo, &["ls", "--all", "--stage", "needs-input"])),
        ["second"]
    );

    let opened = env.json(&repo, &["add", "fourth", "--stage", "open"]);
    assert_eq!(opened["stage"], "open");
    assert_eq!(
        titles(&env.json(&repo, &["ls", "--stage", "open"])),
        ["fourth"]
    );
    assert!(env.ok(&repo, &["ls"]).contains("fourth (open)"));
    env.ok(&repo, &["edit", &short(&opened), "--no-stage"]);

    let edited = env.json(&repo, &["edit", &id, "--stage", "in-progress"]);
    assert_eq!(edited["stage"], "in-progress");
    let shown = env.ok(&repo, &["show", &id]);
    assert!(shown.contains("stage    in progress"), "{shown}");
    assert_eq!(
        env.json(&repo, &["show", &id])["task"]["stage"],
        "in-progress"
    );

    let cleared = env.json(&repo, &["edit", &id, "--no-stage"]);
    assert_eq!(cleared["stage"], Value::Null);
    assert_eq!(
        env.json(&repo, &["ls", "--stage", "in-progress"]),
        json!([])
    );
    assert!(!env.ok(&repo, &["show", &id]).contains("stage"));
}

#[test]
fn stage_options_are_checked() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let id = short(&env.json(&repo, &["add", "task"]));

    let err = env.fails(
        &repo,
        &["edit", &id, "--stage", "in-progress", "--no-stage"],
    );
    assert!(err.contains("cannot be used with"), "{err}");
    let err = env.fails(&repo, &["add", "x", "--stage", "unknown"]);
    assert!(err.contains("invalid value"), "{err}");
    let err = env.fails(&repo, &["add", "x", "--stage", "Bad_Id"]);
    assert!(err.contains("invalid value"), "{err}");
    // A valid id the project does not have is the server's refusal, with advice.
    for other in ["blocked", "wip", "refinement", "ci", "preparing"] {
        let err = env.fails(&repo, &["edit", &id, "--stage", other]);
        assert!(
            err.contains("not a stage of this project"),
            "{other}: {err}"
        );
        assert!(err.contains("nudo stage ls"), "{other}: {err}");
        assert!(err.contains("nudo stage init"), "{other}: {err}");
        // Listing by a stage nobody has finds nothing.
        assert_eq!(env.json(&repo, &["ls", "--stage", other]), json!([]));
    }
}

#[test]
fn stages_need_a_server_that_knows_them() {
    use std::io::{BufRead, BufReader, Write};
    use std::sync::{Arc, Mutex};

    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let server = format!("http://{}", listener.local_addr().unwrap());
    let requests = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&requests);
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut first = String::new();
            reader.read_line(&mut first).unwrap();
            seen.lock().unwrap().push(first.trim().to_string());
            let body = r#"{"status":"ok","version":"0.0.1","api_version":4}"#;
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
        }
    });
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");

    for args in [
        ["--json", "add", "x", "--stage", "in-progress"].as_slice(),
        &["--json", "edit", "abcdef", "--stage", "in-progress"],
        &["--json", "edit", "abcdef", "--no-stage"],
        &["--json", "ls", "--stage", "in-progress"],
    ] {
        let out = env
            .cmd(&repo, args)
            .env("NUDO_SERVER", &server)
            .output()
            .unwrap();
        assert!(!out.status.success(), "{args:?}");
        let err: Value = serde_json::from_slice(&out.stderr).unwrap();
        assert_eq!(err["code"], "server_too_old", "{args:?}");
    }
    assert!(
        requests
            .lock()
            .unwrap()
            .iter()
            .all(|r| r == "GET /health HTTP/1.1")
    );
}

#[test]
// Unix only: it interrupts `nudo watch` with `kill -INT`, and Windows has no such signal.
#[cfg(unix)]
fn watch_comments_prints_a_line_for_each_new_comment_and_ends_with_success_on_ctrl_c() {
    use std::io::{BufRead, BufReader};
    use std::process::Stdio;
    use std::sync::mpsc;
    use std::time::{Duration, Instant};

    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let id = short(&env.json(&repo, &["add", "watched"]));
    let mut watch = env
        .cmd(
            &repo,
            &[
                "watch",
                "--comments",
                "--json",
                "--not-author",
                "skipped",
                "--task",
                &id,
            ],
        )
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let (tx, lines) = mpsc::channel();
    let stdout = watch.stdout.take().unwrap();
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if tx.send(line).is_err() {
                return;
            }
        }
    });

    // The stream may not be open yet: comment until a line comes. The comments of the
    // author that is not wanted come first, and must never show up.
    let deadline = Instant::now() + Duration::from_secs(20);
    let line = loop {
        env.ok(&repo, &["comment", "add", &id, "--author", "skipped", "no"]);
        env.ok(
            &repo,
            &["comment", "add", &id, "--author", "agent", "yes\nmore"],
        );
        match lines.recv_timeout(Duration::from_millis(300)) {
            Ok(line) => break line,
            Err(_) => assert!(Instant::now() < deadline, "no line from nudo watch"),
        }
    };
    let event: Value = serde_json::from_str(&line).unwrap();
    assert_eq!(event["type"], "comment_added", "{line}");
    assert_eq!(event["comment"]["author"], "agent", "{line}");
    assert_eq!(event["comment"]["body_md"], "yes\nmore", "{line}");

    let pid = watch.id().to_string();
    let killed = std::process::Command::new("kill")
        .args(["-INT", &pid])
        .status()
        .unwrap();
    assert!(killed.success());
    let status = watch.wait().unwrap();
    assert!(status.success(), "{status:?}");
}

#[test]
fn watch_of_a_task_takes_a_comment_five_levels_down() {
    use std::io::{BufRead, BufReader};
    use std::process::Stdio;
    use std::sync::mpsc;
    use std::time::{Duration, Instant};

    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let [a, _, _, _, e] = five_levels(&env, &repo);
    let outside = short(&env.json(&repo, &["add", "outside"]));
    let mut watch = env
        .cmd(&repo, &["watch", "--comments", "--json", "--task", &a])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let (tx, lines) = mpsc::channel();
    let stdout = watch.stdout.take().unwrap();
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if tx.send(line).is_err() {
                return;
            }
        }
    });

    // The stream may not be open yet: comment until a line comes.
    let deadline = Instant::now() + Duration::from_secs(20);
    let line = loop {
        env.ok(&repo, &["comment", "add", &outside, "--author", "x", "no"]);
        env.ok(&repo, &["comment", "add", &e, "--author", "x", "deep"]);
        match lines.recv_timeout(Duration::from_millis(300)) {
            Ok(line) => break line,
            Err(_) => assert!(Instant::now() < deadline, "no line from nudo watch"),
        }
    };
    watch.kill().unwrap();
    watch.wait().unwrap();
    let event: Value = serde_json::from_str(&line).unwrap();
    assert_eq!(event["comment"]["body_md"], "deep", "{line}");
}

#[test]
fn watch_comments_needs_a_server_that_announces_them() {
    use std::io::{BufRead, BufReader, Write};
    use std::sync::{Arc, Mutex};

    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let server = format!("http://{}", listener.local_addr().unwrap());
    let requests = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&requests);
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut first = String::new();
            reader.read_line(&mut first).unwrap();
            seen.lock().unwrap().push(first.trim().to_string());
            let body = r#"{"status":"ok","version":"0.0.1","api_version":8}"#;
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
        }
    });
    let env = Env::new();
    let dir = env.path("here");

    let out = env
        .cmd(&dir, &["--json", "watch", "--comments", "--all"])
        .env("NUDO_SERVER", &server)
        .output()
        .unwrap();

    assert_eq!(out.status.code(), Some(1));
    let err: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(err["code"], "server_too_old");
    let requests = requests.lock().unwrap();
    assert!(
        requests.iter().all(|r| r.contains("/health")),
        "{requests:?}"
    );
}

#[test]
fn a_mixed_stage_tone_needs_a_server_of_the_next_api_level() {
    use std::io::{BufRead, BufReader, Write};
    use std::sync::{Arc, Mutex};

    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let server = format!("http://{}", listener.local_addr().unwrap());
    let requests = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&requests);
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut first = String::new();
            reader.read_line(&mut first).unwrap();
            seen.lock().unwrap().push(first.trim().to_string());
            // The level of the stage tones, one below the mixed ones.
            let body = r#"{"status":"ok","version":"0.0.1","api_version":18}"#;
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
        }
    });
    let env = Env::new();
    let dir = env.path("here");

    let out = env
        .cmd(&dir, &["--json", "stage", "add", "qa", "--tone", "orange"])
        .env("NUDO_SERVER", &server)
        .output()
        .unwrap();

    assert_eq!(out.status.code(), Some(1));
    let err: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(err["code"], "server_too_old");
    let requests = requests.lock().unwrap();
    assert!(
        requests.iter().all(|r| r.contains("/health")),
        "{requests:?}"
    );
}

#[test]
fn watch_fails_when_it_cannot_connect_and_refuses_flags_that_do_not_go_together() {
    let env = Env::new();
    let dir = env.path("here");
    let closed = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let server = format!("http://{}", closed.local_addr().unwrap());
    drop(closed);
    let out = env
        .cmd(&dir, &["--json", "watch", "--all"])
        .env("NUDO_SERVER", &server)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let err: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(err["code"], "transport");

    let usage = env.cmd(&dir, &["watch", "--author", "x"]).output().unwrap();
    assert_eq!(usage.status.code(), Some(2));
    let both = env
        .cmd(&dir, &["watch", "--all", "--project", "p"])
        .output()
        .unwrap();
    assert_eq!(both.status.code(), Some(2));
}

fn stage_ids(stages: &Value) -> Vec<&str> {
    stages
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["id"].as_str().unwrap())
        .collect()
}

#[test]
fn stage_init_sets_up_the_template_once_and_keeps_edited_mandatory_stages() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    env.ok(&repo, &["add", "task"]);

    let listed = env.json(&repo, &["stage", "ls"]);
    assert_eq!(stage_ids(&listed), ["open", "needs-input"]);
    assert_eq!(listed[0]["color"], "5fafff");
    assert_eq!(listed[0]["tone"], "blue");
    assert_eq!(listed[1]["tone"], "danger");
    let text = env.ok(&repo, &["stage", "ls"]);
    assert!(
        text.contains("needs-input") && text.contains("danger"),
        "{text}"
    );

    env.ok(
        &repo,
        &[
            "stage", "edit", "open", "--name", "Backlog", "--color", "#ABCDEF",
        ],
    );
    let init = env.json(&repo, &["stage", "init"]);
    assert_eq!(init["created"], true);
    assert_eq!(
        stage_ids(&init["stages"]),
        [
            "open",
            "needs-input",
            "planning",
            "ready",
            "in-progress",
            "on-review"
        ]
    );
    assert_eq!(init["stages"][0]["name"], "Backlog");
    assert_eq!(init["stages"][0]["color"], "abcdef");
    assert_eq!(init["stages"][4]["blink"], true);

    let again = env.json(&repo, &["stage", "init"]);
    assert_eq!(again["created"], false);
    assert_eq!(again["stages"], init["stages"]);
    let text = env.ok(&repo, &["stage", "init"]);
    assert!(text.contains("already has stages"), "{text}");
    assert_eq!(env.json(&repo, &["stage", "ls"]), init["stages"]);
}

#[test]
fn stages_are_added_and_edited() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");

    // A project without a factory is configured by its first stage, which takes the next
    // tone of the palette.
    let added = env.json(&repo, &["stage", "add", "qa"]);
    assert_eq!(stage_ids(&added), ["open", "needs-input", "qa"]);
    assert_eq!(added[2]["tone"], "green");
    assert_eq!(added[2]["color"], "00d75f");
    assert_eq!(added[2]["color_light"], "00af00");
    let added = env.json(
        &repo,
        &[
            "stage",
            "add",
            "review",
            "--name",
            "In review",
            "--color",
            "AABBCC",
            "--blink",
            "--after",
            "open",
        ],
    );
    assert_eq!(stage_ids(&added), ["open", "review", "needs-input", "qa"]);
    assert_eq!(added[1]["color"], "aabbcc");
    assert_eq!(added[1]["color_light"], Value::Null);
    assert_eq!(added[1]["blink"], true);
    let err = env.fails(&repo, &["stage", "add", "qa"]);
    assert!(err.contains("already has a stage 'qa'"), "{err}");
    let err = env.fails(&repo, &["stage", "add", "late", "--before", "nope"]);
    assert!(err.contains("not a stage of this project"), "{err}");
    let err = env.fails(&repo, &["stage", "add", "Bad Id"]);
    assert!(err.contains("invalid value"), "{err}");

    // The name shows in the listings; a mandatory stage can be renamed and a name removed.
    env.ok(&repo, &["add", "check it", "--stage", "review"]);
    let text = env.ok(&repo, &["ls"]);
    assert!(text.contains("check it (In review)"), "{text}");
    env.ok(
        &repo,
        &["stage", "edit", "needs-input", "--name", "Waiting"],
    );
    env.ok(&repo, &["add", "asked", "--stage", "needs-input"]);
    assert!(env.ok(&repo, &["ls"]).contains("asked (Waiting)"));
    let edited = env.json(
        &repo,
        &[
            "stage",
            "edit",
            "review",
            "--no-name",
            "--color-light",
            "112233",
            "--no-blink",
        ],
    );
    assert_eq!(edited[1]["name"], Value::Null);
    assert_eq!(edited[1]["color_light"], "112233");
    assert_eq!(edited[1]["blink"], false);
    let edited = env.json(&repo, &["stage", "edit", "review", "--no-color-light"]);
    assert_eq!(edited[1]["color_light"], Value::Null);
    let err = env.fails(&repo, &["stage", "edit", "review"]);
    assert!(err.contains("nothing to change"), "{err}");
    let err = env.fails(&repo, &["stage", "edit", "nope", "--blink"]);
    assert!(err.contains("not a stage of this project"), "{err}");
}

#[test]
fn stage_add_with_tone() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    // A role: the server stores the pair of its ANSI equivalent as the fallback.
    let added = env.json(&repo, &["stage", "add", "qa", "--tone", "accent"]);
    assert_eq!(added[2]["tone"], "accent");
    assert_eq!(added[2]["color"], "5fffff");
    assert_eq!(added[2]["color_light"], "008787");
    let added = env.json(&repo, &["stage", "add", "late", "--tone", "bright-blue"]);
    assert_eq!(added[3]["tone"], "bright-blue");
    assert_eq!(added[3]["color"], "87afff");
    let added = env.json(&repo, &["stage", "add", "mid", "--tone", "orange"]);
    assert_eq!(added[4]["tone"], "orange");
    assert_eq!(added[4]["color"], "ffaf5f");
    assert_eq!(added[4]["color_light"], "af5f00");
    let edited = env.json(&repo, &["stage", "edit", "late", "--tone", "danger"]);
    assert_eq!(edited[3]["tone"], "danger");
    assert_eq!(edited[3]["color"], "ff8787");
    let text = env.ok(&repo, &["stage", "ls"]);
    assert!(text.contains("accent") && text.contains("danger"), "{text}");
    let err = env.fails(&repo, &["stage", "add", "x", "--tone", "purple"]);
    assert!(err.contains("invalid stage tone"), "{err}");
    let err = env.fails(
        &repo,
        &["stage", "add", "x", "--tone", "red", "--color", "112233"],
    );
    assert!(err.contains("cannot be used with"), "{err}");
}

#[test]
fn color_clears_the_tone() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let added = env.json(&repo, &["stage", "add", "qa", "--tone", "warning"]);
    assert_eq!(added[2]["tone"], "warning");
    let edited = env.json(&repo, &["stage", "edit", "qa", "--color", "112233"]);
    assert_eq!(edited[2].get("tone"), None, "{edited}");
    assert_eq!(edited[2]["color"], "112233");
}

#[test]
fn needs_input_moves_and_open_stays_first() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    env.ok(&repo, &["stage", "add", "review"]);
    env.ok(&repo, &["stage", "add", "qa"]);
    let moved = env.json(&repo, &["stage", "mv", "needs-input", "--after", "qa"]);
    assert_eq!(stage_ids(&moved), ["open", "review", "qa", "needs-input"]);
    // `open` is always first: it does not move and nothing goes before it.
    let err = env.fails(&repo, &["stage", "mv", "open", "--after", "qa"]);
    assert!(err.contains("always goes first"), "{err}");
    let err = env.fails(&repo, &["stage", "mv", "qa", "--before", "open"]);
    assert!(err.contains("always goes first"), "{err}");
    let err = env.fails(&repo, &["stage", "add", "zz", "--before", "open"]);
    assert!(err.contains("always goes first"), "{err}");
    let err = env.fails(&repo, &["stage", "mv", "qa", "--after", "qa"]);
    assert!(err.contains("next to itself"), "{err}");
    let err = env.fails(&repo, &["stage", "mv", "qa"]);
    assert!(err.contains("required"), "{err}");
}

#[test]
fn a_stage_in_use_is_removed_with_a_destination_for_its_tasks() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    env.ok(&repo, &["stage", "add", "review"]);
    env.ok(&repo, &["stage", "add", "qa"]);
    let task = env.json(&repo, &["add", "check it", "--stage", "review"]);
    let err = env.fails(&repo, &["stage", "rm", "review"]);
    assert!(err.contains("still has 1 task"), "{err}");
    assert!(err.contains("--to"), "{err}");
    let err = env.fails(&repo, &["stage", "rm", "review", "--to", "nope"]);
    assert!(err.contains("not a stage of this project"), "{err}");
    let err = env.fails(&repo, &["stage", "rm", "open"]);
    assert!(err.contains("is mandatory"), "{err}");
    let err = env.fails(&repo, &["stage", "rm", "needs-input", "--to", "none"]);
    assert!(err.contains("is mandatory"), "{err}");

    let left = env.json(&repo, &["stage", "rm", "review", "--to", "qa"]);
    assert_eq!(stage_ids(&left), ["open", "needs-input", "qa"]);
    let id = short(&task);
    assert_eq!(env.json(&repo, &["show", &id])["task"]["stage"], "qa");
    let left = env.json(&repo, &["stage", "rm", "qa", "--to", "none"]);
    assert_eq!(stage_ids(&left), ["open", "needs-input"]);
    assert_eq!(
        env.json(&repo, &["show", &id])["task"]["stage"],
        Value::Null
    );
    // With no tasks, no destination is needed.
    env.ok(&repo, &["stage", "add", "tmp"]);
    env.ok(&repo, &["stage", "rm", "tmp"]);
    let err = env.fails(&repo, &["stage", "rm", "tmp"]);
    assert!(err.contains("not a stage of this project"), "{err}");
}

#[test]
fn stage_commands_take_the_project_with_dash_p() {
    let env = Env::new();
    let foo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let bar = env.repo("bar", "https://forgejo.example.com/xleon/bar.git");
    env.ok(&foo, &["add", "task"]);
    env.ok(&bar, &["add", "task"]);

    env.ok(&bar, &["stage", "add", "qa", "-p", "foo"]);
    assert_eq!(
        stage_ids(&env.json(&foo, &["stage", "ls"])),
        ["open", "needs-input", "qa"]
    );
    assert_eq!(
        stage_ids(&env.json(&bar, &["stage", "ls"])),
        ["open", "needs-input"]
    );
    // The names of other projects' stages show in `ls --all` and `show`.
    env.ok(&foo, &["stage", "edit", "qa", "--name", "Checking"]);
    let task = env.json(&foo, &["add", "x", "--stage", "qa"]);
    let all = env.ok(&bar, &["ls", "--all"]);
    assert!(all.contains("x (Checking)"), "{all}");
    let shown = env.ok(&bar, &["show", &short(&task)]);
    assert!(shown.contains("stage    Checking"), "{shown}");
    let err = env.fails(&bar, &["stage", "ls", "-p", "nope"]);
    assert!(err.contains("nope"), "{err}");
}

#[test]
fn a_stage_that_is_not_the_projects_says_how_to_get_it() {
    let env = Env::new();
    let repo = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let err = env.fails(&repo, &["add", "x", "--stage", "ready"]);
    assert!(
        err.contains("'ready' is not a stage of this project"),
        "{err}"
    );
    assert!(err.contains("open, needs-input"), "{err}");
    assert!(err.contains("nudo stage init"), "{err}");
    let out = env.run(&repo, &["add", "x", "--stage", "ready", "--json"]);
    let err: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(err["code"], "invalid");
    assert!(
        err["error"]
            .as_str()
            .unwrap()
            .contains("not a stage of this project"),
        "{err}"
    );
}

#[test]
fn skill_path_writes_the_skill_and_prints_where_it_is() {
    let env = Env::new();
    let json = env.json(env.tmp.path(), &["skill", "path"]);
    let dir = env
        .tmp
        .path()
        .join("data")
        .join("nudo")
        .join("skill")
        .join("nudo");
    assert_eq!(json, json!({ "path": dir.display().to_string() }));
    let skill = std::fs::read_to_string(dir.join("SKILL.md")).unwrap();
    assert!(skill.starts_with("---"), "{skill}");
    assert_eq!(
        std::fs::read_to_string(dir.join("default-theme.toml")).unwrap(),
        include_str!("../src/theme/default.toml")
    );
    let text = env.ok(env.tmp.path(), &["skill", "path"]);
    assert_eq!(text.trim(), dir.display().to_string());
}

#[test]
fn any_command_leaves_the_skill_on_disk_and_a_failure_to_write_it_is_silent() {
    let env = Env::new();
    env.ok(env.tmp.path(), &["theme", "list"]);
    let skill = env.tmp.path().join("data/nudo/skill/nudo/SKILL.md");
    assert!(skill.is_file());

    // A data folder that is a file: the write fails, the command does not.
    let blocked = Env::new();
    std::fs::write(blocked.tmp.path().join("data"), "x").unwrap();
    let out = blocked.run(blocked.tmp.path(), &["theme", "list"]);
    assert!(out.status.success());
    assert!(
        out.stderr.is_empty(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let out = blocked.run(blocked.tmp.path(), &["skill", "path"]);
    assert!(!out.status.success());
}

#[test]
fn add_and_ls_take_a_project_by_name_or_id() {
    let env = Env::new();
    let here = env.repo("foo", "https://forgejo.example.com/xleon/foo.git");
    let list = env.path("areas/groceries");
    env.ok(&list, &["init"]);
    let added = env.json(&list, &["add", "milk"]);
    let id = added["project_id"].as_str().unwrap().to_string();
    // A directory of no project: the one named needs none.
    let nowhere = env.path("nowhere");

    env.ok(&here, &["add", "bread", "--project", "GROCERIES"]);
    env.ok(&nowhere, &["add", "eggs", "--project", &id]);
    let listed = env.json(&nowhere, &["ls", "-p", "groceries"]);
    assert_eq!(titles(&listed), ["milk", "bread", "eggs"]);
    assert_eq!(env.json(&here, &["ls", "--project", &id]), listed);
    let text = env.ok(&here, &["ls", "--project", "groceries"]);
    assert!(text.starts_with("groceries\n"), "{text}");
    assert_eq!(titles(&env.json(&here, &["ls"])), [""; 0]);

    env.ok(&here, &["add", "--inbox", "a note"]);
    env.ok(&here, &["add", "another", "--project", "inbox"]);
    let inbox = env.json(&here, &["ls", "-p", "inbox"]);
    assert_eq!(titles(&inbox), ["a note", "another"]);

    for args in [
        &["add", "x", "--project", "groceries", "--inbox"][..],
        &["add", "x", "--project", "groceries", "--parent", &id],
        &["ls", "--project", "groceries", "--all"],
    ] {
        assert_eq!(env.run(&here, args).status.code(), Some(2), "{args:?}");
    }
    for args in [
        &["add", "x", "--project", "none"][..],
        &["ls", "-p", "none"],
    ] {
        let err = env.fails(&here, args);
        assert!(err.contains("no project named 'none'"), "{err}");
    }
}

#[test]
fn a_project_name_that_several_have_asks_for_the_id() {
    let env = Env::with_db();
    let first = env.path("a/notes");
    env.ok(&first, &["init"]);
    let second = env.path("b/notes");
    env.ok(&second, &["init"]);
    env.leave_without_folder_key("notes");

    for args in [
        &["add", "x", "--project", "notes"][..],
        &["ls", "--project", "notes"],
    ] {
        let err = env.fails(&first, args);
        assert!(err.contains("several projects are named 'notes'"), "{err}");
        assert!(err.contains("no folder"), "{err}");
        assert!(!err.contains("project:"), "{err}");
    }
    assert_eq!(titles(&env.json(&first, &["ls", "--all"])), [""; 0]);
}

#[test]
fn a_project_with_no_folder_says_so_instead_of_its_key() {
    let env = Env::with_db();
    let dir = env.path("groceries");
    env.ok(&dir, &["init"]);
    env.leave_without_folder_key("groceries");

    // With a folder here it does not claim to have none.
    let out = env.ok(&dir, &["projects"]);
    assert!(
        !out.contains("no folder") && !out.contains("project:"),
        "{out}"
    );

    env.sql("DELETE FROM project_paths", []);
    let out = env.ok(&dir, &["projects"]);
    assert!(
        out.contains("no folder") && !out.contains("project:"),
        "{out}"
    );
    let projects = env.json(&dir, &["projects"]);
    let keys: Vec<&str> = projects
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["key"].as_str().unwrap())
        .collect();
    assert!(keys.iter().any(|k| k.starts_with("project:")), "{keys:?}");
}

#[test]
fn an_invitation_to_a_project_with_no_folder_names_no_keys() {
    let env = Env::with_token_and_db("s3cret");
    let dir = env.path("groceries");
    env.ok(&dir, &["init"]);
    env.leave_without_folder_key("groceries");
    let token = add_user(&env, &dir, "ana");
    let as_ana = |args: &[&str]| as_user(&env, &dir, &token, args);
    env.ok(&dir, &["project", "share", "ana"]);

    let (_, text) = as_ana(&["project", "invitations"]);
    assert!(text.contains("groceries from"), "{text}");
    assert!(text.trim_end().ends_with("(no folder)"), "{text}");
    let (ok, refused) = as_ana(&["project", "accept", "groceries"]);
    assert!(!ok && refused.contains("--yes"), "{refused}");
    assert!(refused.contains("needs confirmation"), "{refused}");
    assert!(!refused.contains("project:"), "{refused}");
    let (ok, joined) = as_ana(&["project", "accept", "groceries", "--yes"]);
    assert!(ok && joined.contains("It has no folder"), "{joined}");
    assert!(!joined.contains("project:"), "{joined}");
    let (ok, out) = as_ana(&["add", "milk", "--project", "groceries"]);
    assert!(ok, "{out}");
}
