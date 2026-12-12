//! The keys of the Labels tab: `↑`/`↓` move between labels, `enter` renames, `c` chooses
//! its colour and `delete` or `backspace` deletes it, after asking. Each change goes to the
//! server as one `Effect::UpdateLabel` or `Effect::DeleteLabel`, so a refusal such as a name
//! that another label has shows in the footer as the server says it. What is shown follows
//! from the reload that comes after (ADR 0144).

use nudo_core::api::UpdateLabel;
use nudo_core::model::{LabelId, LabelSummary};
use ratatui::crossterm::event::{KeyCode, KeyEvent};

use crate::tui::app::{App, ColorTarget, Input, InputKind, Modal};
use crate::tui::components::color_picker::{Chosen, ColorPicker};
use crate::tui::components::confirm::Confirm;
use crate::tui::shared::effect::Effect;

pub(super) fn key(app: &mut App, key: KeyEvent) -> Option<Effect> {
    match key.code {
        KeyCode::Up => app.move_label(-1),
        KeyCode::Down => app.move_label(1),
        KeyCode::Enter | KeyCode::Char('c') | KeyCode::Backspace | KeyCode::Delete => {
            let selected = app.dashboard().label()?.clone();
            match key.code {
                KeyCode::Enter => rename(app, &selected),
                KeyCode::Char('c') => choose_color(app, &selected),
                _ => delete(app, &selected),
            }
        }
        _ => {}
    }
    None
}

/// Opens the input for the name of the label, with the one it has.
fn rename(app: &mut App, label: &LabelSummary) {
    let kind = InputKind::LabelName(label.label.id);
    app.open(Modal::Input(Input::new(kind, &label.label.name)));
}

/// Opens the colour popup of the label, on its colour.
fn choose_color(app: &mut App, label: &LabelSummary) {
    let theme = app.chrome().theme();
    let picker = ColorPicker::for_label(label.label.name.clone(), Some(label.label.color), theme);
    let target = ColorTarget::Label(label.label.id);
    app.open(Modal::Color { target, picker });
}

/// Asks before deleting the label, which goes off all its tasks.
fn delete(app: &mut App, label: &LabelSummary) {
    let effect = Effect::DeleteLabel {
        id: label.label.id,
        name: label.label.name.clone(),
    };
    let count = label.open_tasks;
    let question = Confirm::new(
        label.label.name.clone(),
        |name| fl!("tui-confirm-delete-label", name = name, count = count),
        effect,
    );
    app.open(Modal::Confirm(question));
}

/// The label `id` as the tab has it.
fn find(app: &App, id: LabelId) -> Option<&LabelSummary> {
    app.dashboard()
        .labels()?
        .iter()
        .find(|summary| summary.label.id == id)
}

/// Renames the label `id` to `text`. Nothing when it is the name it has, or a reload took
/// the label away.
pub(in crate::tui::update) fn set_name(app: &App, id: LabelId, text: &str) -> Option<Effect> {
    let label = find(app, id)?;
    let name = text.trim();
    (name != label.label.name).then(|| Effect::UpdateLabel {
        id,
        name: label.label.name.clone(),
        patch: UpdateLabel {
            name: Some(name.to_owned()),
            color: None,
        },
    })
}

/// Sets the colour of the label `id` to what the popup chose. Nothing when it is the
/// colour it has, or a reload took the label away.
pub(in crate::tui::update) fn set_color(app: &App, id: LabelId, chosen: Chosen) -> Option<Effect> {
    let label = find(app, id)?;
    // Only the popup of a label says this; the others are for stages.
    let Chosen::Fixed(color) = chosen else {
        return None;
    };
    (color != label.label.color).then(|| Effect::UpdateLabel {
        id,
        name: label.label.name.clone(),
        patch: UpdateLabel {
            name: None,
            color: Some(color),
        },
    })
}
