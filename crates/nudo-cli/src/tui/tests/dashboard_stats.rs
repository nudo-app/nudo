//! The dashboard's Stats tab: when it asks for the completions, and its cards.

use chrono::{Days, Local};
use nudo_core::api::{CompletionHistory, CompletionSlot};

use super::screens::{assert_screen, standard};
use super::*;
use crate::tui::app::frame_map::HeaderButton;
use crate::tui::app::{DashboardScope, DashboardTab, Stats, StatsState};
use crate::tui::runtime::effect::Load;
use crate::tui::runtime::stats::StatsQuery;

/// `count` completions at noon, `back` days before today.
fn slot(back: u64, count: u32) -> CompletionSlot {
    let noon = local_noon(TODAY) - chrono::TimeDelta::days(i64::try_from(back).unwrap());
    CompletionSlot { start: noon, count }
}

/// The fixture with the Stats tab shown and nothing loaded for it yet.
fn on_stats(width: u16, height: u16) -> Fixture {
    let mut f = standard(width, height);
    f.press(KeyCode::Char('p'));
    assert_eq!(f.press(KeyCode::Char('2')), Some(Effect::Reload));
    f
}

fn ready(f: &mut Fixture, slots: Vec<CompletionSlot>) {
    let stats = Stats::from_history(
        DashboardScope::Project(f.nudo),
        &CompletionHistory { slots },
        &Local,
    );
    f.app.set_stats(StatsState::Ready(stats));
}

#[test]
fn the_cards_show_the_numbers_of_the_project() {
    let mut f = on_stats(80, 24);
    // Today twice, yesterday, and two days ago, and one a month back.
    ready(
        &mut f,
        vec![slot(0, 2), slot(1, 1), slot(2, 1), slot(40, 3)],
    );
    assert_eq!(f.app.today(), day(TODAY));
    assert_screen("dashboard_stats", "the stats tab with its cards", &mut f);
}

#[test]
fn a_wide_screen_shows_the_six_cards() {
    let mut f = on_stats(120, 40);
    ready(&mut f, vec![slot(0, 2), slot(1, 1)]);
    assert_screen(
        "dashboard_stats_wide",
        "the stats tab with six cards",
        &mut f,
    );
}

#[test]
fn the_heatmap_shows_a_year_of_weeks_on_a_wide_screen() {
    let mut f = on_stats(130, 40);
    let slots = (0..300)
        .step_by(3)
        .map(|back| slot(back, 1 + (back % 5) as u32));
    ready(&mut f, slots.collect());
    assert_screen(
        "dashboard_stats_heatmap_wide",
        "the stats tab with a full year heatmap",
        &mut f,
    );
}

#[test]
fn a_short_screen_drops_the_heatmap() {
    let mut f = on_stats(80, 12);
    ready(&mut f, vec![slot(0, 2)]);
    let screen = f.screen();
    assert!(!screen.contains("Mon"), "{screen}");
}

#[test]
fn a_narrow_screen_keeps_only_the_weekly_bars() {
    let mut f = on_stats(44, 30);
    ready(&mut f, vec![slot(0, 2), slot(8, 1)]);
    let screen = f.screen();
    assert!(screen.contains("Per week") && !screen.contains("Per month"));
    assert_screen(
        "dashboard_stats_bars_narrow",
        "the stats tab with only the weekly bars",
        &mut f,
    );
}

#[test]
fn a_project_without_history_has_no_bars_and_a_short_screen_drops_them() {
    let mut f = on_stats(100, 30);
    ready(&mut f, vec![]);
    assert!(!f.screen().contains("Per week"));
    let mut f = on_stats(100, 19);
    ready(&mut f, vec![slot(0, 2)]);
    assert!(!f.screen().contains("Per week"));
}

#[test]
fn a_narrow_screen_drops_the_last_cards() {
    let mut f = on_stats(50, 20);
    ready(&mut f, vec![slot(0, 2)]);
    assert_screen(
        "dashboard_stats_narrow",
        "the stats tab with three cards",
        &mut f,
    );
}

#[test]
fn a_project_without_completions_shows_zeros_and_says_so() {
    let mut f = on_stats(80, 24);
    ready(&mut f, vec![]);
    assert_screen(
        "dashboard_stats_empty",
        "the stats tab of a project with no history",
        &mut f,
    );
}

#[test]
fn before_the_first_answer_it_says_it_is_loading() {
    let mut f = on_stats(80, 24);
    assert_screen(
        "dashboard_stats_loading",
        "the stats tab before the first answer",
        &mut f,
    );
}

#[test]
fn an_old_server_says_to_update_it() {
    let mut f = on_stats(80, 24);
    f.app
        .set_stats(StatsState::Unsupported(DashboardScope::Project(f.nudo)));
    assert_screen(
        "dashboard_stats_unsupported",
        "the stats tab with an old nudod",
        &mut f,
    );
    // It does not ask again every time the tab is shown.
    f.press(KeyCode::Char('1'));
    assert_eq!(f.press(KeyCode::Char('2')), None);
}

#[test]
fn the_overdue_tasks_show_next_to_the_open_ones() {
    let mut f = on_stats(100, 24);
    ready(&mut f, vec![]);
    let nudo = f.nudo;
    edit_projects(&mut f.app, |projects| {
        for p in projects.iter_mut().filter(|p| p.project.id == nudo) {
            p.overdue_tasks = 2;
        }
    });
    ready(&mut f, vec![]);
    let screen = f.screen();
    assert!(screen.contains("· 2 overdue"), "{screen}");
}

#[test]
fn every_way_in_reloads_while_there_is_nothing_to_show() {
    // `p` with the tab kept.
    let mut f = on_stats(80, 24);
    f.press(KeyCode::Esc);
    assert_eq!(f.press(KeyCode::Char('p')), Some(Effect::Reload));
    // `tab` and `shift+tab`.
    f.press(KeyCode::Char('1'));
    assert_eq!(f.press(KeyCode::Tab), Some(Effect::Reload));
    f.press(KeyCode::Char('3'));
    assert_eq!(f.press(KeyCode::BackTab), Some(Effect::Reload));
    // A click on its tab.
    f.press(KeyCode::Char('1'));
    f.screen();
    let at = (f.app.frame_map().dashboard_tabs.iter())
        .find(|(_, t)| *t == DashboardTab::Stats.index(&DashboardTab::ALL))
        .map(|(area, _)| (area.x, area.y))
        .expect("the stats tab");
    assert_eq!(click(&mut f.app, at), Some(Effect::Reload));
    // The gear.
    f.press(KeyCode::Esc);
    f.screen();
    let gear = (f.app.frame_map().header.iter())
        .find(|(_, b)| *b == HeaderButton::Dashboard)
        .map(|(area, _)| (area.x, area.y))
        .expect("the gear");
    assert_eq!(click(&mut f.app, gear), Some(Effect::Reload));
}

#[test]
fn once_loaded_the_entries_do_not_reload() {
    let mut f = on_stats(80, 24);
    ready(&mut f, vec![]);
    f.press(KeyCode::Esc);
    assert_eq!(f.press(KeyCode::Char('p')), None);
    f.press(KeyCode::Char('1'));
    assert_eq!(f.press(KeyCode::Char('2')), None);
}

#[test]
fn another_project_has_nothing_to_show_until_it_is_loaded() {
    let mut f = on_stats(80, 24);
    ready(&mut f, vec![slot(0, 1)]);
    f.press(KeyCode::Esc);
    f.app.set_view(View::Project(f.other));
    assert_eq!(f.press(KeyCode::Char('p')), Some(Effect::Reload));
    assert!(f.screen().contains("Loading"));
}

#[test]
fn only_the_stats_tab_asks_the_server_for_completions() {
    let mut f = standard(80, 24);
    assert_eq!(StatsQuery::of(&f.app), None);
    f.press(KeyCode::Char('p'));
    assert_eq!(StatsQuery::of(&f.app), None);
    let without = Load::of(&f.app);
    f.press(KeyCode::Char('2'));
    assert!(StatsQuery::of(&f.app).is_some());
    assert_ne!(
        Load::of(&f.app),
        without,
        "the reload on Stats carries the request"
    );
    // With the answer in, live events and the day change keep asking.
    ready(&mut f, vec![]);
    assert!(StatsQuery::of(&f.app).is_some());
    f.press(KeyCode::Char('1'));
    assert_eq!(Load::of(&f.app), without);
}

#[test]
fn the_window_starts_before_the_oldest_day_the_tab_draws() {
    let today = day(TODAY);
    let start = Stats::window_start(today);
    assert!(start <= today.checked_sub_days(Days::new(52 * 7)).unwrap());
}

/// The fixture on Today with the dashboard of every project open on its Stats tab.
fn all_on_stats(width: u16, height: u16) -> Fixture {
    let mut f = standard(width, height);
    f.app.set_view(View::Today);
    f.press(KeyCode::Char('p'));
    assert_eq!(f.app.dashboard().scope(), Some(DashboardScope::All));
    assert_eq!(f.press(KeyCode::Char('2')), Some(Effect::Reload));
    f
}

fn ready_all(f: &mut Fixture, slots: Vec<CompletionSlot>) {
    let stats = Stats::from_history(DashboardScope::All, &CompletionHistory { slots }, &Local);
    f.app.set_stats(StatsState::Ready(stats));
}

#[test]
fn every_projects_stats_ask_for_the_completions_of_every_project() {
    let mut f = standard(80, 24);
    f.app.set_view(View::Today);
    f.press(KeyCode::Char('p'));
    assert_eq!(StatsQuery::of(&f.app), None);
    f.press(KeyCode::Char('2'));
    let query = StatsQuery::of(&f.app).expect("the stats tab asks");
    assert_eq!(query, StatsQuery::of(&f.app).unwrap());
    ready_all(&mut f, vec![]);
    // Loaded for All: no new reload when it is shown again.
    f.press(KeyCode::Esc);
    assert_eq!(f.press(KeyCode::Char('p')), None);
}

#[test]
fn every_projects_cards_add_up_the_open_and_the_overdue_tasks() {
    let mut f = all_on_stats(100, 24);
    let open = f.app.view_count(View::All);
    edit_projects(&mut f.app, |projects| {
        for p in projects.iter_mut().take(2) {
            p.overdue_tasks = 2;
        }
    });
    assert_eq!(f.app.overdue_total(), 4);
    // The sidebar's counter of the All view is not touched.
    assert_eq!(f.app.overdue_count(View::All), 0);
    ready_all(&mut f, vec![slot(0, 3)]);
    let screen = f.screen();
    assert!(screen.contains("· 4 overdue"), "{screen}");
    assert!(screen.contains(&open.to_string()), "{screen}");
}

#[test]
fn an_old_server_in_all_does_not_leave_a_project_saying_to_update_it() {
    let mut f = all_on_stats(80, 24);
    f.app
        .set_stats(StatsState::Unsupported(DashboardScope::All));
    assert!(f.screen().contains("update nudod"));
    f.press(KeyCode::Esc);
    f.app.set_view(View::Project(f.nudo));
    assert_eq!(f.press(KeyCode::Char('p')), Some(Effect::Reload));
    assert!(!f.screen().contains("update nudod"));
}

#[test]
fn a_projects_stats_are_not_shown_in_all() {
    let mut f = on_stats(80, 24);
    ready(&mut f, vec![slot(0, 1)]);
    f.press(KeyCode::Esc);
    f.app.set_view(View::Today);
    assert_eq!(f.press(KeyCode::Char('p')), Some(Effect::Reload));
    assert!(f.screen().contains("Loading"));
}

#[test]
fn every_projects_stats_show_the_cards() {
    let mut f = all_on_stats(80, 24);
    ready_all(&mut f, vec![slot(0, 2), slot(1, 1), slot(40, 3)]);
    assert_screen(
        "dashboard_stats_all",
        "the stats tab of every project",
        &mut f,
    );
}

mod es {
    use super::super::language::{run_in_child, speak};
    use super::*;

    #[test]
    fn screens_hold() {
        run_in_child(module_path!(), "es");
    }

    #[test]
    #[ignore = "run by run_in_child, in a process that speaks the language"]
    fn es_dashboard_stats() {
        speak("es");
        let mut f = on_stats(80, 24);
        ready(
            &mut f,
            vec![slot(0, 2), slot(1, 1), slot(2, 1), slot(40, 3)],
        );
        assert_screen(
            "es_dashboard_stats",
            "the stats tab with its cards in Spanish",
            &mut f,
        );
    }
}
