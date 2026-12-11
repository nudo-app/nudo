//! The dashboard's Factory tab: what it shows with and without a factory, and the keys that
//! change a project's stages (ADR 0112).

use std::collections::BTreeMap;

use nudo_core::api::SetStages;
use nudo_core::model::{StageDef, StageId};

use super::screens::{assert_screen, standard};
use super::*;
use crate::error::Error;
use crate::tui::app::{DashboardTab, InputKind, Modal, stage_list};
use crate::tui::components::picker::{Destination, Purpose};
use crate::tui::runtime::write;

/// The stages of the project of the dashboard, as the server sends them.
fn configure(f: &mut Fixture, stages: &[StageDef]) {
    let nudo = f.nudo;
    edit_projects(&mut f.app, |projects| {
        let project = projects.iter_mut().find(|p| p.project.id == nudo).unwrap();
        project.project.stages = stages.to_vec();
    });
}

/// The mandatory stages and the template: a project with a factory.
fn all() -> Vec<StageDef> {
    stage_list::with_template(&StageDef::MANDATORY)
}

/// The fixture with the Factory tab shown, the project having `stages`.
fn opened(stages: &[StageDef]) -> Fixture {
    let mut f = standard(80, 24);
    configure(&mut f, stages);
    f.press(KeyCode::Char('p'));
    assert_eq!(f.press(KeyCode::Char('4')), None);
    assert_eq!(f.app.dashboard().tab(), DashboardTab::Factory);
    f
}

/// Gives the open tasks of the project these stages, as a reload does.
fn stage_tasks(f: &mut Fixture, stages: &[(TaskId, StageId)]) {
    let mut tasks = f.app.data().tasks().to_vec();
    for (id, stage) in stages {
        tasks.iter_mut().find(|t| t.id == *id).unwrap().stage = Some(*stage);
    }
    set_tasks(&mut f.app, tasks);
}

/// What sending `stages` is, with no tasks to move.
#[expect(
    clippy::unnecessary_wraps,
    reason = "it is compared with what a key returns"
)]
fn sent(f: &Fixture, stages: Vec<StageDef>) -> Option<Effect> {
    Some(Effect::SetStages {
        project: f.nudo,
        set: SetStages {
            stages,
            moves: BTreeMap::new(),
        },
    })
}

fn status(f: &Fixture) -> Option<&str> {
    f.app.chrome().status().map(|s| s.text.as_str())
}

fn selected(f: &Fixture) -> StageId {
    f.app.factory_stages().unwrap().stages[f.app.factory_row()].id
}

fn type_text(f: &mut Fixture, text: &str) {
    for c in text.chars() {
        f.press(KeyCode::Char(c));
    }
}

fn input_kind(f: &Fixture) -> Option<&InputKind> {
    match f.app.modal() {
        Modal::Input(input) => Some(&input.kind),
        _ => None,
    }
}

fn goto(f: &mut Fixture, stage: StageId) {
    for _ in 0..10 {
        if selected(f) == stage {
            return;
        }
        f.press(KeyCode::Down);
    }
    assert_eq!(selected(f), stage);
}

#[test]
fn a_server_below_level_12_says_it_cannot_configure_stages() {
    let mut f = opened(&[]);
    assert_screen(
        "dashboard_factory_unsupported",
        "the factory tab with an old nudod",
        &mut f,
    );
    // None of its keys does anything.
    for c in ['i', 'b', 'a', 'd', 'J', 'K', 'j'] {
        assert_eq!(f.press(KeyCode::Char(c)), None, "{c}");
    }
    assert_eq!(f.press(KeyCode::Enter), None);
    assert_eq!(f.app.modal(), &Modal::None);
}

#[test]
fn without_a_factory_it_explains_it_and_shows_the_template_and_the_mandatory_stages() {
    let mut f = opened(&StageDef::MANDATORY);
    assert_screen(
        "dashboard_factory",
        "the factory tab of a project with only the mandatory stages",
        &mut f,
    );
}

#[test]
fn with_a_factory_each_stage_is_a_row_with_its_name_blink_and_open_tasks() {
    let mut stages = all();
    stages[3].name = Some("Good to go".into());
    let mut f = opened(&stages);
    let (late, today, child) = (f.late, f.today, f.child);
    stage_tasks(
        &mut f,
        &[
            (late, StageId::IN_PROGRESS),
            (today, StageId::IN_PROGRESS),
            (child, StageId::READY),
        ],
    );
    assert_screen(
        "dashboard_factory_stages",
        "the factory tab with the six stages, one renamed and tasks in two",
        &mut f,
    );
    assert_eq!(f.app.data().open_in_stage(f.nudo, StageId::IN_PROGRESS), 2);
}

#[test]
fn i_applies_the_template_after_the_mandatory_stages_and_only_once() {
    let mut f = opened(&StageDef::MANDATORY);
    assert_eq!(f.press(KeyCode::Char('i')), sent(&f, all()));
    configure(&mut f, &all());
    assert_eq!(f.press(KeyCode::Char('i')), None, "nothing is left to add");
}

#[test]
fn the_selection_moves_with_the_arrows_and_j_k_and_stops_at_the_ends() {
    let mut f = opened(&all());
    assert_eq!(selected(&f), StageId::OPEN);
    f.press(KeyCode::Up);
    assert_eq!(selected(&f), StageId::OPEN);
    f.press(KeyCode::Down);
    f.press(KeyCode::Char('j'));
    assert_eq!(selected(&f), StageId::PREPARING);
    f.press(KeyCode::Char('k'));
    assert_eq!(selected(&f), StageId::NEEDS_INPUT);
    for _ in 0..10 {
        f.press(KeyCode::Down);
    }
    assert_eq!(selected(&f), StageId::ON_REVIEW);
}

#[test]
fn b_toggles_the_blink_of_the_selected_stage_mandatory_ones_too() {
    let mut f = opened(&all());
    let mut blinking = all();
    blinking[0].blink = true;
    assert_eq!(f.press(KeyCode::Char('b')), sent(&f, blinking.clone()));
    // Once it blinks, the key turns it off.
    configure(&mut f, &blinking);
    assert_eq!(f.press(KeyCode::Char('b')), sent(&f, all()));
    configure(&mut f, &all());
    goto(&mut f, StageId::IN_PROGRESS);
    let mut steady = all();
    steady[4].blink = false;
    assert_eq!(f.press(KeyCode::Char('b')), sent(&f, steady));
}

#[test]
fn enter_renames_with_the_current_name_and_an_empty_one_removes_it() {
    let mut stages = all();
    stages[0].name = Some("Backlog".into());
    let mut f = opened(&stages);
    assert_eq!(f.press(KeyCode::Enter), None);
    assert_eq!(
        input_kind(&f),
        Some(&InputKind::StageName(f.nudo, StageId::OPEN))
    );
    let Modal::Input(input) = f.app.modal() else {
        panic!("an input")
    };
    assert_eq!(input.field.text(), "Backlog");
    for _ in 0..7 {
        f.press(KeyCode::Backspace);
    }
    type_text(&mut f, "Ideas");
    let mut renamed = stages.clone();
    renamed[0].name = Some("Ideas".into());
    assert_eq!(f.press(KeyCode::Enter), sent(&f, renamed));

    // Emptied, the stage goes back to its id.
    f.press(KeyCode::Enter);
    for _ in 0..7 {
        f.press(KeyCode::Backspace);
    }
    assert_eq!(f.press(KeyCode::Enter), sent(&f, all()));
    assert_eq!(f.app.modal(), &Modal::None);
}

#[test]
fn enter_renames_a_mandatory_stage_without_a_factory_too() {
    let mut f = opened(&StageDef::MANDATORY);
    f.press(KeyCode::Down);
    f.press(KeyCode::Enter);
    type_text(&mut f, "Blocked");
    let mut renamed = StageDef::MANDATORY.to_vec();
    renamed[1].name = Some("Blocked".into());
    assert_eq!(f.press(KeyCode::Enter), sent(&f, renamed));
}

#[test]
fn a_adds_a_stage_after_the_selected_one_with_the_next_palette_pair() {
    let mut f = opened(&all());
    goto(&mut f, StageId::READY);
    assert_eq!(f.press(KeyCode::Char('a')), None);
    assert_eq!(
        input_kind(&f),
        Some(&InputKind::NewStage(f.nudo, StageId::READY))
    );
    type_text(&mut f, "qa");
    let qa = StageId::parse("qa").unwrap();
    let expected = stage_list::added(&all(), StageId::READY, qa).unwrap();
    assert_eq!(f.press(KeyCode::Enter), sent(&f, expected.clone()));
    let added = &expected[4];
    assert_eq!(added.id, qa);
    assert_eq!(added.color, nudo_core::color::STAGE_PALETTE[5].dark);
    assert_eq!(
        added.color_light,
        Some(nudo_core::color::STAGE_PALETTE[5].light)
    );
    // The new stage has the selection once the server's list arrives.
    configure(&mut f, &expected);
    assert_eq!(selected(&f), qa);
}

#[test]
fn a_new_stage_needs_a_valid_id_that_is_not_taken() {
    let mut f = opened(&all());
    f.press(KeyCode::Char('a'));
    // An empty id closes the input and sends nothing.
    assert_eq!(f.press(KeyCode::Enter), None);
    assert_eq!(f.app.modal(), &Modal::None);

    f.press(KeyCode::Char('a'));
    type_text(&mut f, "No Good");
    assert_eq!(f.press(KeyCode::Enter), None);
    assert!(
        status(&f).is_some_and(|s| s.contains("invalid stage id")),
        "{:?}",
        status(&f)
    );

    f.press(KeyCode::Char('a'));
    type_text(&mut f, "ready");
    assert_eq!(f.press(KeyCode::Enter), None);
    assert!(
        status(&f).is_some_and(|s| s.contains("already has")),
        "{:?}",
        status(&f)
    );
}

#[test]
fn k_and_j_move_the_stage_without_limits_and_do_nothing_at_the_ends() {
    let mut f = opened(&all());
    assert_eq!(f.press(KeyCode::Char('K')), None, "open is the first");
    let mut moved = all();
    moved.swap(0, 1);
    assert_eq!(f.press(KeyCode::Char('J')), sent(&f, moved));
    // The mandatory stages go anywhere, below the template too.
    goto(&mut f, StageId::ON_REVIEW);
    assert_eq!(f.press(KeyCode::Char('J')), None, "on-review is the last");
    let mut up = all();
    up.swap(4, 5);
    assert_eq!(f.press(KeyCode::Char('K')), sent(&f, up));
}

#[test]
fn d_on_a_mandatory_stage_deletes_nothing_and_says_why() {
    for key in [KeyCode::Char('d'), KeyCode::Delete] {
        let mut f = opened(&all());
        assert_eq!(f.press(key), None);
        assert_eq!(f.app.modal(), &Modal::None);
        assert!(
            status(&f).is_some_and(|s| s.contains("mandatory")),
            "{:?}",
            status(&f)
        );
        f.press(KeyCode::Down);
        assert_eq!(f.press(key), None);
        assert_eq!(f.app.modal(), &Modal::None);
    }
}

#[test]
fn deleting_a_stage_with_no_tasks_asks_first() {
    for key in [KeyCode::Char('d'), KeyCode::Delete] {
        let mut f = opened(&all());
        goto(&mut f, StageId::READY);
        assert_eq!(f.press(key), None);
        assert!(matches!(f.app.modal(), Modal::Confirm(_)));
        assert!(f.screen().contains("Delete the stage"), "{}", f.screen());
        let without = stage_list::without(&all(), StageId::READY);
        assert_eq!(f.press(KeyCode::Char('y')), sent(&f, without));
    }
    let mut f = opened(&all());
    goto(&mut f, StageId::READY);
    f.press(KeyCode::Char('d'));
    assert_eq!(f.press(KeyCode::Char('n')), None);
    assert_eq!(f.app.modal(), &Modal::None);
}

#[test]
fn deleting_a_stage_with_tasks_asks_where_they_go() {
    let mut f = opened(&all());
    let (late, today) = (f.late, f.today);
    stage_tasks(&mut f, &[(late, StageId::READY), (today, StageId::READY)]);
    goto(&mut f, StageId::READY);
    assert_eq!(f.press(KeyCode::Char('d')), None);
    let Modal::Pick(picker) = f.app.modal() else {
        panic!("a picker, not {:?}", f.app.modal());
    };
    assert!(matches!(
        picker.purpose(),
        Purpose::StageTasks { stage, .. } if *stage == StageId::READY
    ));
    // The other stages in order, and no stage last.
    let offered: Vec<Destination> = picker.matches().into_iter().map(|(to, _)| to).collect();
    let ids: Vec<Option<StageId>> = offered
        .iter()
        .map(|to| match to {
            Destination::Stage(stage) => *stage,
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(
        ids,
        [
            Some(StageId::OPEN),
            Some(StageId::NEEDS_INPUT),
            Some(StageId::PREPARING),
            Some(StageId::IN_PROGRESS),
            Some(StageId::ON_REVIEW),
            None
        ]
    );
    assert!(f.screen().contains("No stage"), "{}", f.screen());

    // Another stage: the tasks go there.
    type_text(&mut f, "in progress");
    let without = stage_list::without(&all(), StageId::READY);
    assert_eq!(
        f.press(KeyCode::Enter),
        Some(Effect::SetStages {
            project: f.nudo,
            set: SetStages {
                stages: without.clone(),
                moves: BTreeMap::from([(StageId::READY, Some(StageId::IN_PROGRESS))]),
            },
        })
    );
}

#[test]
fn the_tasks_of_a_deleted_stage_can_be_left_with_no_stage() {
    let mut f = opened(&all());
    let late = f.late;
    stage_tasks(&mut f, &[(late, StageId::READY)]);
    goto(&mut f, StageId::READY);
    f.press(KeyCode::Char('d'));
    type_text(&mut f, "no stage");
    assert_eq!(
        f.press(KeyCode::Enter),
        Some(Effect::SetStages {
            project: f.nudo,
            set: SetStages {
                stages: stage_list::without(&all(), StageId::READY),
                moves: BTreeMap::from([(StageId::READY, None)]),
            },
        })
    );
    // Esc leaves everything as it was.
    f.press(KeyCode::Char('d'));
    assert_eq!(f.press(KeyCode::Esc), None);
    assert_eq!(f.app.modal(), &Modal::None);
}

#[test]
fn the_server_refusing_a_stage_with_tasks_says_so_in_the_footer() {
    let mut f = opened(&all());
    let effect = sent(&f, stage_list::without(&all(), StageId::READY)).unwrap();
    let pending = write::begin(&mut f.app, &effect);
    let refused = Err(Error::Api {
        code: "stage_in_use".into(),
        message: "stage 'ready' still has 2 task(s)".into(),
        subject: None,
        reason: None,
    });
    assert!(write::finish(&mut f.app, &pending, refused, effect.writes()).is_none());
    let status = f.app.chrome().status().expect("the reason");
    assert!(status.error);
    assert!(status.text.contains("still has 2 task"), "{}", status.text);
}

#[test]
fn only_the_keys_that_send_the_stages_wait_for_the_writes_before_them() {
    let f = opened(&all());
    for c in ['i', 'b', 'J', 'K'] {
        assert!(f.app.key_may_write(key(KeyCode::Char(c))), "{c}");
    }
    for code in [
        KeyCode::Char('a'),
        KeyCode::Char('d'),
        KeyCode::Char('j'),
        KeyCode::Down,
        KeyCode::Enter,
    ] {
        assert!(!f.app.key_may_write(key(code)), "{code:?}");
    }
    // Another tab writes nothing.
    assert!(!DashboardTab::Stats.key_may_write(key(KeyCode::Char('b'))));
}

#[test]
fn the_footer_lists_the_keys_of_the_tab() {
    let mut f = opened(&all());
    let screen = f.screen();
    for hint in ["rename", "blink", "add", "move", "delete", "template"] {
        assert!(screen.contains(hint), "{hint}: {screen}");
    }
}

#[test]
fn a_reload_renames_the_stages_the_open_picker_offers() {
    let mut f = opened(&all());
    let late = f.late;
    stage_tasks(&mut f, &[(late, StageId::READY)]);
    goto(&mut f, StageId::READY);
    f.press(KeyCode::Char('d'));
    let mut renamed = all();
    renamed[0].name = Some("Backlog".into());
    configure(&mut f, &renamed);
    let Modal::Pick(picker) = f.app.modal() else {
        panic!("a picker, not {:?}", f.app.modal());
    };
    let names: Vec<String> = picker.matches().into_iter().map(|(_, name)| name).collect();
    assert_eq!(names.first().map(String::as_str), Some("Backlog"));
    assert_eq!(names.last().map(String::as_str), Some("No stage"));
}
