use std::path::PathBuf;

use nudo_core::project::ProjectIdentity;

use super::*;
use crate::tui::app::LoadState;

/// No task anywhere, on the inbox or the project `nudo`, in a terminal wide enough that the
/// text of the list does not wrap.
fn empty_at(view: impl Fn(&Fixture) -> View) -> Fixture {
    let mut f = Fixture::standard().with_size(220, 30).build();
    set_tasks(&mut f.app, Vec::new());
    let view = view(&f);
    f.app.open_view(view);
    f
}

/// What the list says: its lines past the sidebar, joined as the wrapped text they are.
fn said(screen: &str) -> String {
    let lines = screen.lines().filter_map(|line| {
        let (_, list) = line.split_once("││")?;
        let text = list.trim_matches(|c: char| c.is_whitespace() || c == '│');
        (!text.is_empty()).then_some(text)
    });
    lines.collect::<Vec<_>>().join(" ")
}

fn inbox(f: &Fixture) -> View {
    View::Project(f.app.inbox().unwrap())
}

#[test]
fn the_empty_inbox_welcomes_a_user_with_no_task_anywhere() {
    let mut f = empty_at(inbox);
    let screen = f.screen();
    assert_eq!(said(&screen), fl!("tui-welcome-inbox"), "{screen}");
}

#[test]
fn a_tui_that_follows_says_a_terminal_in_a_repo_opens_its_project() {
    let mut f = empty_at(inbox);
    f.app.set_following(true);
    let screen = f.screen();
    assert_eq!(said(&screen), fl!("tui-welcome-inbox-follow"), "{screen}");
}

#[test]
fn an_empty_project_says_what_it_is_for_by_its_name() {
    let mut f = empty_at(|f| View::Project(f.nudo));
    let screen = f.screen();
    assert_eq!(
        said(&screen),
        fl!("tui-welcome-project", name = "nudo"),
        "{screen}"
    );
}

#[test]
fn one_open_task_anywhere_brings_back_the_plain_empty_text() {
    let mut f = empty_at(inbox);
    let mut tasks = f.app.data().tasks().to_vec();
    tasks.push(task("elsewhere", f.other, None, None));
    set_tasks(&mut f.app, tasks);
    let screen = f.screen();
    assert_eq!(said(&screen), fl!("tui-empty-list"), "{screen}");
    f.app.open_view(View::Project(f.nudo));
    assert_eq!(said(&f.screen()), fl!("tui-empty-list"));
}

#[test]
fn a_completed_task_does_not_count() {
    let mut f = empty_at(inbox);
    let mut done = task("done", f.other, None, None);
    done.completed_at = Some(local_noon(TODAY));
    set_tasks(&mut f.app, vec![done]);
    assert_eq!(said(&f.screen()), fl!("tui-welcome-inbox"));
}

#[test]
fn the_global_views_do_not_welcome() {
    for view in [View::Today, View::Upcoming, View::All] {
        let mut f = empty_at(|_| view);
        let screen = f.screen();
        assert_eq!(said(&screen), fl!("tui-empty-list"), "{view:?}\n{screen}");
    }
}

#[test]
fn a_search_without_hits_and_the_first_load_keep_their_own_text() {
    let mut f = empty_at(inbox);
    f.app.set_load_state(LoadState::Loading);
    let screen = f.screen();
    assert_eq!(said(&screen), fl!("tui-loading"), "{screen}");

    f.app.set_load_state(LoadState::Ready);
    f.press(KeyCode::Char('/'));
    type_text(&mut f.app, "nothing");
    found(&mut f.app, &[]);
    let screen = f.screen();
    assert_eq!(said(&screen), fl!("tui-empty-search"), "{screen}");
}

#[test]
fn a_in_the_inbox_adds_there() {
    let mut f = Fixture::standard().without_home().build();
    let inbox_id = f.app.inbox().unwrap();
    f.app.open_view(View::Project(inbox_id));
    f.press(KeyCode::Char('a'));
    type_text(&mut f.app, "first");
    let effect = f.press(KeyCode::Enter);
    let Some(Effect::Add { project, title, .. }) = effect else {
        panic!("{effect:?}");
    };
    assert_eq!((project, title.as_str()), (Some(inbox_id), "first"));
}

#[test]
fn moving_with_follow_to_a_directory_that_is_no_project_leaves_the_inbox() {
    let mut f = Fixture::standard().without_home().build();
    let inbox_id = f.app.inbox().unwrap();
    f.app.open_view(View::Project(inbox_id));
    f.app.follow(ProjectIdentity {
        key: "/Users/me/notes".into(),
        aliases: Vec::new(),
        name: "notes".into(),
        kind: ProjectKind::Dir,
        root: PathBuf::from("/Users/me/notes"),
    });
    assert_eq!(f.app.open_followed(), (false, None));
    assert_eq!(f.app.list().view(), View::Project(inbox_id));
    assert_eq!(f.app.session().home_project(), None);
}
