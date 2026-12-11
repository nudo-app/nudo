use nudo_core::model::{LinkState, StageId};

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
    for stage in [StageId::IN_PROGRESS, StageId::ON_REVIEW, StageId::PREPARING] {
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
