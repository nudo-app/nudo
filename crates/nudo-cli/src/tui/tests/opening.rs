use nudo_core::model::{LinkState, StageDef, StageId};

use crate::tui::app::{DashboardScope, DashboardTab};

use super::*;

fn press_o(f: &mut Fixture) -> Option<Effect> {
    f.app.handle_key(key(KeyCode::Char('o')))
}

fn set_stage(app: &mut App, id: TaskId, stage: Option<StageId>) {
    let mut tasks = app.data().tasks().to_vec();
    tasks.iter_mut().find(|t| t.id == id).unwrap().stage = stage;
    set_tasks(app, tasks);
}

fn footer(f: &Fixture) -> (String, bool) {
    let status = f.app.chrome().status().expect("a message in the footer");
    (status.text.clone(), status.error)
}

#[test]
fn o_toggles_a_task_between_no_stage_and_open() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    assert_eq!(
        press_o(&mut f),
        Some(Effect::SetStage {
            id: f.today,
            stage: Some(StageId::OPEN),
            issue: None,
        })
    );
    set_stage(&mut f.app, f.today, Some(StageId::OPEN));
    assert_eq!(
        press_o(&mut f),
        Some(Effect::SetStage {
            id: f.today,
            stage: None,
            issue: None,
        })
    );
}

#[test]
fn o_does_not_write_in_another_stage_and_says_so() {
    for stage in [StageId::IN_PROGRESS, StageId::ON_REVIEW, StageId::PLANNING] {
        let mut f = fixture();
        select(&mut f.app, f.today);
        set_stage(&mut f.app, f.today, Some(stage));
        assert_eq!(press_o(&mut f), None, "{stage:?}");
        let (text, error) = footer(&f);
        assert!(error, "{stage:?}");
        assert!(
            text.contains(&crate::i18n::stage_name(stage)),
            "{stage:?}: {text}"
        );
    }
}

/// Gives `due today` an open question.
fn ask(f: &mut Fixture) {
    let mut tasks = f.app.data().tasks().to_vec();
    let task = tasks.iter_mut().find(|t| t.id == f.today).unwrap();
    task.comments = vec![nudo_core::model::Comment {
        kind: nudo_core::model::CommentKind::Question,
        ..comment(f.today, "which one?", local_noon(TODAY))
    }];
    set_tasks(&mut f.app, tasks);
}

#[test]
fn o_takes_a_task_out_of_needs_input() {
    for questions in [false, true] {
        let mut f = fixture();
        if questions {
            ask(&mut f);
        }
        select(&mut f.app, f.today);
        set_stage(&mut f.app, f.today, Some(StageId::NEEDS_INPUT));
        assert_eq!(
            press_o(&mut f),
            Some(Effect::SetStage {
                id: f.today,
                stage: None,
                issue: None,
            }),
            "questions: {questions}"
        );
    }
}

#[test]
fn o_sends_a_task_without_stage_with_open_questions_to_needs_input() {
    let mut f = fixture();
    ask(&mut f);
    select(&mut f.app, f.today);
    assert_eq!(
        press_o(&mut f),
        Some(Effect::SetStage {
            id: f.today,
            stage: Some(StageId::NEEDS_INPUT),
            issue: None,
        })
    );
}

#[test]
fn o_does_not_write_on_a_completed_task_and_says_so() {
    let mut f = fixture_with_recent_work();
    let done = f
        .app
        .data()
        .tasks()
        .iter()
        .find(|t| t.title == "done here today")
        .unwrap()
        .id;
    select(&mut f.app, done);
    assert_eq!(press_o(&mut f), None);
    assert!(footer(&f).1);
}

#[test]
fn o_acts_on_the_highlighted_subtask() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    f.app.handle_key(key(KeyCode::Right));
    f.app.handle_key(key(KeyCode::Down));
    assert_eq!(f.app.detail_subtask().map(|t| t.id), Some(f.child));
    assert_eq!(
        press_o(&mut f),
        Some(Effect::SetStage {
            id: f.child,
            stage: Some(StageId::OPEN),
            issue: None,
        })
    );
}

#[test]
fn o_does_nothing_on_a_section_header() {
    let mut f = fixture();
    f.app.handle_key(key(KeyCode::Home));
    assert!(matches!(f.app.rows()[0], Row::Section { .. }));
    assert_eq!(press_o(&mut f), None);
}

#[test]
fn o_sends_a_ready_task_back_to_open_and_again_to_no_stage() {
    let mut f = fixture();
    select(&mut f.app, f.today);
    set_stage(&mut f.app, f.today, Some(StageId::READY));
    assert_eq!(
        press_o(&mut f),
        Some(Effect::SetStage {
            id: f.today,
            stage: Some(StageId::OPEN),
            issue: None,
        })
    );
    set_stage(&mut f.app, f.today, Some(StageId::OPEN));
    assert_eq!(
        press_o(&mut f),
        Some(Effect::SetStage {
            id: f.today,
            stage: None,
            issue: None,
        })
    );
}

#[test]
fn o_on_a_ready_task_with_an_open_issue_names_it() {
    for (state, named) in [
        (LinkState::Open, true),
        (LinkState::Unknown, true),
        (LinkState::Closed, false),
    ] {
        let mut f = fixture();
        select(&mut f.app, f.today);
        let mut tasks = f.app.data().tasks().to_vec();
        let task = tasks.iter_mut().find(|t| t.id == f.today).unwrap();
        task.stage = Some(StageId::READY);
        task.links = vec![remote_link(
            "https://forge.example/xleon/nudo/issues/588",
            "an issue",
            state,
        )];
        set_tasks(&mut f.app, tasks);
        assert_eq!(
            press_o(&mut f),
            Some(Effect::SetStage {
                id: f.today,
                stage: Some(StageId::OPEN),
                issue: named.then(|| "issues/588".to_string()),
            }),
            "{state:?}"
        );
    }
}

/// Gives each project a factory (the template) or none (the mandatory stages only).
fn give_stages(app: &mut App, factory: bool) {
    let mut stages = StageDef::MANDATORY.to_vec();
    if factory {
        stages.extend(StageDef::TEMPLATE);
    }
    set_stages(app, &[("nudo", stages.clone()), ("other", stages)]);
}

fn is_asking(f: &Fixture) -> bool {
    matches!(f.app.modal(), Modal::SetUpFactory(_))
}

#[test]
fn o_offers_to_set_up_the_factory_of_a_project_without_one() {
    let mut f = fixture();
    give_stages(&mut f.app, false);
    select(&mut f.app, f.today);
    // The task moves to `open` all the same.
    assert_eq!(
        press_o(&mut f),
        Some(Effect::SetStage {
            id: f.today,
            stage: Some(StageId::OPEN),
            issue: None,
        })
    );
    assert!(is_asking(&f));
    let Modal::SetUpFactory(question) = f.app.modal() else {
        unreachable!()
    };
    assert_eq!(*question.on_yes(), f.nudo);
}

#[test]
fn yes_opens_the_factory_tab_of_the_project_even_from_today() {
    let mut f = fixture();
    give_stages(&mut f.app, false);
    f.app.open_view(View::Today);
    select(&mut f.app, f.today);
    press_o(&mut f);
    assert!(!f.app.key_may_write(key(KeyCode::Char('y'))));
    assert_eq!(f.app.handle_key(key(KeyCode::Char('y'))), None);
    assert!(!is_asking(&f));
    assert_eq!(
        f.app.dashboard().scope(),
        Some(DashboardScope::Project(f.nudo))
    );
    assert_eq!(f.app.dashboard().tab(), DashboardTab::Factory);
}

#[test]
fn no_and_esc_close_the_question_and_other_keys_wait() {
    for answer in [KeyCode::Char('n'), KeyCode::Esc] {
        let mut f = fixture();
        give_stages(&mut f.app, false);
        select(&mut f.app, f.today);
        press_o(&mut f);
        assert_eq!(f.app.handle_key(key(KeyCode::Char('x'))), None);
        assert!(is_asking(&f), "{answer:?}");
        assert_eq!(f.app.handle_key(key(answer)), None);
        assert!(!is_asking(&f), "{answer:?}");
        assert!(!f.app.dashboard().is_open(), "{answer:?}");
    }
}

#[test]
fn the_question_is_drawn_in_the_footer_with_the_project() {
    let mut f = fixture();
    give_stages(&mut f.app, false);
    select(&mut f.app, f.today);
    press_o(&mut f);
    let screen = f.screen();
    assert!(screen.contains("is not ready"), "{screen}");
}

#[test]
fn o_does_not_offer_it_with_a_factory_or_without_stages() {
    // A factory.
    let mut f = fixture();
    give_stages(&mut f.app, true);
    select(&mut f.app, f.today);
    press_o(&mut f);
    assert!(!is_asking(&f));
    // A server that sends no stages.
    let mut f = fixture();
    set_stages(&mut f.app, &[("nudo", vec![])]);
    select(&mut f.app, f.today);
    press_o(&mut f);
    assert!(!is_asking(&f));
}

#[test]
fn o_offers_it_only_when_a_task_with_no_stage_goes_to_open() {
    // Taking `open` away.
    let mut f = fixture();
    give_stages(&mut f.app, false);
    select(&mut f.app, f.today);
    set_stage(&mut f.app, f.today, Some(StageId::OPEN));
    press_o(&mut f);
    assert!(!is_asking(&f));
    // From `ready` back to `open`.
    set_stage(&mut f.app, f.today, Some(StageId::READY));
    press_o(&mut f);
    assert!(!is_asking(&f));
    // Towards `needs-input`.
    set_stage(&mut f.app, f.today, None);
    ask(&mut f);
    assert_eq!(
        press_o(&mut f),
        Some(Effect::SetStage {
            id: f.today,
            stage: Some(StageId::NEEDS_INPUT),
            issue: None,
        })
    );
    assert!(!is_asking(&f));
}
