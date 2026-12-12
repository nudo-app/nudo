//! The project dashboard: opening and closing it, switching tabs, and that it leaves the
//! panels as they were (ADR 0084).

use ratatui::crossterm::event::{MouseButton, MouseEventKind};

use super::screens::{assert_screen, standard};
use super::*;
use crate::tui::app::frame_map::HeaderButton;
use crate::tui::app::{DashboardScope, DashboardTab};
use crate::tui::components::help::Help;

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
fn p_opens_it_on_the_current_project_in_settings() {
    let f = opened();
    assert_eq!(f.app.dashboard().project(), Some(f.nudo));
    assert_eq!(f.app.dashboard().tab(), DashboardTab::Settings);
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
    assert_eq!(seen[5], DashboardTab::Settings, "it wraps around");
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
    char_key(&mut f, '3');
    f.press(KeyCode::Esc);
    char_key(&mut f, 'p');
    assert_eq!(f.app.dashboard().tab(), DashboardTab::Labels);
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

/// Where the last frame drew the dashboard's button for `tab`, its first one if there are two.
fn tab_at(f: &Fixture, tab: usize) -> Option<(u16, u16)> {
    (f.app.frame_map().dashboard_tabs.iter())
        .find(|(_, t)| *t == tab)
        .map(|(area, _)| (area.x, area.y))
}

#[test]
fn the_gear_before_the_projects_name_opens_it() {
    let mut f = fixture();
    let screen = f.screen();
    assert!(screen.starts_with(" ⚙ nudo"), "{screen}");
    let gear = (f.app.frame_map().header.iter())
        .find(|(_, b)| *b == HeaderButton::Dashboard)
        .map(|(area, _)| (area.x, area.y))
        .expect("the gear");
    assert_eq!(gear, (1, 0));
    click(&mut f.app, gear);
    assert_eq!(f.app.dashboard().project(), Some(f.nudo));
}

/// Clicks the gear of the last frame.
fn click_the_gear(f: &mut Fixture) {
    let gear = (f.app.frame_map().header.iter())
        .find(|(_, b)| *b == HeaderButton::Dashboard)
        .map(|(area, _)| (area.x, area.y))
        .expect("the gear");
    click(&mut f.app, gear);
}

#[test]
fn the_gear_shows_in_the_smart_views_and_opens_every_projects_dashboard() {
    for view in [View::Today, View::Upcoming, View::All] {
        let mut f = fixture();
        f.app.set_view(view);
        let screen = f.screen();
        assert!(screen.starts_with(" ⚙ "), "{view:?}: {screen}");
        click_the_gear(&mut f);
        assert_eq!(
            f.app.dashboard().scope(),
            Some(DashboardScope::All),
            "{view:?}"
        );
        assert_eq!(f.app.dashboard().project(), None, "{view:?}");
    }
}

#[test]
fn without_a_home_project_or_an_inbox_the_gear_still_opens_every_projects_dashboard() {
    let mut f = Fixture::standard()
        .without_home()
        .at_view(View::Today)
        .build();
    edit_projects(&mut f.app, |p| {
        p.retain(|p| p.project.kind != ProjectKind::Inbox);
    });
    let screen = f.screen();
    assert!(screen.starts_with(" ⚙ "), "{screen}");
    click_the_gear(&mut f);
    assert_eq!(f.app.dashboard().scope(), Some(DashboardScope::All));
}

#[test]
fn every_projects_dashboard_is_titled_all_and_has_only_the_tabs_that_are_not_of_one_project() {
    let mut f = fixture();
    f.app.set_view(View::Today);
    char_key(&mut f, 'p');
    let screen = f.screen();
    let top: String = screen.lines().take(6).collect::<Vec<_>>().join("\n");
    assert!(top.contains("All"), "{screen}");
    assert!(!top.contains("nudo"), "{screen}");
    for tab in ["Settings", "Stats", "About"] {
        assert!(top.contains(tab), "{tab}: {screen}");
    }
    for tab in ["Labels", "Factory"] {
        assert!(!top.contains(tab), "{tab}: {screen}");
    }
    // The keys and tab go through those three only.
    assert_eq!(f.app.dashboard().tab(), DashboardTab::Settings);
    f.app.handle_key(key(KeyCode::Tab));
    assert_eq!(f.app.dashboard().tab(), DashboardTab::Stats);
    f.app.handle_key(key(KeyCode::Tab));
    assert_eq!(f.app.dashboard().tab(), DashboardTab::About);
    f.app.handle_key(key(KeyCode::Tab));
    assert_eq!(f.app.dashboard().tab(), DashboardTab::Settings);
    char_key(&mut f, '2');
    assert_eq!(f.app.dashboard().tab(), DashboardTab::Stats);
    char_key(&mut f, '3');
    assert_eq!(f.app.dashboard().tab(), DashboardTab::About);
    char_key(&mut f, '4');
    assert_eq!(
        f.app.dashboard().tab(),
        DashboardTab::About,
        "no fourth tab"
    );
}

#[test]
fn a_tab_of_a_project_left_open_shows_settings_in_every_projects_dashboard() {
    let mut f = fixture();
    char_key(&mut f, 'p');
    char_key(&mut f, '4');
    assert_eq!(f.app.dashboard().tab(), DashboardTab::Factory);
    char_key(&mut f, 'p');
    f.app.set_view(View::All);
    char_key(&mut f, 'p');
    assert_eq!(f.app.dashboard().tab(), DashboardTab::Settings);
    // Back in the project, its dashboard opens where it was left.
    char_key(&mut f, 'p');
    f.app.open_view(View::Project(f.nudo));
    char_key(&mut f, 'p');
    assert_eq!(f.app.dashboard().tab(), DashboardTab::Factory);
}

#[test]
fn the_back_button_before_the_title_closes_it() {
    let mut f = opened();
    let screen = f.screen();
    assert!(screen.starts_with(" « nudo"), "{screen}");
    let back = f.app.frame_map().dashboard_close.expect("the button");
    click(&mut f.app, (back.x, back.y));
    assert!(!f.app.dashboard().is_open());
}

#[test]
fn a_click_on_a_tab_shows_it_on_any_of_its_three_lines() {
    let mut f = opened();
    f.screen();
    for (row, tab) in [(0, 2), (1, 4), (2, 0)] {
        let (x, y) = tab_at(&f, tab).expect("the tab");
        click(&mut f.app, (x, y + row));
        assert_eq!(f.app.dashboard().tab(), DashboardTab::ALL[tab]);
        f.screen();
    }
}

#[test]
fn narrow_the_arrows_go_to_the_first_tab_left_out_on_their_side() {
    let mut f = standard(32, 12);
    char_key(&mut f, 'p');
    char_key(&mut f, '2');
    f.screen();
    let tabs = f.app.frame_map().dashboard_tabs.clone();
    let (right, tab) = *tabs.last().unwrap();
    assert_eq!(tab, 3, "the › goes to Settings");
    click(&mut f.app, (right.x, right.y));
    assert_eq!(f.app.dashboard().tab(), DashboardTab::ALL[3]);
    f.screen();
    let (left, tab) = f.app.frame_map().dashboard_tabs[0];
    assert_eq!(tab, 2, "the ‹ goes to Factory");
    click(&mut f.app, (left.x, left.y));
    assert_eq!(f.app.dashboard().tab(), DashboardTab::ALL[2]);
}

#[test]
fn a_modal_over_it_keeps_the_clicks_from_its_tabs_and_its_back_button() {
    let mut f = opened();
    f.screen();
    let tab = tab_at(&f, 3).expect("the tab");
    let back = f.app.frame_map().dashboard_close.expect("the button");
    // A click outside the popup only closes it, as `esc` does.
    f.app.open(Modal::Help(Help::default()));
    click(&mut f.app, tab);
    assert_eq!(*f.app.modal(), Modal::None);
    assert_eq!(f.app.dashboard().tab(), DashboardTab::ALL[0]);
    f.app.open(Modal::Help(Help::default()));
    click(&mut f.app, (back.x, back.y));
    assert_eq!(*f.app.modal(), Modal::None);
    assert!(f.app.dashboard().is_open());
    assert_eq!(f.app.dashboard().tab(), DashboardTab::ALL[0]);
}

#[test]
fn with_icons_the_gear_and_the_back_button_take_their_space_too() {
    let mut f = Fixture::standard().with_icons().build();
    f.screen();
    let (gear, _) = *(f.app.frame_map().header.iter())
        .find(|(_, b)| *b == HeaderButton::Dashboard)
        .expect("the gear");
    assert_eq!((gear.x, gear.width), (1, 2));
    click(&mut f.app, (gear.x + 1, gear.y));
    assert!(f.app.dashboard().is_open());
    f.screen();
    let back = f.app.frame_map().dashboard_close.expect("the button");
    assert_eq!((back.x, back.width), (1, 2));
    click(&mut f.app, (back.x + 1, back.y));
    assert!(!f.app.dashboard().is_open());
}

#[test]
fn the_mouse_elsewhere_is_ignored() {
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
fn from_today_it_opens_every_projects_dashboard() {
    let mut f = fixture();
    char_key(&mut f, '1');
    assert_eq!(f.app.list().view(), View::Today);
    char_key(&mut f, 'p');
    assert!(f.app.dashboard().is_open());
    assert_eq!(f.app.dashboard().scope(), Some(DashboardScope::All));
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
    let last = *without_band_end(&screen).last().unwrap();
    assert!(last.contains("tab") && last.contains("esc"), "{last}");
    assert!(!last.contains('?'), "{last}");
}

#[test]
fn the_help_lists_p() {
    let mut f = fixture();
    f.resize(100, 70);
    char_key(&mut f, '?');
    let screen = f.screen();
    assert!(screen.contains("Dashboard (⚙)"), "{screen}");
}

#[test]
fn snapshot_wide() {
    let mut f = standard(80, 24);
    char_key(&mut f, 'p');
    char_key(&mut f, '3');
    assert_screen(
        "dashboard_labels",
        "the dashboard open on the Labels tab, loading",
        &mut f,
    );
}

#[test]
fn snapshot_narrow_shows_the_tabs_that_fit() {
    let mut f = standard(32, 12);
    char_key(&mut f, 'p');
    char_key(&mut f, '2');
    assert_screen(
        "dashboard_narrow",
        "the dashboard in a narrow terminal: the tabs that fit around the current one, \
         arrows on both sides and its place",
        &mut f,
    );
}

#[test]
fn narrow_on_the_last_tab_it_fills_to_the_left_with_no_arrow_on_the_right() {
    let mut f = standard(32, 12);
    char_key(&mut f, 'p');
    char_key(&mut f, '5');
    let screen = f.screen();
    let tabs = screen.lines().nth(2).unwrap_or_default();
    assert!(
        tabs.contains("‹") && tabs.contains("Factory") && tabs.contains("About"),
        "{screen}"
    );
    assert!(tabs.contains("5/5") && !tabs.contains("›"), "{screen}");
    assert!(!tabs.contains("Labels"), "{screen}");
}

#[test]
fn wide_every_tab_shows_with_no_arrows_or_counter() {
    let mut f = standard(80, 12);
    char_key(&mut f, 'p');
    let screen = f.screen();
    let tabs = screen.lines().nth(2).unwrap_or_default();
    assert!(
        tabs.contains("Labels") && tabs.contains("About"),
        "{screen}"
    );
    assert!(!tabs.contains("‹") && !tabs.contains("1/5"), "{screen}");
}

#[test]
fn a_click_on_the_settings_tab_of_a_remote_server_asks_it_nothing() {
    let mut f = standard(100, 24);
    f.app.set_server_is_local(false);
    f.press(KeyCode::Char('p'));
    f.press(KeyCode::Char('2'));
    assert_eq!(f.app.dashboard().tab(), DashboardTab::Stats);
    f.screen();
    let settings = tab_at(&f, 0).expect("the settings tab");
    assert_eq!(click(&mut f.app, settings), None);
    assert_eq!(f.app.dashboard().tab(), DashboardTab::Settings);
}

#[test]
fn ctrl_p_does_not_close_the_dashboard_as_p_does() {
    use ratatui::crossterm::event::KeyModifiers;
    let mut f = standard(100, 24);
    f.press(KeyCode::Char('p'));
    assert!(f.app.dashboard().is_open());
    f.app
        .handle_key(KeyEvent::new(KeyCode::Char('p'), KeyModifiers::CONTROL));
    assert!(f.app.dashboard().is_open());
}
