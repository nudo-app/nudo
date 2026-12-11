use super::*;

fn open_goto(app: &mut App) {
    assert_eq!(app.handle_key(key(KeyCode::Char('g'))), None);
}

fn type_text(app: &mut App, text: &str) {
    for c in text.chars() {
        app.handle_key(key(KeyCode::Char(c)));
    }
}

fn names(app: &App) -> Vec<String> {
    match app.modal() {
        Modal::Pick(picker) => picker.matches().into_iter().map(|(_, name)| name).collect(),
        modal => panic!("not choosing a project: {modal:?}"),
    }
}

#[test]
fn g_lists_every_project_in_sidebar_order_and_esc_keeps_the_view() {
    let mut f = fixture();
    open_goto(&mut f.app);
    assert_eq!(names(&f.app), ["Inbox", "nudo", "other"]);
    assert_eq!(f.app.handle_key(key(KeyCode::Esc)), None);
    assert_eq!(*f.app.modal(), Modal::None);
    assert_eq!(f.app.list().view(), View::Project(f.nudo));
}

#[test]
fn the_popup_shows_no_project_kind() {
    let mut f = fixture();
    open_goto(&mut f.app);
    let screen = render(&mut f.app, 100, 30);
    assert!(screen.contains("nudo"), "{screen}");
    assert!(!screen.contains('±'), "{screen}");
}

#[test]
fn typing_filters_by_subsequence_and_word_starts_come_first() {
    let mut f = fixture();
    // Sidebar order: Inbox, my-nudo, bound, nudo, other.
    edit_projects(&mut f.app, |projects| {
        projects.insert(0, project("bound", ProjectKind::Dir));
        projects.insert(0, project("my-nudo", ProjectKind::Dir));
    });
    open_goto(&mut f.app);
    type_text(&mut f.app, "nd");
    // "nudo" and "my-nudo" start the match at a word start; "bound" only matches in
    // the middle of a word. Ties keep sidebar order.
    assert_eq!(names(&f.app), ["my-nudo", "nudo", "bound"]);
}

#[test]
fn case_and_accents_are_ignored() {
    let mut f = fixture();
    edit_projects(&mut f.app, |projects| {
        projects.insert(0, project("Café", ProjectKind::Dir));
    });
    open_goto(&mut f.app);
    type_text(&mut f.app, "CAFE");
    assert_eq!(names(&f.app), ["Café"]);
    for _ in 0..4 {
        f.app.handle_key(key(KeyCode::Backspace));
    }
    assert_eq!(names(&f.app), ["Inbox", "Café", "nudo", "other"]);
}

#[test]
fn no_match_leaves_the_list_empty_and_enter_does_nothing() {
    let mut f = fixture();
    open_goto(&mut f.app);
    type_text(&mut f.app, "zzz");
    assert_eq!(names(&f.app), Vec::<String>::new());
    assert_eq!(f.app.handle_key(key(KeyCode::Enter)), None);
    assert!(matches!(f.app.modal(), Modal::Pick(_)));
    let screen = render(&mut f.app, 80, 21);
    assert!(screen.contains("No match"), "{screen}");
}

#[test]
fn enter_opens_the_chosen_project() {
    let mut f = fixture();
    open_goto(&mut f.app);
    type_text(&mut f.app, "oth");
    assert_eq!(f.app.handle_key(key(KeyCode::Enter)), None);
    assert_eq!(*f.app.modal(), Modal::None);
    assert_eq!(f.app.list().view(), View::Project(f.other));
}

#[test]
fn the_arrows_choose_and_q_is_text() {
    let mut f = fixture();
    open_goto(&mut f.app);
    f.app.handle_key(key(KeyCode::Down));
    f.app.handle_key(key(KeyCode::Down));
    f.app.handle_key(key(KeyCode::Down));
    f.app.handle_key(key(KeyCode::Enter));
    assert_eq!(f.app.list().view(), View::Project(f.other));
    open_goto(&mut f.app);
    type_text(&mut f.app, "q");
    assert!(!f.app.session().quitting());
    assert_eq!(names(&f.app), Vec::<String>::new());
}

#[test]
fn it_works_from_the_sidebar_the_open_task_and_without_a_sidebar() {
    let mut f = fixture();
    select(&mut f.app, f.late);
    f.app.handle_key(key(KeyCode::Left));
    assert_eq!(f.app.focus(), Focus::Sidebar);
    open_goto(&mut f.app);
    type_text(&mut f.app, "oth");
    f.app.handle_key(key(KeyCode::Enter));
    assert_eq!(f.app.list().view(), View::Project(f.other));

    let mut f = fixture();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    assert_eq!(f.app.focus(), Focus::Detail);
    open_goto(&mut f.app);
    type_text(&mut f.app, "oth");
    f.app.handle_key(key(KeyCode::Enter));
    assert_eq!(f.app.list().view(), View::Project(f.other));

    let mut f = Fixture::standard().with_size(40, 20).build();
    open_goto(&mut f.app);
    type_text(&mut f.app, "oth");
    f.app.handle_key(key(KeyCode::Enter));
    assert_eq!(f.app.list().view(), View::Project(f.other));
}

#[test]
fn opening_a_project_reloads_when_all_completed_tasks_are_shown() {
    let mut f = Fixture::standard().with_done(CompletedFilter::All).build();
    open_goto(&mut f.app);
    type_text(&mut f.app, "oth");
    assert_eq!(f.app.handle_key(key(KeyCode::Enter)), Some(Effect::Reload));
}

#[test]
fn a_reload_while_it_is_open_shows_projects_renamed_or_deleted_meanwhile() {
    let mut f = fixture();
    open_goto(&mut f.app);
    let other = f.other;
    edit_projects(&mut f.app, |projects| {
        for summary in projects.iter_mut() {
            if summary.project.id == other {
                summary.project.name = "renamed".into();
            }
        }
    });
    assert_eq!(names(&f.app), ["Inbox", "nudo", "renamed"]);
    type_text(&mut f.app, "ren");
    assert_eq!(names(&f.app), ["renamed"]);
    let screen = render(&mut f.app, 80, 21);
    assert!(screen.contains("renamed"), "{screen}");
    f.app.handle_key(key(KeyCode::Enter));
    assert_eq!(f.app.list().view(), View::Project(f.other));

    open_goto(&mut f.app);
    let nudo = f.nudo;
    edit_projects(&mut f.app, |projects| {
        projects.retain(|summary| summary.project.id != nudo);
    });
    assert_eq!(names(&f.app), ["Inbox", "?", "renamed"]);
}

#[test]
fn the_popup_shows_the_input_and_the_matches() {
    let mut f = fixture();
    open_goto(&mut f.app);
    type_text(&mut f.app, "o");
    let screen = render(&mut f.app, 80, 21);
    assert!(screen.contains("Go to project"), "{screen}");
    assert!(
        // Past the popup, the list's row behind it may end in its fold marker.
        screen
            .lines()
            .any(|l| l.trim_end_matches([' ', '⏶']).ends_with("  o")),
        "{screen}"
    );
    assert!(screen.contains("enter open   esc cancel"), "{screen}");
}
