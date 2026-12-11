//! The keys of the Factory tab: `↑`/`↓` (`k`/`j`) move between stages, `b` toggles blink,
//! `enter` renames, `c` chooses its colour, `a` adds a stage after the selected one, `K`/`J`
//! move it, `d` or `delete` deletes it and `i` sets up the template. Every change sends the whole list of stages
//! (`Effect::SetStages`), so a refusal such as a stage that still has tasks shows in the
//! footer as the server says it. What is shown follows from the reload that comes after.

use std::collections::BTreeMap;

use nudo_core::api::SetStages;
use nudo_core::model::{ProjectId, StageDef, StageId};
use ratatui::crossterm::event::{KeyCode, KeyEvent};

use crate::i18n::stage_label;
use crate::tui::app::{App, FactoryStages, Input, InputKind, Modal, stage_list};
use crate::tui::components::color_picker::{Chosen, ColorPicker};
use crate::tui::components::confirm::Confirm;
use crate::tui::components::picker::{Destination, Picker, Purpose};
use crate::tui::shared::effect::Effect;

pub(super) fn key(app: &mut App, key: KeyEvent) -> Option<Effect> {
    let factory = app.factory_stages()?;
    let selected = factory.stages.get(app.factory_row())?.clone();
    match key.code {
        KeyCode::Up | KeyCode::Char('k') => app.move_stage(-1),
        KeyCode::Down | KeyCode::Char('j') => app.move_stage(1),
        KeyCode::Char('b') => {
            let blink = !selected.blink;
            let stages = stage_list::edited(&factory.stages, selected.id, |s| s.blink = blink);
            return Some(set(&factory, stages));
        }
        KeyCode::Enter => rename(app, &factory, &selected),
        KeyCode::Char('c') => {
            let name = stage_label(selected.id, Some(&selected));
            let on_light = app.chrome().theme().is_light();
            let shown = selected
                .color_light
                .filter(|_| on_light)
                .unwrap_or(selected.color);
            let picker = ColorPicker::new(name, shown, on_light);
            app.open(Modal::Color {
                project: factory.project,
                stage: selected.id,
                picker,
            });
        }
        KeyCode::Char('a') => {
            let kind = InputKind::NewStage(factory.project, selected.id);
            app.open(Modal::Input(Input::new(kind, "")));
        }
        KeyCode::Char('K') => return move_stage(&factory, selected.id, true),
        KeyCode::Char('J') => return move_stage(&factory, selected.id, false),
        KeyCode::Char('d') | KeyCode::Delete => return delete(app, &factory, &selected),
        KeyCode::Char('i') => {
            let stages = stage_list::with_template(&factory.stages);
            return (stages != factory.stages).then(|| set(&factory, stages));
        }
        _ => {}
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

/// Sets the colours of a stage: a swatch gives both; the field only the colour of the
/// background it was on, and the other one stays as it was. `None` when nothing changes.
pub(in crate::tui::update) fn set_color(
    app: &App,
    project: ProjectId,
    id: StageId,
    chosen: Chosen,
) -> Option<Effect> {
    let factory = app.factory_stages().filter(|f| f.project == project)?;
    let stages = stage_list::edited(&factory.stages, id, |s| match chosen {
        Chosen::Pair(dark, light) => (s.color, s.color_light) = (dark, Some(light)),
        Chosen::Dark(color) => s.color = color,
        Chosen::Light(color) => s.color_light = Some(color),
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
