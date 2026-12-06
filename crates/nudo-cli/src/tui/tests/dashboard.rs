//! The project dashboard: opening and closing it, switching tabs, and that it leaves the
//! panels as they were (ADR 0084).

use ratatui::crossterm::event::{MouseButton, MouseEventKind};

use super::screens::{assert_screen, standard};
use super::*;
use crate::tui::app::DashboardTab;

fn char_key(f: &mut Fixture, c: char) -> Option<Effect> {
    f.press(KeyCode::Char(c))
}

/// The fixture with the dashboard open.
fn opened() -> Fixture {
    let mut f = fixture();
    char_key(&mut f, 'p');
    assert!(f.app.dashboard().is_open());
    f
}

#[test]
fn p_opens_it_on_the_current_project_in_labels() {
    let f = opened();
    assert_eq!(f.app.dashboard().project(), Some(f.nudo));
    assert_eq!(f.app.dashboard().tab(), DashboardTab::Labels);
}

#[test]
fn esc_p_and_q_close_it_without_quitting() {
    for code in [KeyCode::Esc, KeyCode::Char('p'), KeyCode::Char('q')] {
        let mut f = opened();
        assert!(!f.app.key_quits(key(code)), "{code:?}");
        f.press(code);
        assert!(!f.app.dashboard().is_open(), "{code:?}");
        assert!(!f.app.session().quitting(), "{code:?}");
    }
}

#[test]
fn q_quits_again_once_it_is_closed() {
    let mut f = opened();
    f.press(KeyCode::Esc);
    assert!(f.app.key_quits(key(KeyCode::Char('q'))));
}

#[test]
fn ctrl_c_still_quits_with_it_open() {
    let f = opened();
    assert!(f.app.key_quits(ctrl('c')));
}

#[test]
fn tab_and_shift_tab_cycle_through_the_tabs_and_wrap() {
    let mut f = opened();
    let mut seen = vec![f.app.dashboard().tab()];
    for _ in 0..5 {
        f.press(KeyCode::Tab);
        seen.push(f.app.dashboard().tab());
    }
    assert_eq!(seen[..5], DashboardTab::ALL);
    assert_eq!(seen[5], DashboardTab::Labels, "it wraps around");
    f.press(KeyCode::BackTab);
    assert_eq!(f.app.dashboard().tab(), DashboardTab::About);
}

#[test]
fn the_digits_pick_a_tab() {
    let mut f = opened();
    for (c, tab) in ['1', '2', '3', '4', '5'].into_iter().zip(DashboardTab::ALL) {
        char_key(&mut f, c);
        assert_eq!(f.app.dashboard().tab(), tab, "{c}");
    }
    // The views of the panels are not switched behind it.
    assert_eq!(f.app.list().view(), View::Project(f.nudo));
}

#[test]
fn it_remembers_the_last_tab_for_the_session() {
    let mut f = opened();
    char_key(&mut f, '4');
    f.press(KeyCode::Esc);
    char_key(&mut f, 'p');
    assert_eq!(f.app.dashboard().tab(), DashboardTab::Settings);
}

#[test]
fn the_panels_do_not_get_the_keys_and_come_back_as_they_were() {
    let mut f = fixture();
    f.press(KeyCode::Right);
    let (selected, focus, open) = (
        selected_title(&f.app),
        f.app.focus(),
        f.app.open_task().map(|t| t.id),
    );
    assert!(open.is_some());
    char_key(&mut f, 'p');
    for c in ['x', 'j', 'a', 'd', 'D'] {
        assert!(char_key(&mut f, c).is_none(), "{c}");
    }
    assert!(!f.app.key_may_write(key(KeyCode::Char('x'))));
    assert_eq!(f.app.modal(), &Modal::None);
    f.press(KeyCode::Esc);
    assert_eq!(selected_title(&f.app), selected);
    assert_eq!(f.app.focus(), focus);
    assert_eq!(f.app.open_task().map(|t| t.id), open);
}

#[test]
fn it_opens_from_any_focus() {
    for focus in [Focus::Sidebar, Focus::List, Focus::Detail] {
        let mut f = fixture();
        f.press(KeyCode::Right);
        f.focus(focus);
        char_key(&mut f, 'p');
        assert!(f.app.dashboard().is_open(), "{focus:?}");
    }
}

#[test]
fn the_mouse_is_ignored() {
    let mut f = opened();
    f.screen();
    let before = selected_title(&f.app);
    for kind in [
        MouseEventKind::Down(MouseButton::Left),
        MouseEventKind::ScrollDown,
    ] {
        f.app.handle_mouse(mouse(kind, (3, 6)), Instant::now());
    }
    assert!(f.app.dashboard().is_open());
    assert_eq!(selected_title(&f.app), before);
    assert_eq!(f.app.modal(), &Modal::None);
}

#[test]
fn new_data_keeps_it_open() {
    let mut f = opened();
    edit_projects(&mut f.app, |projects| {
        projects.push(project("new", ProjectKind::Dir));
    });
    assert!(f.app.dashboard().is_open());
}

#[test]
fn it_closes_when_its_project_is_deleted() {
    let mut f = opened();
    let nudo = f.nudo;
    edit_projects(&mut f.app, |projects| {
        projects.retain(|p| p.project.id != nudo);
    });
    assert!(!f.app.dashboard().is_open());
}

#[test]
fn from_today_it_opens_the_home_project() {
    let mut f = fixture();
    char_key(&mut f, '1');
    assert_eq!(f.app.list().view(), View::Today);
    char_key(&mut f, 'p');
    assert_eq!(f.app.dashboard().project(), Some(f.nudo));
}

#[test]
fn from_today_without_a_home_project_it_opens_the_inbox() {
    let mut f = Fixture::standard()
        .without_home()
        .at_view(View::Today)
        .build();
    char_key(&mut f, 'p');
    assert_eq!(f.app.dashboard().project(), f.app.inbox());
    assert!(f.app.dashboard().is_open());
}

#[test]
fn another_project_is_the_one_the_view_shows() {
    let mut f = fixture();
    f.app.open_view(View::Project(f.other));
    char_key(&mut f, 'p');
    assert_eq!(f.app.dashboard().project(), Some(f.other));
}

#[test]
fn the_footer_lists_the_dashboards_keys_and_no_help() {
    let mut f = opened();
    let screen = f.screen();
    let last = screen.lines().last().unwrap();
    assert!(last.contains("tab") && last.contains("esc"), "{last}");
    assert!(!last.contains('?'), "{last}");
}

#[test]
fn the_help_lists_p() {
    let mut f = fixture();
    f.resize(100, 70);
    char_key(&mut f, '?');
    let screen = f.screen();
    assert!(screen.contains("open the project dashboard"), "{screen}");
}

#[test]
fn snapshot_wide() {
    let mut f = standard(80, 24);
    char_key(&mut f, 'p');
    assert_screen(
        "dashboard_labels",
        "the dashboard open on the Labels tab, empty",
        &mut f,
    );
}

#[test]
fn snapshot_with_another_tab() {
    let mut f = standard(80, 12);
    char_key(&mut f, 'p');
    char_key(&mut f, '3');
    assert_screen(
        "dashboard_factory",
        "the dashboard open on the Factory tab, empty",
        &mut f,
    );
}

#[test]
fn snapshot_narrow_shows_only_the_current_tab() {
    let mut f = standard(32, 12);
    char_key(&mut f, 'p');
    char_key(&mut f, '2');
    assert_screen(
        "dashboard_narrow",
        "the dashboard in a narrow terminal: only the current tab, with its place",
        &mut f,
    );
}
