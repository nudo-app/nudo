//! Keys in the sidebar: the arrows go through the views, and edit and delete act on the
//! project of the view.

use super::Selected;
use crate::tui::app::{App, Focus, Input, InputKind, Modal, View};
use crate::tui::shared::effect::Effect;
use crate::tui::shared::keymap::Action;

/// A key in the sidebar: the arrows go through the views, and edit and delete act on
/// the project. Other keys for a task do nothing, as the selected one is not what the user
/// is looking at here.
pub(super) fn key(app: &mut App, action: Action, selected: Selected) -> Option<Effect> {
    match action {
        Action::MoveDown | Action::MoveUp => {
            let step = if action == Action::MoveDown { 1 } else { -1 };
            let changed = app.step_view(step);
            app.view_changed(changed)
        }
        Action::FocusRight | Action::FollowLink | Action::Back => {
            app.set_focus(Focus::List);
            None
        }
        Action::FocusLeft
        | Action::PageDown
        | Action::PageUp
        | Action::Top
        | Action::Bottom
        | Action::Fold => None,
        Action::Delete => delete_project(app),
        Action::EditTitle => {
            rename_project(app);
            None
        }
        _ if action.on_subtask() => None,
        _ => super::list::key(app, action, selected),
    }
}

/// Opens the input to rename the project of the view, or says why it can't be.
fn rename_project(app: &mut App) {
    match app.deletable_project() {
        Some(id) => {
            let name = app.project_name(id).into_owned();
            app.open(Modal::Input(Input::new(InputKind::ProjectName(id), &name)));
        }
        None if matches!(app.list().view(), View::Project(_)) => {
            app.set_status(fl!("tui-error-inbox-rename"), true);
        }
        None => {}
    }
}

/// Asks to delete the project of the view, or says why it can't be.
fn delete_project(app: &mut App) -> Option<Effect> {
    let project = app.deletable_project();
    if project.is_none() && matches!(app.list().view(), View::Project(_)) {
        app.set_status(fl!("tui-error-inbox-delete"), true);
    }
    project.map(|id| Effect::AskDeleteProject {
        id,
        name: app.project_name(id).into_owned(),
    })
}
