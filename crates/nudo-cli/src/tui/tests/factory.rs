//! The factory view (ADR 0097): `f` or the factory button group the list by stage.

use chrono::Utc;
use nudo_core::model::{ProjectId, StageDef, StageId};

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
fn an_empty_factory_shows_only_the_completed_section() {
    let mut f = fixture();
    assert_eq!(f.press(KeyCode::Char('f')), None);
    assert!(f.app.list().factory());
    assert!(counts(&f.app).is_empty(), "no stage has a task");
    assert_eq!(sections(&f.app), [(SectionKey::FactoryDone, 0)]);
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
    assert_eq!(
        counts,
        [(StageId::OPEN, 1), (StageId::IN_PROGRESS, 2)],
        "only the stages with a task"
    );
    // `due today` has a subtask that is in no stage: it is out, with no parent to nest under.
    assert!(!titles(&f.app).contains(&"a subtask".to_string()));
    assert!(!titles(&f.app).contains(&"someday".to_string()));
}

/// Gives each task the time it entered its stage, reloading as the worker does.
fn entered(app: &mut App, marks: &[(TaskId, Option<&str>)]) {
    let mut tasks = app.data().tasks().to_vec();
    for (id, at) in marks {
        tasks
            .iter_mut()
            .find(|t| t.id == *id)
            .unwrap()
            .stage_entered_at = at.map(|at| at.parse().unwrap());
    }
    set_tasks(app, tasks);
}

#[test]
fn a_stage_lists_its_tasks_by_entry_the_last_one_in_first() {
    let mut f = fixture();
    let mut tasks = f.app.data().tasks().to_vec();
    let unmarked = task("unmarked", f.nudo, None, None);
    let unmarked_id = unmarked.id;
    tasks.push(unmarked);
    set_tasks(&mut f.app, tasks);
    stage_tasks(
        &mut f.app,
        &[
            (f.late, StageId::IN_PROGRESS),
            (f.today, StageId::IN_PROGRESS),
            (f.later, StageId::IN_PROGRESS),
            (unmarked_id, StageId::IN_PROGRESS),
        ],
    );
    entered(
        &mut f.app,
        &[
            (f.late, Some("2026-10-14T10:00:00Z")),
            (f.today, Some("2026-10-16T10:00:00Z")),
            (f.later, Some("2026-10-15T10:00:00Z")),
            // No mark, like a task from an older server: last.
            (unmarked_id, None),
        ],
    );
    f.press(KeyCode::Char('f'));
    assert_eq!(
        titles(&f.app),
        ["due today", "next week", "late one", "unmarked"]
    );

    // Editing a task changes its `updated_at` and nothing about its place.
    let mut tasks = f.app.data().tasks().to_vec();
    tasks
        .iter_mut()
        .find(|t| t.id == f.late)
        .unwrap()
        .updated_at = Utc::now();
    set_tasks(&mut f.app, tasks);
    assert_eq!(
        titles(&f.app),
        ["due today", "next week", "late one", "unmarked"]
    );

    // Entering the stage again puts it first.
    entered(&mut f.app, &[(f.late, Some("2026-10-17T10:00:00Z"))]);
    assert_eq!(
        titles(&f.app),
        ["late one", "due today", "next week", "unmarked"]
    );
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
    assert_eq!(counts, [(StageId::READY, 1), (StageId::IN_PROGRESS, 1)]);
}

#[test]
fn unknown_shows_last_and_only_when_a_task_has_it() {
    let mut f = fixture();
    f.press(KeyCode::Char('f'));
    assert!(counts(&f.app).iter().all(|(s, _)| *s != StageId::UNKNOWN));
    stage_tasks(&mut f.app, &[(f.later, StageId::UNKNOWN)]);
    assert_eq!(counts(&f.app).last(), Some(&(StageId::UNKNOWN, 1)));
    assert_eq!(counts(&f.app).len(), 1);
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
    assert_eq!(counts(&f.app), [(StageId::READY, 2)]);
    f.press(KeyCode::Char('l'));
    type_text(&mut f.app, "bug");
    f.press(KeyCode::Down);
    f.press(KeyCode::Tab);
    f.press(KeyCode::Enter);
    assert_eq!(counts(&f.app), [(StageId::READY, 1)]);
}

#[test]
fn the_selection_walks_the_empty_header_and_folding_it_changes_nothing_else() {
    let mut f = fixture();
    stage_tasks(&mut f.app, &[(f.today, StageId::IN_PROGRESS)]);
    f.press(KeyCode::Char('f'));
    assert_eq!(f.app.selected_task().map(|t| t.id), Some(f.today));
    f.press(KeyCode::Down);
    assert_eq!(f.app.list().selected(), 2, "the empty Completed header");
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
fn the_button_switches_the_factory_and_the_search_button_goes_while_it_is_on() {
    let mut f = fixture();
    render(&mut f.app, 100, 20);
    assert!(button(&f.app, HeaderButton::CycleDone).is_some());
    let spot = button(&f.app, HeaderButton::Factory).expect("the button");
    assert_eq!(click(&mut f.app, spot), None);
    assert!(f.app.list().factory());
    render(&mut f.app, 100, 20);
    assert!(button(&f.app, HeaderButton::CycleDone).is_some());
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
    let hints = view::hints::footer_hints(f.app.hint_context());
    assert!(hints.iter().all(|(key, _)| *key != "s"), "{hints:?}");
    // Off again, the search is back.
    f.press(KeyCode::Char('f'));
    f.press(KeyCode::Char('s'));
    assert!(matches!(f.app.modal(), Modal::Input(_)));
}

#[test]
fn the_factory_adds_no_tasks_but_still_adds_subtasks_from_the_detail() {
    let mut f = fixture();
    stage_tasks(&mut f.app, &[(f.today, StageId::IN_PROGRESS)]);
    f.press(KeyCode::Char('f'));
    assert_eq!(f.press(KeyCode::Char('a')), None);
    assert_eq!(*f.app.modal(), Modal::None);
    let hints = view::hints::footer_hints(f.app.hint_context());
    assert!(hints.iter().all(|(key, _)| *key != "a"), "{hints:?}");
    // From the open detail the draft goes in the detail, as a subtask.
    select(&mut f.app, f.today);
    f.press(KeyCode::Right);
    assert_eq!(f.app.focus(), Focus::Detail);
    f.press(KeyCode::Char('a'));
    assert!(
        matches!(
            f.app.modal(),
            Modal::Input(input) if matches!(
                input.kind,
                InputKind::Add { parent: Some(p), .. } if p == f.today
            )
        ),
        "{:?}",
        f.app.modal()
    );
    // Off again, the list adds tasks.
    f.press(KeyCode::Esc);
    f.press(KeyCode::Char('f'));
    f.press(KeyCode::Left);
    assert_eq!(f.app.focus(), Focus::List);
    let hints = view::hints::footer_hints(f.app.hint_context());
    assert!(hints.iter().any(|(key, _)| *key == "a"), "{hints:?}");
    f.press(KeyCode::Char('a'));
    assert!(matches!(
        f.app.modal(),
        Modal::Input(input) if matches!(input.kind, InputKind::Add { parent: None, .. })
    ));
}

#[test]
fn the_factory_loads_older_completed_tasks_with_all() {
    let mut f = fixture();
    set_older(&mut f.app, older(500, &[(f.nudo, 500)]));
    f.press(KeyCode::Char('f'));
    assert!(!f.app.near_the_end(), "not with the default filter");
    f.show_done(CompletedFilter::All);
    assert!(f.app.near_the_end(), "the factory asks for more too");
}

#[test]
fn the_factory_is_remembered_by_the_app_and_loading_wins_over_the_headers() {
    let mut f = fixture();
    f.app.set_factory(true);
    assert!(f.app.list().factory());
    f.app.set_load_state(LoadState::Loading);
    let screen = render(&mut f.app, 100, 20);
    assert!(screen.contains("Loading"), "{screen}");
    assert!(!screen.contains("Completed"), "{screen}");
    f.app.set_load_state(LoadState::Ready);
    let screen = render(&mut f.app, 100, 20);
    assert!(screen.contains("Completed"), "{screen}");
}

#[test]
fn every_header_has_the_same_neutral_color() {
    let mut f = fixture();
    stage_tasks(
        &mut f.app,
        &[
            (f.late, StageId::OPEN),
            (f.today, StageId::IN_PROGRESS),
            (f.later, StageId::NEEDS_INPUT),
        ],
    );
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

#[test]
fn the_factory_button_takes_the_link_colour_while_the_view_is_on() {
    let mut f = fixture();
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(100, 20)).unwrap();
    draw(&mut terminal, &mut f.app);
    let (x, y) = button(&f.app, HeaderButton::Factory).expect("the factory button");
    let theme = Theme::default();
    assert_eq!(terminal.backend().buffer()[(x, y)].fg, theme.accent());
    f.press(KeyCode::Char('f'));
    draw(&mut terminal, &mut f.app);
    let (x, y) = button(&f.app, HeaderButton::Factory).expect("the factory button");
    assert_eq!(terminal.backend().buffer()[(x, y)].fg, theme.link_color());
    assert_ne!(theme.link_color(), theme.accent());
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
    f.show_done(CompletedFilter::Recent);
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
            (f.child, Some(StageId::PLANNING), "2026-10-19"),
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
fn the_completed_section_follows_c() {
    // Finished the day before yesterday, yesterday and today.
    let table = [
        (CompletedFilter::Today, vec!["due today"]),
        (CompletedFilter::Recent, vec!["due today", "next week"]),
        (
            CompletedFilter::All,
            vec!["due today", "next week", "late one"],
        ),
        (CompletedFilter::Hidden, vec![]),
    ];
    for (done, expected) in table {
        let mut f = fixture();
        f.show_done(done);
        f.press(KeyCode::Char('f'));
        complete_from(
            &mut f.app,
            &[
                (f.late, Some(StageId::IN_PROGRESS), "2026-10-17"),
                (f.later, Some(StageId::IN_PROGRESS), "2026-10-18"),
                (f.today, Some(StageId::IN_PROGRESS), "2026-10-19"),
            ],
        );
        assert_eq!(titles(&f.app), expected, "{done:?}");
    }
}

#[test]
fn hidden_drops_the_factory_completed_section() {
    let mut f = fixture();
    f.show_done(CompletedFilter::Recent);
    f.press(KeyCode::Char('f'));
    assert_eq!(done_section(&f.app), Some(0), "seeded");
    f.show_done(CompletedFilter::Hidden);
    assert_eq!(done_section(&f.app), None);
    f.show_done(CompletedFilter::Today);
    assert_eq!(done_section(&f.app), Some(0));
}

#[test]
fn the_header_shows_the_completed_filter_in_the_factory() {
    let mut f = fixture();
    f.show_done(CompletedFilter::All);
    f.press(KeyCode::Char('f'));
    let screen = render(&mut f.app, 100, 20);
    assert!(screen.contains("done: all"), "{screen}");
    f.show_done(CompletedFilter::Hidden);
    let screen = render(&mut f.app, 100, 20);
    assert!(!screen.contains("done: all"), "{screen}");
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

/// A stage a project defines itself, `name` and all.
fn stage(id: &str, name: Option<&str>, rgb: &str) -> StageDef {
    StageDef {
        id: StageId::parse(id).unwrap(),
        name: name.map(Into::into),
        color: rgb.parse().unwrap(),
        color_light: None,
        blink: false,
        tone: None,
    }
}

/// Gives each project the stages `stages` says, as the server sends them, keyed by name.
fn set_stages(app: &mut App, stages: &[(&str, Vec<StageDef>)]) {
    edit_projects(app, |projects| {
        for p in projects {
            if let Some((_, defs)) = stages.iter().find(|(name, _)| *name == p.project.name) {
                p.project.stages.clone_from(defs);
            }
        }
    });
}

fn section_titles(app: &App) -> Vec<String> {
    app.rows()
        .iter()
        .filter_map(|r| match r {
            Row::Section { title, .. } => Some(title.clone()),
            Row::Task { .. } => None,
        })
        .collect()
}

/// Adds a task in each of `stages` to `project`, as the stages need a task to show.
fn fill(app: &mut App, project: ProjectId, stages: &[&str]) {
    let mut tasks = app.data().tasks().to_vec();
    for id in stages {
        let mut added = task(&format!("{id} task"), project, None, None);
        added.stage = Some(StageId::parse(id).unwrap());
        tasks.push(added);
    }
    set_tasks(app, tasks);
}

fn stage_ids(app: &App) -> Vec<String> {
    counts(app)
        .into_iter()
        .map(|(stage, _)| stage.to_string())
        .collect()
}

#[test]
fn data_gives_the_definition_a_project_has_of_a_stage_and_none_for_one_it_lacks() {
    let mut f = fixture();
    let qa = stage("qa", Some("QA"), "ff00ff");
    let mut with_qa = StageDef::MANDATORY.to_vec();
    with_qa.push(qa.clone());
    set_stages(&mut f.app, &[("nudo", with_qa)]);
    let data = f.app.data();
    assert_eq!(data.stage_def(f.nudo, qa.id), Some(&qa));
    assert_eq!(data.stage_def(f.other, qa.id), None, "another project's");
    assert_eq!(
        data.stage_def(f.other, StageId::READY).map(|d| d.id),
        Some(StageId::READY),
        "a server that sends none means the six"
    );
    assert_eq!(data.stage_def(f.nudo, StageId::READY), None);
    assert_eq!(data.stage_def(f.nudo, StageId::UNKNOWN), None);
    assert_eq!(data.stage_def(ProjectId::now_v7(), StageId::OPEN), None);
}

#[test]
fn the_sections_are_the_union_of_the_visible_projects_stages_in_sidebar_order() {
    let mut f = fixture();
    let mandatory = StageDef::MANDATORY.to_vec();
    let mut nudo = mandatory.clone();
    nudo.extend([stage("qa", None, "ff00ff"), StageDef::TEMPLATE[1].clone()]);
    let mut other = mandatory.clone();
    other.push(StageDef::TEMPLATE[0].clone());
    // The inbox comes first in the sidebar and has no factory: its mandatory ones only.
    set_stages(
        &mut f.app,
        &[("Inbox", mandatory), ("nudo", nudo), ("other", other)],
    );
    fill(&mut f.app, f.nudo, &["open", "needs-input", "qa", "ready"]);
    fill(&mut f.app, f.other, &["open", "needs-input", "planning"]);
    f.app.open_view(View::All);
    f.press(KeyCode::Char('f'));
    assert_eq!(
        stage_ids(&f.app),
        ["open", "needs-input", "qa", "ready", "planning"],
        "the view of every project"
    );
    // A project's view has only that project's.
    f.app.open_view(View::Project(f.nudo));
    assert_eq!(stage_ids(&f.app), ["open", "needs-input", "qa", "ready"]);
    f.app.open_view(View::Project(f.other));
    assert_eq!(stage_ids(&f.app), ["open", "needs-input", "planning"]);
}

#[test]
fn a_stage_no_visible_project_has_follows_the_union_and_unknown_is_last() {
    let mut f = fixture();
    let mandatory = StageDef::MANDATORY.to_vec();
    // Only the view of some project with a factory is the factory view (ADR 0128).
    let mut other = mandatory.clone();
    other.push(stage("qa", None, "ff00ff"));
    set_stages(
        &mut f.app,
        &[
            ("Inbox", mandatory.clone()),
            ("nudo", mandatory),
            ("other", other),
        ],
    );
    let (qa, zeta) = (
        StageId::parse("qa").unwrap(),
        StageId::parse("zeta").unwrap(),
    );
    stage_tasks(
        &mut f.app,
        &[(f.late, StageId::UNKNOWN), (f.today, zeta), (f.later, qa)],
    );
    fill(&mut f.app, f.nudo, &["open", "needs-input"]);
    f.app.open_view(View::All);
    f.press(KeyCode::Char('f'));
    assert_eq!(
        stage_ids(&f.app),
        ["open", "needs-input", "qa", "zeta", "unknown"]
    );
}

#[test]
fn the_first_project_to_have_a_stage_names_it() {
    let mut f = fixture();
    let (mut first, mut second) = (StageDef::MANDATORY.to_vec(), StageDef::MANDATORY.to_vec());
    first[0].name = Some("Backlog".into());
    second[0].name = Some("Todo".into());
    second[1].name = Some("Stuck".into());
    second.push(stage("qa", None, "ff00ff"));
    set_stages(
        &mut f.app,
        &[
            ("Inbox", first),
            ("nudo", second.clone()),
            ("other", second),
        ],
    );
    fill(&mut f.app, f.nudo, &["open", "needs-input"]);
    f.app.open_view(View::All);
    f.press(KeyCode::Char('f'));
    // The first project's definition wins whole: its `needs-input` has no name, so the
    // later project's `Stuck` does not show.
    assert_eq!(&section_titles(&f.app)[..2], ["Backlog", "needs input"]);
    // In nudo's view, the name nudo gave.
    f.app.open_view(View::Project(f.nudo));
    assert_eq!(&section_titles(&f.app)[..2], ["Todo", "Stuck"]);
}

#[test]
fn a_project_without_a_factory_has_no_factory_button_and_f_says_how_to_set_one_up() {
    let mut f = fixture();
    set_stages(&mut f.app, &[("nudo", StageDef::MANDATORY.to_vec())]);
    f.app.open_view(View::Project(f.nudo));
    render(&mut f.app, 120, 30);
    assert_eq!(button(&f.app, HeaderButton::Factory), None);
    assert!(button(&f.app, HeaderButton::CycleDone).is_some());
    assert!(button(&f.app, HeaderButton::Search).is_some());
    f.app.set_filter("a".into());
    f.press(KeyCode::Char('f'));
    assert!(!f.app.list().factory_wanted());
    assert_eq!(f.app.search().filter(), "a", "the search goes on");
    assert!(status(&f.app).is_some_and(|s| s.contains("p › 4 Factory")));
    // With a factory the button is there.
    f.app.open_view(View::Project(f.other));
    render(&mut f.app, 120, 30);
    assert!(button(&f.app, HeaderButton::Factory).is_some());
}

#[test]
fn switching_to_a_project_without_a_factory_shows_the_tasks_and_coming_back_shows_the_factory_again()
 {
    let mut f = fixture();
    set_stages(&mut f.app, &[("nudo", StageDef::MANDATORY.to_vec())]);
    f.app.open_view(View::Project(f.other));
    f.press(KeyCode::Char('f'));
    assert!(f.app.list().factory());
    f.app.open_view(View::Project(f.nudo));
    assert!(!f.app.list().factory());
    assert!(f.app.list().factory_wanted());
    f.app.open_view(View::Project(f.other));
    assert!(f.app.list().factory());
    assert!(f.app.list().factory_wanted());
}

#[test]
fn the_global_views_have_the_button_when_some_project_has_a_factory() {
    let mut f = fixture();
    let mandatory = StageDef::MANDATORY.to_vec();
    f.app.open_view(View::All);
    render(&mut f.app, 120, 30);
    assert!(button(&f.app, HeaderButton::Factory).is_some());
    set_stages(
        &mut f.app,
        &[
            ("Inbox", mandatory.clone()),
            ("nudo", mandatory.clone()),
            ("other", mandatory),
        ],
    );
    render(&mut f.app, 120, 30);
    assert_eq!(button(&f.app, HeaderButton::Factory), None);
    f.press(KeyCode::Char('f'));
    assert!(!f.app.list().factory_wanted());
    assert!(status(&f.app).is_some_and(|s| s.contains("No project has a factory")));
}

#[test]
fn the_inbox_alone_has_no_factory_button() {
    let mut f = fixture();
    let inbox = f
        .app
        .data()
        .projects()
        .iter()
        .find(|p| p.project.kind == nudo_core::model::ProjectKind::Inbox)
        .map(|p| p.project.id)
        .unwrap();
    set_stages(&mut f.app, &[("Inbox", StageDef::MANDATORY.to_vec())]);
    f.app.open_view(View::Project(inbox));
    render(&mut f.app, 120, 30);
    assert_eq!(button(&f.app, HeaderButton::Factory), None);
}

#[test]
fn setting_up_or_removing_the_factory_while_open_switches_the_view() {
    let mut f = fixture();
    set_stages(&mut f.app, &[("nudo", StageDef::MANDATORY.to_vec())]);
    f.app.open_view(View::Project(f.nudo));
    f.app.set_factory(true);
    assert!(!f.app.list().factory());
    let mut with_template = StageDef::MANDATORY.to_vec();
    with_template.extend(StageDef::TEMPLATE);
    set_stages(&mut f.app, &[("nudo", with_template)]);
    assert!(f.app.list().factory());
    set_stages(&mut f.app, &[("nudo", StageDef::MANDATORY.to_vec())]);
    assert!(!f.app.list().factory());
    assert!(f.app.list().factory_wanted());
}

#[test]
fn entering_a_factory_ends_the_search_under_way() {
    let mut f = fixture();
    set_stages(&mut f.app, &[("nudo", StageDef::MANDATORY.to_vec())]);
    f.app.open_view(View::Project(f.nudo));
    f.app.set_factory(true);
    f.app.set_filter("a".into());
    assert_eq!(f.app.search().filter(), "a");
    f.app.open_view(View::Project(f.other));
    assert!(f.app.list().factory());
    assert_eq!(f.app.search().filter(), "");
}

#[test]
fn the_pill_of_a_task_takes_the_name_of_its_project_and_a_stage_that_blinks_wakes_the_loop() {
    let mut f = fixture();
    let mut defs = StageDef::MANDATORY.to_vec();
    let mut qa = stage("qa", Some("Checking"), "ff00ff");
    qa.blink = true;
    defs.push(qa);
    set_stages(&mut f.app, &[("nudo", defs)]);
    stage_tasks(&mut f.app, &[(f.today, StageId::parse("qa").unwrap())]);
    f.app.open_view(View::Project(f.nudo));
    let now = std::time::Instant::now();
    assert!(f.app.blink_wait(now).is_some(), "a stage that blinks");
    let screen = render(&mut f.app, 120, 30);
    assert!(screen.contains("Checking"), "{screen}");
    // Without the stage in the project, nothing blinks.
    set_stages(&mut f.app, &[("nudo", StageDef::MANDATORY.to_vec())]);
    assert!(f.app.blink_wait(now).is_none());
}

#[test]
fn a_stage_that_empties_goes_and_comes_back_in_its_place() {
    let mut f = fixture();
    stage_tasks(
        &mut f.app,
        &[
            (f.late, StageId::OPEN),
            (f.today, StageId::IN_PROGRESS),
            (f.later, StageId::READY),
        ],
    );
    f.press(KeyCode::Char('f'));
    assert_eq!(stage_ids(&f.app), ["open", "ready", "in-progress"]);
    complete_from(&mut f.app, &[(f.later, Some(StageId::READY), "2026-10-19")]);
    assert_eq!(stage_ids(&f.app), ["open", "in-progress"]);
    let mut tasks = f.app.data().tasks().to_vec();
    let reopened = tasks.iter_mut().find(|t| t.id == f.later).unwrap();
    reopened.completed_at = None;
    reopened.stage = Some(StageId::READY);
    set_tasks(&mut f.app, tasks);
    assert_eq!(stage_ids(&f.app), ["open", "ready", "in-progress"]);
}

#[test]
fn a_single_stage_keeps_its_header_with_c_hidden() {
    let mut f = fixture();
    f.show_done(CompletedFilter::Hidden);
    stage_tasks(&mut f.app, &[(f.today, StageId::IN_PROGRESS)]);
    f.press(KeyCode::Char('f'));
    assert_eq!(counts(&f.app), [(StageId::IN_PROGRESS, 1)]);
    assert_eq!(done_section(&f.app), None);
    assert_eq!(titles(&f.app), ["due today"]);
}

#[test]
fn the_completed_section_alone_keeps_its_header() {
    let mut f = fixture();
    f.press(KeyCode::Char('f'));
    assert_eq!(sections(&f.app), [(SectionKey::FactoryDone, 0)]);
    assert!(f.app.rows().len() == 1, "just the header");
}

#[test]
fn a_stage_the_label_filter_empties_is_hidden() {
    let mut f = fixture();
    stage_tasks(
        &mut f.app,
        &[(f.late, StageId::OPEN), (f.later, StageId::READY)],
    );
    give_labels(&mut f.app, f.late, &[("bug", "ff0000")]);
    f.press(KeyCode::Char('f'));
    assert_eq!(stage_ids(&f.app), ["open", "ready"]);
    f.press(KeyCode::Char('l'));
    type_text(&mut f.app, "bug");
    f.press(KeyCode::Down);
    f.press(KeyCode::Tab);
    f.press(KeyCode::Enter);
    assert_eq!(stage_ids(&f.app), ["open"]);
}

#[test]
fn an_empty_factory_says_so_and_does_not_offer_to_add_a_task() {
    let mut f = fixture();
    f.show_done(CompletedFilter::Hidden);
    f.press(KeyCode::Char('f'));
    assert_eq!(f.app.rows(), []);
    let screen = render(&mut f.app, 100, 20);
    assert!(screen.contains("Nothing in the factory."), "{screen}");
    assert!(!screen.contains("Press a"), "{screen}");
}
