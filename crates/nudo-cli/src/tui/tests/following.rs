use std::path::PathBuf;

use nudo_core::project::ProjectIdentity;

use super::*;
use crate::tui::app::Start;

fn place(key: &str, aliases: &[&str], root: &str) -> ProjectIdentity {
    ProjectIdentity {
        key: key.into(),
        aliases: aliases.iter().map(|a| a.to_string()).collect(),
        name: key.into(),
        kind: ProjectKind::Git,
        root: PathBuf::from(root),
    }
}

#[test]
fn moving_to_the_place_of_a_project_opens_it() {
    let mut f = fixture();
    f.app.follow(place("other", &[], "/somewhere/other"));
    assert_eq!(f.app.open_followed(), (true, None));
    assert_eq!(f.app.view, View::Project(f.other));
    // Once: the user may move elsewhere afterwards.
    assert_eq!(f.app.open_followed(), (false, None));
}

#[test]
fn an_alias_of_the_repo_finds_its_project_too() {
    let mut f = fixture();
    f.app
        .follow(place("example.com/fork/other", &["other"], "/x"));
    f.app.open_followed();
    assert_eq!(f.app.view, View::Project(f.other));
}

#[test]
fn a_project_keyed_by_a_path_made_elsewhere_is_found_by_its_path_here() {
    let mut f = fixture();
    f.app.paths.insert(f.other, "/Users/me/elsewhere".into());
    f.app
        .follow(place("/Users/someone/other", &[], "/Users/me/elsewhere"));
    f.app.open_followed();
    assert_eq!(f.app.view, View::Project(f.other));
}

#[test]
fn a_place_that_is_no_project_leaves_the_view_alone() {
    let mut f = fixture();
    f.app.follow(place("/Users/me", &[], "/Users/me"));
    assert_eq!(f.app.open_followed(), (false, None));
    assert_eq!(f.app.view, View::Project(f.nudo));
    // Not even the inbox, whose key is no place.
    f.app.follow(place("Inbox", &[], "/Users/me"));
    f.app.open_followed();
    assert_eq!(f.app.view, View::Project(f.nudo));
}

#[test]
fn it_waits_for_the_data_and_for_what_is_being_typed() {
    let mut f = fixture();
    f.app.start = Start::Loading;
    f.app.follow(place("other", &[], "/x"));
    assert_eq!(f.app.open_followed(), (false, None));
    f.app.start = Start::Ready;

    f.app.handle_key(key(KeyCode::Char('a')));
    assert!(matches!(f.app.mode, Mode::Input(_)));
    assert_eq!(f.app.open_followed(), (false, None));
    assert_eq!(f.app.view, View::Project(f.nudo));

    f.app.handle_key(key(KeyCode::Esc));
    assert_eq!(f.app.open_followed(), (true, None));
    assert_eq!(f.app.view, View::Project(f.other));
}

#[test]
fn with_every_completed_task_shown_the_new_view_reloads() {
    let mut f = fixture();
    f.app.done = Done::All;
    f.app.follow(place("other", &[], "/x"));
    assert_eq!(f.app.open_followed(), (true, Some(Command::Reload)));
}
