//! The factory view (ADR 0097): `f` or the factory button group the list by stage.

use nudo_core::model::StageId;

use super::labels::give_labels;
use super::*;
use crate::tui::app::LoadState;
use crate::tui::app::frame_map::HeaderButton;
use crate::tui::shared::theme::Theme;

/// Gives each task the stage, reloading as the worker does.
fn stage_tasks(app: &mut App, stages: &[(TaskId, StageId)]) {
    let mut tasks = app.data().tasks().to_vec();
    for (id, stage) in stages {
        tasks.iter_mut().find(|t| t.id == *id).unwrap().stage = Some(*stage);
    }
    set_tasks(app, tasks);
}

fn counts(app: &App) -> Vec<(StageId, usize)> {
    sections(app)
        .into_iter()
        .filter(|(key, _)| *key != SectionKey::FactoryDone)
        .map(|(key, n)| match key {
            SectionKey::Stage(_, stage) => (stage, n),
            other => panic!("not a stage: {other:?}"),
        })
        .collect()
}

fn status(app: &App) -> Option<&str> {
    app.chrome().status().map(|s| s.text.as_str())
}

fn button(app: &App, which: HeaderButton) -> Option<(u16, u16)> {
    app.frame_map()
        .header
        .iter()
        .find(|(_, b)| *b == which)
        .map(|(rect, _)| (rect.x, rect.y))
}

#[test]
fn the_factory_always_shows_the_six_stages_with_zero() {
    let mut f = fixture();
    assert_eq!(f.press(KeyCode::Char('f')), None);
    assert!(f.app.list().factory());
    assert_eq!(
        counts(&f.app),
        StageId::FLOW.iter().map(|s| (*s, 0)).collect::<Vec<_>>()
    );
    assert!(titles(&f.app).is_empty(), "no task has a stage");
    assert!(status(&f.app).is_some_and(|s| s.contains("Factory")));
    // Back to the usual list.
    f.press(KeyCode::Char('f'));
    assert!(!f.app.list().factory());
    assert!(
        sections(&f.app)
            .iter()
            .all(|(k, _)| !matches!(k, SectionKey::Stage(..)))
    );
    assert_eq!(status(&f.app), Some("Usual view"));
}

#[test]
fn tasks_go_in_their_stage_in_the_order_of_the_flow_and_those_without_one_stay_out() {
    let mut f = fixture();
    stage_tasks(
        &mut f.app,
        &[
            (f.late, StageId::IN_PROGRESS),
            (f.today, StageId::IN_PROGRESS),
            (f.later, StageId::OPEN),
        ],
    );
    f.press(KeyCode::Char('f'));
    let counts = counts(&f.app);
    assert_eq!(counts[0], (StageId::OPEN, 1));
    assert_eq!(counts[4], (StageId::IN_PROGRESS, 2));
    assert_eq!(counts.len(), 6);
    // `due today` has a subtask that is in no stage: it is out, with no parent to nest under.
    assert!(!titles(&f.app).contains(&"a subtask".to_string()));
    assert!(!titles(&f.app).contains(&"someday".to_string()));
}

#[test]
fn a_subtask_nests_only_under_a_parent_in_the_same_stage() {
    let mut f = fixture();
    stage_tasks(
        &mut f.app,
        &[
            (f.today, StageId::IN_PROGRESS),
            (f.child, StageId::IN_PROGRESS),
        ],
    );
    f.press(KeyCode::Char('f'));
    assert_eq!(titles(&f.app), ["due today", "  a subtask"]);

    stage_tasks(&mut f.app, &[(f.child, StageId::READY)]);
    assert_eq!(titles(&f.app), ["a subtask", "due today"]);
    let counts = counts(&f.app);
    assert_eq!(counts[3], (StageId::READY, 1));
    assert_eq!(counts[4], (StageId::IN_PROGRESS, 1));
}

#[test]
fn unknown_shows_last_and_only_when_a_task_has_it() {
    let mut f = fixture();
    f.press(KeyCode::Char('f'));
    assert!(counts(&f.app).iter().all(|(s, _)| *s != StageId::UNKNOWN));
    stage_tasks(&mut f.app, &[(f.later, StageId::UNKNOWN)]);
    assert_eq!(counts(&f.app).last(), Some(&(StageId::UNKNOWN, 1)));
    assert_eq!(counts(&f.app).len(), 7);
}

#[test]
fn the_counters_count_after_the_label_filter() {
    let mut f = fixture();
    stage_tasks(
        &mut f.app,
        &[(f.late, StageId::READY), (f.later, StageId::READY)],
    );
    give_labels(&mut f.app, f.late, &[("bug", "ff0000")]);
    f.press(KeyCode::Char('f'));
    assert_eq!(counts(&f.app)[3], (StageId::READY, 2));
    f.press(KeyCode::Char('l'));
    type_text(&mut f.app, "bug");
    f.press(KeyCode::Down);
    f.press(KeyCode::Tab);
    f.press(KeyCode::Enter);
    assert_eq!(counts(&f.app)[3], (StageId::READY, 1));
    assert_eq!(counts(&f.app)[0], (StageId::OPEN, 0));
}

#[test]
fn the_selection_walks_the_empty_headers_and_folding_one_changes_nothing_else() {
    let mut f = fixture();
    f.press(KeyCode::Char('f'));
    assert_eq!(f.app.list().selected(), 0);
    f.press(KeyCode::Down);
    assert_eq!(f.app.list().selected(), 1);
    let before = f.app.rows().len();
    f.press(KeyCode::Enter);
    assert_eq!(
        f.app.rows().len(),
        before,
        "an empty section has nothing to hide"
    );
    assert!(f.app.selected_task().is_none());
}

#[test]
fn the_detail_keeps_the_open_task_when_the_selection_rests_on_a_header() {
    let mut f = fixture();
    stage_tasks(&mut f.app, &[(f.today, StageId::IN_PROGRESS)]);
    select(&mut f.app, f.today);
    f.press(KeyCode::Right);
    f.press(KeyCode::Left);
    assert!(f.app.open_task().is_some());
    f.press(KeyCode::Char('f'));
    assert_eq!(f.app.selected_task().map(|t| t.id), Some(f.today));
    f.press(KeyCode::Up);
    assert!(f.app.selected_task().is_none(), "the header is selected");
    assert_eq!(f.app.open_task().map(|t| t.id), Some(f.today));
}

#[test]
fn the_button_switches_the_factory_and_the_completed_and_search_buttons_go_while_it_is_on() {
    let mut f = fixture();
    render(&mut f.app, 100, 20);
    assert!(button(&f.app, HeaderButton::CycleDone).is_some());
    let spot = button(&f.app, HeaderButton::Factory).expect("the button");
    assert_eq!(click(&mut f.app, spot), None);
    assert!(f.app.list().factory());
    render(&mut f.app, 100, 20);
    assert!(button(&f.app, HeaderButton::CycleDone).is_none());
    assert!(button(&f.app, HeaderButton::FilterLabels).is_some());
    assert!(button(&f.app, HeaderButton::Search).is_none());
    let spot = button(&f.app, HeaderButton::Factory).expect("the button");
    click(&mut f.app, spot);
    assert!(!f.app.list().factory());
    render(&mut f.app, 100, 20);
    assert!(button(&f.app, HeaderButton::CycleDone).is_some());
    assert!(button(&f.app, HeaderButton::Search).is_some());
}

#[test]
fn the_button_is_a_factory_icon_with_icons_and_its_name_without() {
    let factory_rect = |f: &Fixture| {
        f.app
            .frame_map()
            .header
            .iter()
            .find(|(_, b)| *b == HeaderButton::Factory)
            .map(|(r, _)| *r)
    };
    let mut f = Fixture::standard().with_icons().build();
    let screen = render(&mut f.app, 100, 20);
    assert!(screen.contains("\u{f275} [f]"), "{screen}");
    assert_eq!(factory_rect(&f).map(|r| r.width), Some(5));

    let mut f = Fixture::standard().build();
    let screen = render(&mut f.app, 100, 20);
    assert!(screen.contains(" factory "), "{screen}");
    assert_eq!(factory_rect(&f).map(|r| r.width), Some(9));
}

#[test]
fn with_icons_each_button_has_its_key_and_a_bit_of_line_before_the_next() {
    let mut f = Fixture::standard().with_icons().build();
    let screen = render(&mut f.app, 100, 20);
    assert!(
        screen.contains("\u{f275} [f] ─ \u{f046} [c] ─ \u{f02b} [l] ─ \u{f002} [s]"),
        "{screen}"
    );
}

#[test]
fn with_the_key_hints_off_the_buttons_have_no_key() {
    let mut f = Fixture::standard().with_icons().build();
    f.app.set_key_hints(false);
    let screen = render(&mut f.app, 100, 20);
    assert!(!screen.contains("[f]"), "{screen}");
    assert!(screen.contains("\u{f275}  ─ \u{f046}"), "{screen}");
}

#[test]
fn when_the_keys_do_not_fit_they_go_before_the_buttons() {
    let mut f = Fixture::standard().with_icons().with_sidebar(false).build();
    let screen = render(&mut f.app, 30, 14);
    assert!(!screen.contains("[f]"), "{screen}");
    assert!(screen.contains("\u{f275}"), "{screen}");
    assert!(screen.contains("\u{f002}"), "{screen}");
}

#[test]
fn the_factory_has_no_search_and_ends_the_one_under_way() {
    let mut f = fixture();
    stage_tasks(&mut f.app, &[(f.today, StageId::IN_PROGRESS)]);
    f.press(KeyCode::Char('3'));
    searched_for(&mut f, "d");
    assert_eq!(f.app.search().filter(), "d");
    f.press(KeyCode::Char('f'));
    assert_eq!(f.app.search().filter(), "", "turning it on ends the search");
    assert!(
        sections(&f.app)
            .iter()
            .any(|(k, _)| matches!(k, SectionKey::Stage(..)))
    );
    // Neither key opens the search, and the footer does not offer it.
    for key in ['s', '/'] {
        assert_eq!(f.press(KeyCode::Char(key)), None);
        assert_eq!(*f.app.modal(), Modal::None);
    }
    let hints = view::hints::footer_hints(f.app.hint_context(true));
    assert!(hints.iter().all(|(key, _)| *key != "s"), "{hints:?}");
    // Off again, the search is back.
    f.press(KeyCode::Char('f'));
    f.press(KeyCode::Char('s'));
    assert!(matches!(f.app.modal(), Modal::Input(_)));
}

#[test]
fn the_factory_does_not_load_older_completed_tasks() {
    let mut f = fixture();
    f.show_done(CompletedFilter::All);
    set_older(&mut f.app, older(500, &[(f.nudo, 500)]));
    assert!(f.app.near_the_end(), "the usual list asks for more");
    f.press(KeyCode::Char('f'));
    assert!(!f.app.near_the_end());
}

#[test]
fn the_factory_is_remembered_by_the_app_and_loading_wins_over_the_headers() {
    let mut f = fixture();
    f.app.set_factory(true);
    assert!(f.app.list().factory());
    f.app.set_load_state(LoadState::Loading);
    let screen = render(&mut f.app, 100, 20);
    assert!(screen.contains("Loading"), "{screen}");
    assert!(!screen.contains("open  0"), "{screen}");
    f.app.set_load_state(LoadState::Ready);
    let screen = render(&mut f.app, 100, 20);
    assert!(screen.contains("open  0"), "{screen}");
}

#[test]
fn every_header_has_the_same_neutral_color() {
    let mut f = fixture();
    f.press(KeyCode::Char('f'));
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(100, 20)).unwrap();
    draw(&mut terminal, &mut f.app);
    let buffer = terminal.backend().buffer();
    let neutral = Theme::default().soft_text();
    for title in ["open", "in progress", "needs input"] {
        let (x, y) = spot(&buffer_text(buffer), title);
        assert_eq!(buffer[(x, y)].fg, neutral, "{title}");
    }
}

/// Completes the tasks as the server does: the stage goes and `completed_from` keeps it.
fn complete_from(app: &mut App, done: &[(TaskId, Option<StageId>, &str)]) {
    let mut tasks = app.data().tasks().to_vec();
    for (id, from, day) in done {
        let task = tasks.iter_mut().find(|t| t.id == *id).unwrap();
        task.stage = None;
        task.completed_from = *from;
        task.completed_at = Some(crate::tui::tests::fixture::local_noon(day));
    }
    set_tasks(app, tasks);
}

fn done_section(app: &App) -> Option<usize> {
    sections(app)
        .into_iter()
        .find(|(key, _)| *key == SectionKey::FactoryDone)
        .map(|(_, n)| n)
}

#[test]
fn the_completed_section_is_the_last_and_lists_what_was_finished_in_the_factory() {
    let mut f = fixture();
    f.press(KeyCode::Char('f'));
    assert_eq!(done_section(&f.app), Some(0), "seeded");
    assert_eq!(sections(&f.app).last().unwrap().0, SectionKey::FactoryDone);

    complete_from(
        &mut f.app,
        &[
            (f.late, Some(StageId::IN_PROGRESS), "2026-10-18"),
            (f.later, Some(StageId::ON_REVIEW), "2026-10-19"),
        ],
    );
    assert_eq!(done_section(&f.app), Some(2));
    assert_eq!(sections(&f.app).last().unwrap().0, SectionKey::FactoryDone);
    assert_eq!(
        titles(&f.app),
        ["next week", "late one"],
        "the latest first"
    );
    let screen = render(&mut f.app, 100, 30);
    assert!(screen.contains("Completed"), "{screen}");
}

#[test]
fn what_was_completed_from_another_stage_or_from_none_stays_out() {
    let mut f = fixture();
    f.press(KeyCode::Char('f'));
    complete_from(
        &mut f.app,
        &[
            (f.late, Some(StageId::NEEDS_INPUT), "2026-10-19"),
            (f.later, Some(StageId::READY), "2026-10-19"),
            (f.today, Some(StageId::OPEN), "2026-10-19"),
            (f.child, Some(StageId::PREPARING), "2026-10-19"),
        ],
    );
    assert_eq!(done_section(&f.app), Some(0));
    assert_eq!(titles(&f.app), Vec::<String>::new());
    // An old server sends no `completed_from`.
    complete_from(&mut f.app, &[(f.late, None, "2026-10-19")]);
    assert_eq!(done_section(&f.app), Some(0));
    complete_from(
        &mut f.app,
        &[(f.late, Some(StageId::ON_REVIEW), "2026-10-19")],
    );
    assert_eq!(done_section(&f.app), Some(1));
}

#[test]
fn the_day_before_yesterday_is_out_even_if_loaded_and_the_filter_does_not_matter() {
    for done in [
        CompletedFilter::Hidden,
        CompletedFilter::Today,
        CompletedFilter::Recent,
        CompletedFilter::All,
    ] {
        let mut f = fixture();
        f.show_done(done);
        f.press(KeyCode::Char('f'));
        complete_from(
            &mut f.app,
            &[
                (f.late, Some(StageId::IN_PROGRESS), "2026-10-17"),
                (f.later, Some(StageId::IN_PROGRESS), "2026-10-18"),
            ],
        );
        assert_eq!(done_section(&f.app), Some(1), "{done:?}");
        assert_eq!(titles(&f.app), ["next week"], "{done:?}");
    }
}

#[test]
fn a_reopened_task_leaves_the_section() {
    let mut f = fixture();
    f.press(KeyCode::Char('f'));
    complete_from(
        &mut f.app,
        &[(f.late, Some(StageId::IN_PROGRESS), "2026-10-19")],
    );
    assert_eq!(done_section(&f.app), Some(1));
    let mut tasks = f.app.data().tasks().to_vec();
    let task = tasks.iter_mut().find(|t| t.id == f.late).unwrap();
    task.completed_at = None;
    task.completed_from = None;
    set_tasks(&mut f.app, tasks);
    assert_eq!(done_section(&f.app), Some(0));
    assert!(!titles(&f.app).contains(&"late one".to_string()));
}
