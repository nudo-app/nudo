use std::path::PathBuf;

use nudo_core::model::ProjectPath;
use nudo_core::project::ProjectIdentity;

use super::*;
use crate::tui::app::LoadState;

fn place(key: &str, aliases: &[&str], root: &str) -> ProjectIdentity {
    ProjectIdentity {
        key: key.into(),
        aliases: aliases.iter().map(ToString::to_string).collect(),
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
    assert_eq!(f.app.list().view(), View::Project(f.other));
    // Once: the user may move elsewhere afterwards.
    assert_eq!(f.app.open_followed(), (false, None));
}

#[test]
fn an_alias_of_the_repo_finds_its_project_too() {
    let mut f = fixture();
    f.app
        .follow(place("example.com/fork/other", &["other"], "/x"));
    f.app.open_followed();
    assert_eq!(f.app.list().view(), View::Project(f.other));
}

#[test]
fn the_key_of_a_project_of_someone_else_is_for_the_server_to_judge() {
    let mut f = fixture();
    let mut projects = f.app.data().projects().to_vec();
    for p in &mut projects {
        if p.project.id == f.other {
            p.project.role = nudo_core::model::Role::Editor;
        }
    }
    let (tasks, older) = (f.app.data().tasks().to_vec(), f.app.data().older().clone());
    f.app.set_data(projects, tasks, older);
    let place = place("other", &[], "/somewhere/other");
    f.app.follow(place.clone());
    assert_eq!(f.app.open_followed(), (false, None));
    assert_eq!(f.app.place_to_ask(), Some(place));
}

#[test]
fn a_project_keyed_by_a_path_made_elsewhere_is_found_by_its_path_here() {
    let mut f = fixture();
    f.app.set_paths(vec![ProjectPath {
        project_id: f.other,
        path: "/Users/me/elsewhere".into(),
    }]);
    f.app
        .follow(place("/Users/someone/other", &[], "/Users/me/elsewhere"));
    f.app.open_followed();
    assert_eq!(f.app.list().view(), View::Project(f.other));
}

#[test]
fn a_place_that_is_no_project_leaves_the_view_alone() {
    let mut f = fixture();
    f.app.follow(place("/Users/me", &[], "/Users/me"));
    assert_eq!(f.app.open_followed(), (false, None));
    assert_eq!(f.app.list().view(), View::Project(f.nudo));
    assert_eq!(f.app.session().home_project(), Some(f.nudo));
    // Not even the inbox, whose key is no place.
    f.app.follow(place("Inbox", &[], "/Users/me"));
    f.app.open_followed();
    assert_eq!(f.app.list().view(), View::Project(f.nudo));
    assert_eq!(f.app.session().home_project(), Some(f.nudo));
}

#[test]
fn the_project_followed_becomes_the_home_project() {
    let mut f = fixture();
    assert_eq!(f.app.session().home_project(), Some(f.nudo));
    f.app.follow(place("other", &[], "/x"));
    f.app.open_followed();
    assert_eq!(f.app.list().view(), View::Project(f.other));
    assert_eq!(f.app.session().home_project(), Some(f.other));
}

#[test]
fn home_follows_even_after_moving_to_another_view_by_hand() {
    let mut f = fixture();
    f.app.follow(place("other", &[], "/x"));
    f.app.open_followed();
    f.app.handle_key(key(KeyCode::Char('1')));
    assert_eq!(f.app.list().view(), View::Today);

    f.app.follow(place("nudo", &[], "/y"));
    f.app.open_followed();
    assert_eq!(f.app.list().view(), View::Project(f.nudo));
    assert_eq!(f.app.session().home_project(), Some(f.nudo));

    f.app.handle_key(key(KeyCode::Char('1')));
    f.app.handle_key(key(KeyCode::Char('0')));
    assert_eq!(f.app.list().view(), View::Project(f.nudo));
}

#[test]
fn a_followed_project_already_in_view_still_moves_the_home() {
    let mut f = fixture();
    f.app.open_view(View::Project(f.other));
    assert_eq!(f.app.session().home_project(), Some(f.nudo));
    f.app.follow(place("other", &[], "/x"));
    // Nothing to reload, but the sidebar's marker moves.
    assert_eq!(f.app.open_followed(), (true, None));
    assert_eq!(f.app.session().home_project(), Some(f.other));
}

#[test]
fn global_views_add_to_the_followed_home() {
    let mut f = fixture();
    f.app.follow(place("other", &[], "/x"));
    f.app.open_followed();
    f.app.handle_key(key(KeyCode::Char('1')));
    assert_eq!(super::input::add_project(&mut f.app), Some(f.other));
}

#[test]
fn the_sidebar_marks_the_followed_home() {
    let mut f = fixture();
    f.app.follow(place("other", &[], "/x"));
    f.app.open_followed();
    f.app.handle_key(key(KeyCode::Char('1')));
    let screen = render_text(&mut f.app, 100, 30);
    assert!(screen.contains("▸ other"), "{screen}");
    assert!(!screen.contains("▸ nudo"), "{screen}");
}

#[test]
fn it_waits_for_the_data_and_for_what_is_being_typed() {
    let mut f = fixture();
    f.app.set_load_state(LoadState::Loading);
    f.app.follow(place("other", &[], "/x"));
    assert_eq!(f.app.open_followed(), (false, None));
    f.app.set_load_state(LoadState::Ready);

    f.app.handle_key(key(KeyCode::Char('a')));
    assert!(matches!(f.app.modal(), Modal::Input(_)));
    assert_eq!(f.app.open_followed(), (false, None));
    assert_eq!(f.app.list().view(), View::Project(f.nudo));

    f.app.handle_key(key(KeyCode::Esc));
    assert_eq!(f.app.open_followed(), (true, None));
    assert_eq!(f.app.list().view(), View::Project(f.other));
}

#[test]
fn with_every_completed_task_shown_the_new_view_reloads() {
    let mut f = Fixture::standard().with_done(CompletedFilter::All).build();
    f.app.follow(place("other", &[], "/x"));
    assert_eq!(f.app.open_followed(), (true, Some(Effect::Reload)));
}

fn dir_place(root: &str) -> ProjectIdentity {
    ProjectIdentity {
        kind: ProjectKind::Dir,
        ..place(root, &[], root)
    }
}

#[test]
fn an_unknown_git_repo_is_asked_for_once_and_waits_for_the_answer() {
    let mut f = fixture();
    let new = place("example.com/me/new", &[], "/x/new");
    f.app.follow(new.clone());
    assert_eq!(f.app.open_followed(), (false, None));
    assert_eq!(f.app.place_to_ask(), Some(new.clone()));
    assert_eq!(f.app.place_to_ask(), None, "once");
    assert_eq!(f.app.open_followed(), (false, None));
    assert_eq!(f.app.list().view(), View::Project(f.nudo));
}

#[test]
fn it_does_not_ask_while_loading_or_typing() {
    let mut f = fixture();
    f.app.follow(place("example.com/me/new", &[], "/x/new"));
    f.app.handle_key(key(KeyCode::Char('a')));
    assert_eq!(f.app.place_to_ask(), None);
    f.app.handle_key(key(KeyCode::Esc));
    f.app.set_load_state(LoadState::Loading);
    assert_eq!(f.app.place_to_ask(), None);
    f.app.set_load_state(LoadState::Ready);
    assert!(f.app.place_to_ask().is_some());
}

#[test]
fn a_known_place_or_a_directory_is_never_asked_for() {
    let mut f = fixture();
    f.app.follow(place("other", &[], "/x"));
    assert_eq!(f.app.place_to_ask(), None);
    f.app.follow(dir_place("/Users/me/notes"));
    assert_eq!(f.app.place_to_ask(), None);
    assert_eq!(f.app.open_followed(), (false, None));
    // Dropped: nothing is left to ask.
    assert_eq!(f.app.place_to_ask(), None);
    assert_eq!(f.app.list().view(), View::Project(f.nudo));
}

#[test]
fn the_project_created_opens_once_the_data_has_it_and_becomes_home() {
    let mut f = fixture();
    let new = place("example.com/me/new", &[], "/x/new");
    f.app.follow(new.clone());
    f.app.place_to_ask();
    assert!(f.app.place_resolved(&new, Ok(Some(f.other))), "reload");
    // The project is in the data of the fixture, as after the reload.
    assert_eq!(f.app.open_followed(), (true, None));
    assert_eq!(f.app.list().view(), View::Project(f.other));
    assert_eq!(f.app.session().home_project(), Some(f.other));
    f.app.handle_key(key(KeyCode::Char('1')));
    assert_eq!(super::input::add_project(&mut f.app), Some(f.other));
    assert_eq!(f.app.open_followed(), (false, None), "once");
}

#[test]
fn the_project_created_waits_for_the_reload_to_bring_it() {
    let mut f = fixture();
    let new = place("example.com/me/new", &[], "/x/new");
    f.app.follow(new.clone());
    f.app.place_to_ask();
    let unknown = ProjectId::from_uuid(uuid::Uuid::from_u128(0xdead));
    assert!(f.app.place_resolved(&new, Ok(Some(unknown))));
    assert_eq!(f.app.open_followed(), (false, None));
    assert_eq!(f.app.list().view(), View::Project(f.nudo));
}

#[test]
fn an_answer_for_a_place_left_behind_is_ignored() {
    let mut f = fixture();
    let new = place("example.com/me/new", &[], "/x/new");
    f.app.follow(new.clone());
    f.app.place_to_ask();
    f.app.follow(place("other", &[], "/x"));
    assert!(!f.app.place_resolved(&new, Ok(Some(f.nudo))));
    assert_eq!(f.app.open_followed(), (true, None));
    assert_eq!(f.app.list().view(), View::Project(f.other));
}

#[test]
fn a_failed_creation_tells_once_and_leaves_the_view_alone() {
    let mut f = fixture();
    let new = place("example.com/me/new", &[], "/x/new");
    f.app.follow(new.clone());
    f.app.place_to_ask();
    assert!(!f.app.place_resolved(&new, Err("server down".into())));
    let status = f.app.chrome().status().expect("a notice");
    assert_eq!((status.text.as_str(), status.error), ("server down", true));
    assert_eq!(f.app.place_to_ask(), None, "no retry");
    assert_eq!(f.app.open_followed(), (false, None));
    assert_eq!(f.app.list().view(), View::Project(f.nudo));
}

#[test]
fn no_project_answered_leaves_the_view_alone() {
    let mut f = fixture();
    let new = place("example.com/me/new", &[], "/x/new");
    f.app.follow(new.clone());
    f.app.place_to_ask();
    assert!(!f.app.place_resolved(&new, Ok(None)));
    assert!(f.app.chrome().status().is_none());
    assert_eq!(f.app.open_followed(), (false, None));
}
