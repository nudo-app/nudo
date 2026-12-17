//! The dashboard's Factory tab: what it shows with and without a factory, and the keys that
//! change a project's stages (ADR 0112).

use std::collections::BTreeMap;

use nudo_core::api::SetStages;
use nudo_core::color::{EXTRA_STAGE_COLORS, TONE_COLORS};
use nudo_core::model::{Rgb, StageDef, StageId, StageTone};

use super::screens::{assert_screen, standard};
use super::*;
use crate::error::Error;
use crate::tui::app::{ColorTarget, DashboardTab, InputKind, Modal, stage_list};
use crate::tui::components::color_picker::Focus;
use crate::tui::components::picker::{Destination, Purpose};
use crate::tui::runtime::write;
use crate::tui::shared::theme::Theme;

/// The stages of the project of the dashboard, as the server sends them.
pub(super) fn configure(f: &mut Fixture, stages: &[StageDef]) {
    let nudo = f.nudo;
    edit_projects(&mut f.app, |projects| {
        let project = projects.iter_mut().find(|p| p.project.id == nudo).unwrap();
        project.project.stages = stages.to_vec();
    });
}

/// The mandatory stages and the template: a project with a factory.
pub(super) fn all() -> Vec<StageDef> {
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
    for c in ['i', 'b', 'a', 'd', 'j', 'k'] {
        assert_eq!(f.press(KeyCode::Char(c)), None, "{c}");
    }
    assert_eq!(f.press(KeyCode::Backspace), None);
    assert_eq!(f.press(KeyCode::Char('e')), None);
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
fn the_mark_of_a_stage_that_blinks_empties_in_the_off_phase() {
    use crate::tui::shared::anim::BlinkPhase;
    let mut f = opened(&all());
    let now = std::time::Instant::now();
    assert!(
        f.app.blink_wait(now).is_some(),
        "the tab keeps the blink ticking"
    );
    let line = |f: &mut Fixture, name: &str| {
        let screen = f.screen();
        let row = screen
            .lines()
            .find(|l| l.contains(name))
            .unwrap()
            .to_owned();
        row.trim_start().chars().next().unwrap()
    };
    f.app.set_blink_phase(BlinkPhase::Off);
    assert_eq!(line(&mut f, "in progress"), '○');
    assert_eq!(line(&mut f, "ready"), '●');
    f.app.set_blink_phase(BlinkPhase::On);
    assert_eq!(line(&mut f, "in progress"), '●');
    // Without a stage that blinks, nothing ticks.
    let steady: Vec<StageDef> = (all().into_iter())
        .map(|s| StageDef { blink: false, ..s })
        .collect();
    let f = opened(&steady);
    assert!(f.app.blink_wait(now).is_none());
}

#[test]
fn i_applies_the_template_after_the_mandatory_stages_and_only_once() {
    let mut f = opened(&StageDef::MANDATORY);
    assert_eq!(f.press(KeyCode::Char('i')), sent(&f, all()));
    configure(&mut f, &all());
    assert_eq!(f.press(KeyCode::Char('i')), None, "nothing is left to add");
    assert_eq!(f.app.modal(), &Modal::None, "nor anything to ask");
    assert_eq!(status(&f), Some("The stages are the template already"));
}

#[test]
fn i_on_stages_of_its_own_asks_and_puts_the_template_in_their_place() {
    let qa = StageId::parse("qa").unwrap();
    let mut mine = stage_list::added(&all(), StageId::OPEN, qa).unwrap();
    mine[0].name = Some("Backlog".into());
    mine.retain(|s| s.id != StageId::READY);
    let mut f = opened(&mine);
    let late = f.late;
    stage_tasks(&mut f, &[(late, qa)]);
    // `n` leaves the stages alone.
    assert_eq!(f.press(KeyCode::Char('i')), None);
    assert!(
        f.screen().contains("Replace the stages of"),
        "{}",
        f.screen()
    );
    assert_eq!(f.press(KeyCode::Char('n')), None);
    assert_eq!(f.app.modal(), &Modal::None);
    // `y` sends the template whole, the mandatory stages as the template has them, and leaves the
    // tasks of the stages that go with no stage.
    f.press(KeyCode::Char('i'));
    assert_eq!(
        f.press(KeyCode::Char('y')),
        Some(Effect::SetStages {
            project: f.nudo,
            set: SetStages {
                stages: all(),
                moves: BTreeMap::from([(qa, None)]),
            },
        })
    );
}

#[test]
fn the_selection_moves_with_the_arrows_and_stops_at_the_ends() {
    let mut f = opened(&all());
    assert_eq!(selected(&f), StageId::OPEN);
    f.press(KeyCode::Up);
    assert_eq!(selected(&f), StageId::OPEN);
    f.press(KeyCode::Down);
    f.press(KeyCode::Down);
    assert_eq!(selected(&f), StageId::PLANNING);
    f.press(KeyCode::Up);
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
fn e_renames_with_the_current_name_and_an_empty_one_removes_it() {
    let mut stages = all();
    stages[0].name = Some("Backlog".into());
    let mut f = opened(&stages);
    assert_eq!(f.press(KeyCode::Char('e')), None);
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
    f.press(KeyCode::Char('e'));
    for _ in 0..7 {
        f.press(KeyCode::Backspace);
    }
    assert_eq!(f.press(KeyCode::Enter), sent(&f, all()));
    assert_eq!(f.app.modal(), &Modal::None);
}

#[test]
fn e_renames_a_mandatory_stage_without_a_factory_too() {
    let mut f = opened(&StageDef::MANDATORY);
    f.press(KeyCode::Down);
    f.press(KeyCode::Char('e'));
    type_text(&mut f, "Blocked");
    let mut renamed = StageDef::MANDATORY.to_vec();
    renamed[1].name = Some("Blocked".into());
    assert_eq!(f.press(KeyCode::Enter), sent(&f, renamed));
}

#[test]
fn enter_does_nothing_in_the_factory_tab() {
    let mut f = opened(&all());
    assert_eq!(f.press(KeyCode::Enter), None);
    assert_eq!(f.app.modal(), &Modal::None);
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
    assert_eq!(added.color, nudo_core::color::TONE_COLORS[6].dark);
    assert_eq!(
        added.color_light,
        Some(nudo_core::color::TONE_COLORS[6].light)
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
    // `open` is always first: it does not move and nothing goes before it.
    assert_eq!(f.press(KeyCode::Char('k')), None, "open is the first");
    assert_eq!(f.press(KeyCode::Char('j')), None, "open does not move");
    f.press(KeyCode::Down);
    assert_eq!(
        f.press(KeyCode::Char('k')),
        None,
        "nothing goes before open"
    );
    // `needs-input` goes anywhere else, below the template too.
    let mut moved = all();
    moved.swap(1, 2);
    assert_eq!(f.press(KeyCode::Char('j')), sent(&f, moved));
    goto(&mut f, StageId::ON_REVIEW);
    assert_eq!(f.press(KeyCode::Char('j')), None, "on-review is the last");
    let mut up = all();
    up.swap(4, 5);
    assert_eq!(f.press(KeyCode::Char('k')), sent(&f, up));
}

#[test]
fn deleting_a_mandatory_stage_deletes_nothing_and_says_why() {
    for key in [KeyCode::Backspace, KeyCode::Delete] {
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
    for key in [KeyCode::Backspace, KeyCode::Delete] {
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
    f.press(KeyCode::Backspace);
    assert_eq!(f.press(KeyCode::Char('n')), None);
    assert_eq!(f.app.modal(), &Modal::None);
}

#[test]
fn deleting_a_stage_with_tasks_asks_where_they_go() {
    let mut f = opened(&all());
    let (late, today) = (f.late, f.today);
    stage_tasks(&mut f, &[(late, StageId::READY), (today, StageId::READY)]);
    goto(&mut f, StageId::READY);
    assert_eq!(f.press(KeyCode::Backspace), None);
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
            Some(StageId::PLANNING),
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
    f.press(KeyCode::Backspace);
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
    f.press(KeyCode::Backspace);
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
fn only_the_keys_that_send_the_stages_wait_for_the_writes_before_them_on_this_tab() {
    let f = opened(&all());
    for c in ['i', 'b', 'j', 'k'] {
        assert!(f.app.key_may_write(key(KeyCode::Char(c))), "{c}");
    }
    for code in [
        KeyCode::Char('a'),
        KeyCode::Backspace,
        KeyCode::Down,
        KeyCode::Down,
        KeyCode::Char('e'),
        KeyCode::Enter,
    ] {
        assert!(!f.app.key_may_write(key(code)), "{code:?}");
    }
    // The other tabs do not mark those keys.
    assert!(!DashboardTab::Stats.key_may_write(key(KeyCode::Char('b'))));
    assert!(!DashboardTab::Settings.key_may_write(key(KeyCode::Char('b'))));
}

#[test]
fn the_footer_lists_the_keys_of_the_tab() {
    let mut f = opened(&all());
    let screen = f.screen();
    for hint in [
        "navigate", "rename", "animate", "add", "reorder", "delete", "template",
    ] {
        assert!(screen.contains(hint), "{hint}: {screen}");
    }
}

#[test]
fn a_reload_renames_the_stages_the_open_picker_offers() {
    let mut f = opened(&all());
    let late = f.late;
    stage_tasks(&mut f, &[(late, StageId::READY)]);
    goto(&mut f, StageId::READY);
    f.press(KeyCode::Backspace);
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

/// The stages with the colours of the first one changed, as sending a colour makes them.
fn recoloured(color: Rgb, light: Option<Rgb>) -> Vec<StageDef> {
    let mut stages = all();
    stages[0].color = color;
    stages[0].color_light = light;
    // A colour of its own: the stage no longer follows a tone.
    stages[0].tone = None;
    stages
}

/// The colour popup, opened with `c` on the first stage and drawn once, so that the mouse
/// knows where its swatches are.
fn colour_popup() -> Fixture {
    let mut f = opened(&all());
    assert_eq!(f.press(KeyCode::Char('c')), None);
    f.screen();
    f
}

fn swatch_at(f: &Fixture, index: usize) -> (u16, u16) {
    let cell = f.app.frame_map().popup.as_ref().unwrap().cells[index];
    (cell.x + 1, cell.y)
}

/// The stages with the first one given the tone of swatch `index`.
fn toned(index: usize) -> Vec<StageDef> {
    let tone = StageTone::PICKABLE[index];
    let pair = TONE_COLORS[index];
    let mut stages = all();
    stages[0].color = pair.dark;
    stages[0].color_light = Some(pair.light);
    stages[0].tone = Some(tone);
    stages
}

fn clear_field(f: &mut Fixture) {
    for _ in 0..8 {
        f.press(KeyCode::Backspace);
    }
}

#[test]
fn c_opens_the_colour_popup_on_the_swatch_of_the_stage_colour() {
    let mut f = opened(&all());
    let open = all()[0].color;
    let at = TONE_COLORS.iter().position(|p| p.dark == open).unwrap();
    assert_eq!(f.press(KeyCode::Char('c')), None);
    let Modal::Color { target, picker } = f.app.modal() else {
        panic!("the colour popup, not {:?}", f.app.modal());
    };
    assert_eq!(*target, ColorTarget::Stage(f.nudo, StageId::OPEN));
    assert_eq!((picker.focus(), picker.swatch()), (Focus::Swatches, at));
}

#[test]
fn a_colour_out_of_the_palette_opens_on_the_field_with_it() {
    let mut stages = all();
    stages[0].color = Rgb::new(1, 2, 3);
    stages[0].color_light = None;
    stages[0].tone = None;
    let mut f = opened(&stages);
    f.press(KeyCode::Char('c'));
    let Modal::Color { picker, .. } = f.app.modal() else {
        panic!("the colour popup");
    };
    assert_eq!((picker.focus(), picker.text()), (Focus::Field, "010203"));
}

#[test]
fn enter_on_a_swatch_sends_the_tone_of_a_single_changed_stage() {
    let mut f = colour_popup();
    for code in [KeyCode::Right, KeyCode::Down] {
        f.press(code);
    }
    assert_eq!(f.press(KeyCode::Enter), sent(&f, toned(10)));
    assert_eq!(f.app.modal(), &Modal::None);
}

/// Types `#12ab9f` in the field of the popup that is open.
fn type_hex(f: &mut Fixture) -> Rgb {
    f.press(KeyCode::Tab);
    clear_field(f);
    type_text(f, "#12ab9f");
    Rgb::new(0x12, 0xab, 0x9f)
}

#[test]
fn enter_in_the_field_on_a_dark_background_sets_the_colour_and_keeps_the_light_one() {
    let mut f = colour_popup();
    let color = type_hex(&mut f);
    let kept = all()[0].color_light;
    assert!(kept.is_some());
    assert_eq!(f.press(KeyCode::Enter), sent(&f, recoloured(color, kept)));
}

#[test]
fn a_pair_swatch_sends_both_colours_and_no_tone() {
    let mut f = colour_popup();
    assert_eq!(all()[0].tone, Some(StageTone::Blue));
    let at = swatch_at(&f, 20);
    assert_eq!(click(&mut f.app, at), None);
    let pair = EXTRA_STAGE_COLORS[2];
    assert_eq!(
        f.press(KeyCode::Enter),
        sent(&f, recoloured(pair.dark, Some(pair.light)))
    );
}

#[test]
fn the_field_drops_the_tone() {
    let mut f = colour_popup();
    assert_eq!(all()[0].tone, Some(StageTone::Blue));
    let color = type_hex(&mut f);
    let Some(Effect::SetStages { set, .. }) = f.press(KeyCode::Enter) else {
        panic!("the stages are sent");
    };
    assert_eq!((set.stages[0].color, set.stages[0].tone), (color, None));
}

#[test]
fn enter_in_the_field_on_a_light_background_sets_only_the_light_colour() {
    let mut f = opened(&all());
    f.app.set_theme(Theme::new(true, true));
    f.press(KeyCode::Char('c'));
    let color = type_hex(&mut f);
    let kept = all()[0].color;
    assert_eq!(
        f.press(KeyCode::Enter),
        sent(&f, recoloured(kept, Some(color)))
    );
}

#[test]
fn a_light_background_opens_with_the_light_colour_of_the_stage() {
    let mut stages = all();
    stages[0].color_light = Some(Rgb::new(4, 5, 6));
    stages[0].tone = None;
    let mut f = opened(&stages);
    f.app.set_theme(Theme::new(true, true));
    f.press(KeyCode::Char('c'));
    let Modal::Color { picker, .. } = f.app.modal() else {
        panic!("the colour popup");
    };
    assert_eq!((picker.focus(), picker.text()), (Focus::Field, "040506"));
}

#[test]
fn choosing_the_colour_a_stage_has_sends_nothing() {
    let mut f = colour_popup();
    assert_eq!(f.press(KeyCode::Enter), None);
    assert_eq!(f.app.modal(), &Modal::None);
}

#[test]
fn an_invalid_hex_keeps_the_popup_open_with_the_error() {
    let mut f = colour_popup();
    f.press(KeyCode::Tab);
    clear_field(&mut f);
    type_text(&mut f, "12zz");
    assert!(!f.app.key_may_write(key(KeyCode::Enter)));
    assert_eq!(f.press(KeyCode::Enter), None);
    assert!(matches!(f.app.modal(), Modal::Color { .. }));
    assert_screen(
        "color_picker_hex_error",
        "the colour popup after an enter on a hex that is not a colour",
        &mut f,
    );
}

#[test]
fn esc_closes_the_colour_popup_and_sends_nothing() {
    let mut f = colour_popup();
    f.press(KeyCode::Right);
    assert_eq!(f.press(KeyCode::Esc), None);
    assert_eq!(f.app.modal(), &Modal::None);
}

#[test]
fn a_click_on_a_swatch_chooses_it_and_a_click_outside_cancels() {
    let mut f = colour_popup();
    let at = swatch_at(&f, 9);
    assert_eq!(click(&mut f.app, at), None);
    assert_eq!(f.press(KeyCode::Enter), sent(&f, toned(9)));
    let mut f = colour_popup();
    assert_eq!(click(&mut f.app, (0, 0)), None);
    assert_eq!(f.app.modal(), &Modal::None);
}

#[test]
fn a_click_inside_the_popup_but_not_on_a_swatch_does_nothing() {
    let mut f = colour_popup();
    let popup = f.app.frame_map().popup.as_ref().unwrap().area;
    assert_eq!(click(&mut f.app, (popup.x + 1, popup.y + 1)), None);
    assert!(matches!(f.app.modal(), Modal::Color { .. }));
}

#[test]
fn only_an_enter_that_saves_a_colour_waits_for_the_writes_before_it() {
    let f = colour_popup();
    assert!(f.app.key_may_write(key(KeyCode::Enter)));
    assert!(!f.app.key_may_write(key(KeyCode::Right)));
}

#[test]
fn a_role_stage_is_drawn_with_its_closest_swatch_marked() {
    let mut stages = all();
    stages[0].tone = Some(StageTone::Accent);
    let mut f = opened(&stages);
    f.press(KeyCode::Char('c'));
    assert_screen(
        "color_picker_role",
        "the colour popup of a stage that has a role, opened on the closest swatch",
        &mut f,
    );
}

#[test]
fn a_pair_swatch_is_drawn_chosen_with_both_hex_values_in_the_preview() {
    let mut f = colour_popup();
    let at = swatch_at(&f, 26);
    click(&mut f.app, at);
    assert_screen(
        "color_picker_pair",
        "the colour popup with a fixed pair of the last rows chosen",
        &mut f,
    );
}

#[test]
fn the_popup_is_drawn_with_the_swatches_the_field_and_the_preview() {
    let mut f = colour_popup();
    f.press(KeyCode::Right);
    assert_screen(
        "color_picker_dark",
        "the colour popup on a dark terminal with the second swatch chosen",
        &mut f,
    );
    f.app.set_theme(Theme::new(true, true));
    let cells = f.app.frame_map().popup.as_ref().unwrap().cells.clone();
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
    draw(&mut terminal, &mut f.app);
    let first = terminal.backend().buffer()[(cells[0].x, cells[0].y)].bg;
    assert_eq!(
        first,
        Theme::new(true, true).rgb_color(TONE_COLORS[0].light)
    );
    assert_screen(
        "color_picker_light",
        "the colour popup on a light terminal, whose swatches take the light colours",
        &mut f,
    );
}

/// Where the row of `stage` is on the screen the tab drew, as (column, row).
fn row_spot(f: &mut Fixture, stage: StageId) -> (u16, u16) {
    f.screen();
    let (area, _) = (f.app.frame_map().factory_rows.iter())
        .find(|(_, id)| *id == stage)
        .unwrap_or_else(|| panic!("no row for {stage}"));
    (area.x + 3, area.y)
}

#[test]
fn a_click_on_a_row_selects_its_stage() {
    let mut f = opened(&all());
    let at = row_spot(&mut f, StageId::READY);
    assert_eq!(click_at(&mut f.app, at, Instant::now()), None);
    assert_eq!(selected(&f), StageId::READY);
    assert_eq!(f.app.modal(), &Modal::None);
}

#[test]
fn a_double_click_opens_the_name_of_the_stage_open_included() {
    let mut f = opened(&all());
    for stage in [StageId::OPEN, StageId::IN_PROGRESS] {
        let at = row_spot(&mut f, stage);
        assert_eq!(double_click(&mut f.app, at), None);
        assert_eq!(selected(&f), stage);
        assert_eq!(input_kind(&f), Some(&InputKind::StageName(f.nudo, stage)));
        f.press(KeyCode::Esc);
    }
}

#[test]
fn two_clicks_on_different_rows_or_far_apart_are_no_double_click() {
    let mut f = opened(&all());
    let now = Instant::now();
    let (ready, review) = (
        row_spot(&mut f, StageId::READY),
        row_spot(&mut f, StageId::ON_REVIEW),
    );
    click_at(&mut f.app, ready, now);
    click_at(&mut f.app, review, now + Duration::from_millis(100));
    assert_eq!(f.app.modal(), &Modal::None);
    assert_eq!(selected(&f), StageId::ON_REVIEW);
    click_at(&mut f.app, review, now + Duration::from_millis(1000));
    assert_eq!(f.app.modal(), &Modal::None);
}

#[test]
fn a_click_outside_the_rows_or_with_a_modal_open_does_nothing() {
    // On a project with no factory the intro is over the rows.
    let mut f = opened(&StageDef::MANDATORY);
    f.screen();
    let first = f.app.frame_map().factory_rows[0].0;
    assert!(first.y > 5, "the intro is above the rows");
    assert_eq!(double_click(&mut f.app, (first.x + 3, first.y - 2)), None);
    assert_eq!(f.app.modal(), &Modal::None);
    assert_eq!(selected(&f), StageId::OPEN);
    // Over a row with the input of a new stage open, the click goes nowhere.
    f.press(KeyCode::Down);
    f.press(KeyCode::Char('a'));
    let modal = f.app.modal().clone();
    let at = (first.x + 3, first.y);
    assert_eq!(double_click(&mut f.app, at), None);
    assert_eq!(f.app.modal(), &modal);
    assert_eq!(selected(&f), StageId::NEEDS_INPUT);
}

#[test]
fn the_id_shows_in_parentheses_only_when_it_is_not_the_name_and_goes_before_the_name_is_cut() {
    let mut stages = all();
    stages[3].name = Some("Good to go".into());
    let mut f = opened(&stages);
    let screen = f.screen();
    assert!(screen.contains("Good to go (ready)"), "{screen}");
    assert!(screen.contains("in progress (in-progress)"), "{screen}");
    assert!(!screen.contains("(open)"), "{screen}");
    assert!(!screen.contains("(planning)"), "{screen}");
    assert!(!screen.contains("blinks"), "{screen}");

    // Narrow: "in progress (in-progress)" does not fit, so the id goes and the name stays.
    f.resize(34, 24);
    let screen = f.screen();
    assert!(!screen.contains("(in-progress)"), "{screen}");
    assert!(screen.contains("in progress"), "{screen}");
}
