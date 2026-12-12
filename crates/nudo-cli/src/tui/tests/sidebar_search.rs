//! The search at the top of the sidebar (ADR 0125): `s` and `/` with the focus on the sidebar
//! narrow its projects by name, with a highlight of their own until `enter` opens one.

use ratatui::layout::Position;

use super::*;
use crate::tui::runtime::event_loop::wants_mouse;

/// A fixture with the focus on the sidebar.
fn sidebar_fixture() -> Fixture {
    let mut f = fixture();
    f.press(KeyCode::Left);
    assert_eq!(f.app.focus(), Focus::Sidebar);
    f
}

fn open_search(f: &mut Fixture) {
    assert_eq!(f.press(KeyCode::Char('s')), None);
    assert!(matches!(f.app.modal(), Modal::SidebarSearch(_)));
}

/// The views the sidebar lists, by name, as the last frame drew them.
fn listed(f: &mut Fixture) -> Vec<String> {
    f.screen();
    let map = f.app.frame_map().sidebar.clone().expect("a sidebar");
    map.lines
        .iter()
        .flatten()
        .map(|view| f.app.view_title(*view))
        .collect()
}

fn highlight(f: &Fixture) -> Option<View> {
    match f.app.modal() {
        Modal::SidebarSearch(search) => f.app.sidebar_highlight(search),
        modal => panic!("the search is not open: {modal:?}"),
    }
}

#[test]
fn s_and_slash_open_it_from_the_sidebar_and_the_task_search_elsewhere() {
    for c in ['s', '/'] {
        let mut f = sidebar_fixture();
        f.press(KeyCode::Char(c));
        assert!(matches!(f.app.modal(), Modal::SidebarSearch(_)), "{c}");
    }
    // The list, the open task and a hidden sidebar search the tasks.
    let mut f = fixture();
    f.press(KeyCode::Char('s'));
    assert!(matches!(f.app.modal(), Modal::Input(i) if i.kind == InputKind::Search));
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.press(KeyCode::Right);
    assert_eq!(f.app.focus(), Focus::Detail);
    f.press(KeyCode::Char('/'));
    assert!(matches!(f.app.modal(), Modal::Input(i) if i.kind == InputKind::Search));
    let mut f = Fixture::standard().with_sidebar(false).build();
    f.press(KeyCode::Char('s'));
    assert!(matches!(f.app.modal(), Modal::Input(i) if i.kind == InputKind::Search));
}

#[test]
fn it_opens_in_the_factory_view_too() {
    let mut f = sidebar_fixture();
    f.press(KeyCode::Char('f'));
    f.press(KeyCode::Left);
    assert!(f.app.list().factory());
    assert_eq!(f.app.focus(), Focus::Sidebar);
    open_search(&mut f);
}

#[test]
fn empty_it_lists_every_view_and_highlights_the_current_one() {
    let mut f = sidebar_fixture();
    open_search(&mut f);
    assert_eq!(
        listed(&mut f),
        ["Today", "Upcoming", "All", "Inbox", "nudo", "other"]
    );
    assert_eq!(highlight(&f), Some(View::Project(f.nudo)));
    // The arrows move the highlight and leave the view alone.
    f.press(KeyCode::Down);
    assert_eq!(highlight(&f), Some(View::Project(f.other)));
    f.press(KeyCode::Down);
    assert_eq!(highlight(&f), Some(View::Project(f.other)));
    f.press(KeyCode::Up);
    f.press(KeyCode::Up);
    assert_eq!(highlight(&f), Some(View::Project(inbox_of(&f))));
    assert_eq!(f.app.list().view(), View::Project(f.nudo));
    // `esc` closes it: the view stays and so does the focus.
    assert_eq!(f.press(KeyCode::Esc), None);
    assert_eq!(*f.app.modal(), Modal::None);
    assert_eq!(f.app.list().view(), View::Project(f.nudo));
    assert_eq!(f.app.focus(), Focus::Sidebar);
}

fn inbox_of(f: &Fixture) -> ProjectId {
    f.app.inbox().expect("an inbox")
}

#[test]
fn typing_lists_only_the_inbox_and_the_projects_that_match_best_first() {
    let mut f = sidebar_fixture();
    // Sidebar order: Inbox, my-nudo, bound, nudo, other.
    edit_projects(&mut f.app, |projects| {
        projects.insert(0, project("bound", ProjectKind::Dir));
        projects.insert(0, project("my-nudo", ProjectKind::Dir));
    });
    open_search(&mut f);
    type_text(&mut f.app, "nd");
    // Word starts first, and ties keep the sidebar's order; the smart views are gone.
    assert_eq!(listed(&mut f), ["my-nudo", "nudo", "bound"]);
    let screen = f.screen();
    assert!(screen.contains("/nd"), "{screen}");
    // The first match is highlighted, and the view has not changed.
    let first = f.app.sidebar_matches("nd")[0];
    assert_eq!(highlight(&f), Some(first));
    assert_eq!(f.app.list().view(), View::Project(f.nudo));
}

#[test]
fn case_and_accents_are_ignored_and_spaces_alone_list_everything() {
    let mut f = sidebar_fixture();
    edit_projects(&mut f.app, |projects| {
        projects.insert(0, project("Café", ProjectKind::Dir));
    });
    open_search(&mut f);
    type_text(&mut f.app, "CAFE");
    assert_eq!(listed(&mut f), ["Café"]);
    for _ in 0..4 {
        f.press(KeyCode::Backspace);
    }
    type_text(&mut f.app, "  ");
    assert_eq!(listed(&mut f).len(), 7, "{:?}", listed(&mut f));
}

#[test]
fn q_j_k_g_b_and_digits_are_text() {
    let mut f = sidebar_fixture();
    open_search(&mut f);
    type_text(&mut f.app, "qjkgb1");
    assert!(!f.app.session().quitting());
    assert!(f.app.chrome().sidebar());
    let Modal::SidebarSearch(search) = f.app.modal() else {
        panic!("closed");
    };
    assert_eq!(search.field().text(), "qjkgb1");
}

#[test]
fn nothing_matching_says_so_and_enter_does_nothing() {
    let mut f = sidebar_fixture();
    open_search(&mut f);
    type_text(&mut f.app, "zzz");
    let screen = f.screen();
    assert!(screen.contains("No match"), "{screen}");
    assert_eq!(f.press(KeyCode::Enter), None);
    assert!(matches!(f.app.modal(), Modal::SidebarSearch(_)));
    assert_eq!(f.app.focus(), Focus::Sidebar);
}

#[test]
fn enter_opens_the_highlighted_view_and_goes_to_the_list() {
    let mut f = sidebar_fixture();
    open_search(&mut f);
    type_text(&mut f.app, "oth");
    assert_eq!(f.press(KeyCode::Enter), None);
    assert_eq!(*f.app.modal(), Modal::None);
    assert_eq!(f.app.list().view(), View::Project(f.other));
    assert_eq!(f.app.focus(), Focus::List);
}

#[test]
fn enter_on_the_current_view_only_closes_and_leaves() {
    let mut f = sidebar_fixture();
    open_search(&mut f);
    assert_eq!(f.press(KeyCode::Enter), None);
    assert_eq!(f.app.list().view(), View::Project(f.nudo));
    assert_eq!(f.app.focus(), Focus::List);
}

#[test]
fn enter_reloads_when_every_completed_task_is_shown() {
    let mut f = Fixture::standard().with_done(CompletedFilter::All).build();
    f.press(KeyCode::Left);
    open_search(&mut f);
    type_text(&mut f.app, "oth");
    assert_eq!(f.press(KeyCode::Enter), Some(Effect::Reload));
}

#[test]
fn the_arrows_choose_among_the_matches() {
    let mut f = sidebar_fixture();
    open_search(&mut f);
    f.press(KeyCode::Down);
    f.press(KeyCode::Enter);
    assert_eq!(f.app.list().view(), View::Project(f.other));
}

#[test]
fn a_reload_while_it_is_open_matches_renamed_projects() {
    let mut f = sidebar_fixture();
    open_search(&mut f);
    let other = f.other;
    edit_projects(&mut f.app, |projects| {
        for summary in projects.iter_mut() {
            if summary.project.id == other {
                summary.project.name = "renamed".into();
            }
        }
    });
    type_text(&mut f.app, "ren");
    assert_eq!(listed(&mut f), ["renamed"]);
}

#[test]
fn a_highlighted_project_deleted_meanwhile_leaves_the_first_view_highlighted() {
    let mut f = sidebar_fixture();
    open_search(&mut f);
    f.press(KeyCode::Down);
    let other = f.other;
    assert_eq!(highlight(&f), Some(View::Project(other)));
    edit_projects(&mut f.app, |projects| {
        projects.retain(|summary| summary.project.id != other);
    });
    assert_eq!(highlight(&f), Some(View::Today));
}

#[test]
fn a_paste_goes_in_the_field() {
    let mut f = sidebar_fixture();
    open_search(&mut f);
    f.app.handle_paste("oth");
    assert_eq!(listed(&mut f), ["other"]);
}

#[test]
fn g_does_nothing_any_more() {
    let mut f = sidebar_fixture();
    assert_eq!(f.press(KeyCode::Char('g')), None);
    assert_eq!(*f.app.modal(), Modal::None);
    let mut f = fixture();
    assert_eq!(f.press(KeyCode::Char('g')), None);
    assert_eq!(*f.app.modal(), Modal::None);
}

#[test]
fn the_field_is_above_the_logo_and_has_the_cursor() {
    let mut f = sidebar_fixture();
    open_search(&mut f);
    let screen = f.screen();
    let lines: Vec<&str> = screen.lines().collect();
    let field = lines.iter().position(|l| l.contains("/search projects"));
    let logo = lines.iter().position(|l| l.contains("╭╮"));
    assert!(field < logo, "{screen}");
    // The field starts one column in, and the cursor is right after its `/`.
    let map = f.app.frame_map();
    let inner = map.sidebar.as_ref().expect("a sidebar").inner;
    assert_eq!(
        map.sidebar_cursor,
        Some(Position::new(inner.x + 2, inner.y - 1))
    );
    type_text(&mut f.app, "ab");
    f.screen();
    assert_eq!(
        f.app.frame_map().sidebar_cursor,
        Some(Position::new(inner.x + 4, inner.y - 1))
    );
}

#[test]
fn the_footer_tells_the_keys_while_it_is_typed_and_the_hint_names_projects() {
    let mut f = Fixture::standard().build();
    f.press(KeyCode::Left);
    let screen = f.screen();
    assert!(screen.contains("s search projects"), "{screen}");
    open_search(&mut f);
    let screen = f.screen();
    assert!(
        screen.contains("enter open") && screen.contains("esc close"),
        "{screen}"
    );
    // Also with the key hints off.
    let mut f = Fixture::standard().build();
    f.press(KeyCode::Left);
    f.app.set_key_hints(false);
    open_search(&mut f);
    let screen = f.screen();
    assert!(screen.contains("esc close"), "{screen}");
}

#[test]
fn the_mouse_is_captured_and_a_press_closes_it_before_it_acts() {
    let mut f = sidebar_fixture();
    open_search(&mut f);
    type_text(&mut f.app, "oth");
    assert!(wants_mouse(&f.app));
    // A press on the filtered project opens it.
    let screen = f.screen();
    let at = spot(&screen, "other");
    assert_eq!(click(&mut f.app, at), None);
    assert_eq!(*f.app.modal(), Modal::None);
    assert_eq!(f.app.list().view(), View::Project(f.other));

    // A press on the list closes it without changing the view.
    let mut f = sidebar_fixture();
    open_search(&mut f);
    type_text(&mut f.app, "oth");
    let screen = f.screen();
    click(&mut f.app, spot(&screen, "late one"));
    assert_eq!(*f.app.modal(), Modal::None);
    assert_eq!(f.app.list().view(), View::Project(f.nudo));

    // A press on the field leaves it open.
    let mut f = sidebar_fixture();
    open_search(&mut f);
    let screen = f.screen();
    click(&mut f.app, spot(&screen, "/"));
    assert!(matches!(f.app.modal(), Modal::SidebarSearch(_)));
}

#[test]
fn the_wheel_scrolls_the_sidebar_and_leaves_it_open() {
    let mut f = sidebar_fixture();
    f.resize(100, 8);
    open_search(&mut f);
    let screen = f.screen();
    let at = spot(&screen, "/");
    f.app.handle_mouse(
        mouse(MouseEventKind::ScrollDown, (at.0 + 2, at.1 + 2)),
        Instant::now(),
    );
    assert!(matches!(f.app.modal(), Modal::SidebarSearch(_)));
    assert!(f.app.scroll().sidebar > 0);
    assert!(!f.app.mouse_may_write(mouse(MouseEventKind::ScrollDown, at)));
}

#[test]
fn typing_goes_back_to_the_top_and_esc_brings_the_view_back_into_sight() {
    let mut f = Fixture::standard().with_size(100, 20).build();
    edit_projects(&mut f.app, |projects| {
        for i in 0..14 {
            projects.push(project(&format!("p{i:02}"), ProjectKind::Dir));
        }
    });
    f.press(KeyCode::Left);
    let last = *f.app.views().last().unwrap();
    f.app.open_view(last);
    f.screen();
    assert!(f.app.scroll().sidebar > 0);
    open_search(&mut f);
    type_text(&mut f.app, "p");
    let screen = f.screen();
    assert_eq!(f.app.scroll().sidebar, 0, "{screen}");
    assert!(screen.contains("p00"), "{screen}");
    f.press(KeyCode::Esc);
    let screen = f.screen();
    assert!(screen.contains("p13"), "{screen}");
}

#[test]
fn a_narrow_sidebar_over_the_whole_width_keeps_the_field() {
    let mut f = Fixture::standard().with_size(40, 20).build();
    f.press(KeyCode::Left);
    assert_eq!(f.app.focus(), Focus::Sidebar);
    open_search(&mut f);
    type_text(&mut f.app, "o");
    let screen = f.screen();
    assert!(screen.contains("/o"), "{screen}");
    assert_eq!(listed(&mut f), ["other", "Inbox", "nudo"]);
}
