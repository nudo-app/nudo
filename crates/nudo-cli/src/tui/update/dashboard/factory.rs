//! The keys of the Factory tab: `↑`/`↓` move between stages, `b` toggles blink,
//! `e` renames (a double click on a row does too), `c` chooses its colour, `a` adds a stage after the selected one, `k`/`j`
//! move it, `delete` or `backspace` deletes it and `i` sets up the template, asking first when it would replace stages. Every change sends the whole list of stages
//! (`Effect::SetStages`), so a refusal such as a stage that still has tasks shows in the
//! footer as the server says it. What is shown follows from the reload that comes after.

use std::collections::BTreeMap;
use std::time::Instant;

use nudo_core::api::SetStages;
use nudo_core::color::tone_colors;
use nudo_core::model::{ProjectId, StageDef, StageId};
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::Position;

use crate::i18n::stage_label;
use crate::tui::app::{
    App, ClickTarget, ColorTarget, FactoryStages, Input, InputKind, Modal, View, stage_list,
};
use crate::tui::components::Outcome;
use crate::tui::components::color_picker::{Chosen, ColorPicker};
use crate::tui::components::confirm::Confirm;
use crate::tui::components::picker::{Destination, Picker, Purpose};
use crate::tui::shared::effect::Effect;

pub(super) fn key(app: &mut App, key: KeyEvent) -> Option<Effect> {
    let factory = app.factory_stages()?;
    let selected = factory.stages.get(app.factory_row())?.clone();
    match key.code {
        KeyCode::Up => app.move_stage(-1),
        KeyCode::Down => app.move_stage(1),
        KeyCode::Char('b') => {
            let blink = !selected.blink;
            let stages = stage_list::edited(&factory.stages, selected.id, |s| s.blink = blink);
            return Some(set(&factory, stages));
        }
        KeyCode::Char('e') => rename(app, &factory, &selected),
        KeyCode::Char('c') => {
            let name = stage_label(selected.id, Some(&selected));
            let on_light = app.chrome().theme().is_light();
            let shown = selected
                .color_light
                .filter(|_| on_light)
                .unwrap_or(selected.color);
            let picker = ColorPicker::new(name, shown, selected.tone, on_light);
            let target = ColorTarget::Stage(factory.project, selected.id);
            app.open(Modal::Color { target, picker });
        }
        KeyCode::Char('a') => {
            let kind = InputKind::NewStage(factory.project, selected.id);
            app.open(Modal::Input(Input::new(kind, "")));
        }
        KeyCode::Char('k') => return move_stage(&factory, selected.id, true),
        KeyCode::Char('j') => return move_stage(&factory, selected.id, false),
        KeyCode::Backspace | KeyCode::Delete => return delete(app, &factory, &selected),
        KeyCode::Char('i') => return template(app, &factory),
        _ => {}
    }
    None
}

/// A press on a row of the Factory tab selects its stage, and a second one on the same row
/// within the double-click time opens the editor of its name, `open` and `needs-input`
/// included. A press anywhere else only forgets the last click.
pub(in crate::tui::update) fn press(app: &mut App, at: Position, now: Instant) {
    let last = app.take_click();
    let stage = (app.frame_map().factory_rows.iter())
        .find(|(area, _)| area.contains(at))
        .map(|&(_, stage)| stage);
    let Some(stage) = stage else {
        return;
    };
    app.select_stage(stage);
    let target = ClickTarget::Stage(stage);
    if !App::is_double_click(target, now, last) {
        app.remember_click(target, now);
        return;
    }
    if let Some(factory) = app.factory_stages()
        && let Some(def) = factory.stages.iter().find(|s| s.id == stage)
    {
        rename(app, &factory, def);
    }
}

/// Hands the key to the question of `o` about setting up a factory; a yes opens the Factory
/// tab of the project, and a no or `Esc` closes it.
pub(in crate::tui) fn set_up_key(
    app: &mut App,
    mut question: Confirm<ProjectId>,
    key: KeyEvent,
) -> Option<Effect> {
    match question.handle_key(key) {
        Outcome::Submit(project) => app.open_factory(project),
        Outcome::Cancel => {}
        Outcome::Consumed | Outcome::Ignored => app.open(Modal::SetUpFactory(question)),
    }
    None
}

/// The effect that makes `stages` the stages of the project, with no tasks to move.
fn set(factory: &FactoryStages, stages: Vec<StageDef>) -> Effect {
    Effect::SetStages {
        project: factory.project,
        set: SetStages {
            stages,
            moves: BTreeMap::new(),
        },
    }
}

/// Sets up the template: at once on a project with only the mandatory stages; on one with
/// stages of its own, after asking, in place of them all, and the tasks of the stages that
/// go are left with no stage. Nothing when the stages are the template already.
fn template(app: &mut App, factory: &FactoryStages) -> Option<Effect> {
    if !factory.stages.iter().any(|s| !s.is_mandatory()) {
        return Some(set(factory, stage_list::with_template(&factory.stages)));
    }
    let stages = stage_list::with_template(&StageDef::MANDATORY);
    if stages == factory.stages {
        app.set_status(fl!("tui-factory-template-already"), false);
        return None;
    }
    let moves = (factory.stages.iter())
        .filter(|old| !stages.iter().any(|s| s.id == old.id))
        .map(|old| (old.id, None))
        .collect();
    let reset = Effect::SetStages {
        project: factory.project,
        set: SetStages { stages, moves },
    };
    let name = app.view_title(View::Project(factory.project));
    let question = Confirm::new(
        name,
        |name| fl!("tui-confirm-reset-stages", name = name),
        reset,
    );
    app.open(Modal::Confirm(question));
    None
}

/// Moves the stage one place, unless it is at that end already.
fn move_stage(factory: &FactoryStages, id: StageId, up: bool) -> Option<Effect> {
    let stages = stage_list::moved(&factory.stages, id, up);
    (stages != factory.stages).then(|| set(factory, stages))
}

/// Opens the input for the name of the stage, with the one it has.
fn rename(app: &mut App, factory: &FactoryStages, stage: &StageDef) {
    let kind = InputKind::StageName(factory.project, stage.id);
    let name = stage.name.as_deref().unwrap_or_default();
    app.open(Modal::Input(Input::new(kind, name)));
}

/// Sets the name of a stage, or removes it when `text` is empty.
pub(in crate::tui::update) fn set_name(
    app: &App,
    project: ProjectId,
    id: StageId,
    text: &str,
) -> Option<Effect> {
    let factory = app.factory_stages().filter(|f| f.project == project)?;
    let name = (!text.is_empty()).then(|| text.to_owned());
    let stages = stage_list::edited(&factory.stages, id, |s| s.name = name);
    Some(set(&factory, stages))
}

/// Sets the colours of a stage: a tone swatch gives it a tone and a pair swatch its two
/// colours and no tone; the field only the colour of the background it was on, and the other
/// one stays as it was. `None` when nothing changes.
pub(in crate::tui::update) fn set_color(
    app: &App,
    project: ProjectId,
    id: StageId,
    chosen: Chosen,
) -> Option<Effect> {
    let factory = app.factory_stages().filter(|f| f.project == project)?;
    let stages = stage_list::edited(&factory.stages, id, |s| {
        let before = (s.color, s.color_light);
        match chosen {
            Chosen::Tone(tone) => {
                let pair = tone_colors(tone);
                (s.color, s.color_light, s.tone) = (pair.dark, Some(pair.light), Some(tone));
                return;
            }
            Chosen::Pair(pair) => {
                (s.color, s.color_light, s.tone) = (pair.dark, Some(pair.light), None);
                return;
            }
            Chosen::Dark(color) => s.color = color,
            Chosen::Light(color) => s.color_light = Some(color),
            // Only the picker of a label says it.
            Chosen::Fixed(_) => return,
        }
        // A colour of its own: the stage stops following a tone.
        if (s.color, s.color_light) != before {
            s.tone = None;
        }
    });
    (stages != factory.stages).then(|| set(&factory, stages))
}

/// Adds the stage `text` names after `after`, or says in the footer why it can't.
pub(in crate::tui::update) fn add(
    app: &mut App,
    project: ProjectId,
    after: StageId,
    text: &str,
) -> Option<Effect> {
    let factory = app.factory_stages().filter(|f| f.project == project)?;
    let Some(id) = StageId::parse(text) else {
        app.set_status(fl!("cli-invalid-stage-id", id = text), true);
        return None;
    };
    let Some(stages) = stage_list::added(&factory.stages, after, id) else {
        app.set_status(fl!("cli-stage-exists", id = id.as_str()), true);
        return None;
    };
    app.select_stage(id);
    Some(set(&factory, stages))
}

/// What choosing where the tasks of a deleted stage go does: the list without it, and the
/// tasks moved to `to`, which is another stage or none.
pub(in crate::tui::update) fn delete_to(
    app: &App,
    project: ProjectId,
    stage: StageId,
    to: Option<StageId>,
) -> Option<Effect> {
    let factory = app.factory_stages().filter(|f| f.project == project)?;
    Some(Effect::SetStages {
        project,
        set: SetStages {
            stages: stage_list::without(&factory.stages, stage),
            moves: BTreeMap::from([(stage, to)]),
        },
    })
}

/// Deletes the stage: not a mandatory one, a stage with no open tasks after asking, and one
/// with tasks after asking where they go.
fn delete(app: &mut App, factory: &FactoryStages, stage: &StageDef) -> Option<Effect> {
    let name = stage_label(stage.id, Some(stage));
    if stage.is_mandatory() {
        app.set_status(fl!("tui-factory-mandatory", name = name.as_str()), true);
        return None;
    }
    if app.data().open_in_stage(factory.project, stage.id) == 0 {
        let gone = set(factory, stage_list::without(&factory.stages, stage.id));
        let question = Confirm::new(
            name,
            |name| fl!("tui-confirm-delete-stage", name = name),
            gone,
        );
        app.open(Modal::Confirm(question));
        return None;
    }
    let mut targets: Vec<(Destination, String)> = (factory.stages.iter())
        .filter(|s| s.id != stage.id)
        .map(|s| (Destination::Stage(Some(s.id)), stage_label(s.id, Some(s))))
        .collect();
    targets.push((Destination::Stage(None), fl!("tui-picker-no-stage")));
    let purpose = Purpose::StageTasks {
        project: factory.project,
        stage: stage.id,
        name,
    };
    app.open(Modal::Pick(Picker::new(purpose, targets)));
    None
}
