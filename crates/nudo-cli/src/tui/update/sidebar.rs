//! Keys in the sidebar: the arrows go through the views, and edit and delete act on the
//! project of the view.

use super::Selected;
use crate::tui::app::{App, Input, InputKind, Modal, SidebarSearch, View};
use crate::tui::components::Outcome;
use crate::tui::shared::effect::Effect;
use crate::tui::shared::keymap::{Action, PAGE};
use ratatui::crossterm::event::{KeyCode, KeyEvent};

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
            app.leave_sidebar();
            None
        }
        Action::FocusLeft
        | Action::PageDown
        | Action::PageUp
        | Action::Top
        | Action::Bottom
        | Action::Fold => None,
        // The sidebar searches its projects, not the tasks (ADR 0125).
        Action::Search => {
            app.open(Modal::SidebarSearch(SidebarSearch::new(app.list().view())));
            None
        }
        Action::Delete => delete_project(app),
        Action::EditTitle => {
            rename_project(app);
            None
        }
        _ if action.on_subtask() => None,
        _ => super::list::key(app, action, selected),
    }
}

/// A key while the sidebar's search is open: the arrows move the highlight, `enter` opens the
/// view highlighted and goes to its tasks, `esc` closes the search and anything else is typed.
pub(super) fn search_key(
    app: &mut App,
    mut search: SidebarSearch,
    key: KeyEvent,
) -> Option<Effect> {
    let step = match key.code {
        KeyCode::Up => Some(-1),
        KeyCode::Down => Some(1),
        KeyCode::PageUp => Some(-PAGE),
        KeyCode::PageDown => Some(PAGE),
        _ => None,
    };
    if let Some(delta) = step {
        app.step_sidebar_highlight(&mut search, delta);
        app.open(Modal::SidebarSearch(search));
        return None;
    }
    let before = search.field().text().to_string();
    match search.field_mut().handle_key(key) {
        Outcome::Cancel => {
            app.reveal_sidebar_again();
            None
        }
        Outcome::Submit(_) => {
            let Some(view) = app.sidebar_highlight(&search) else {
                // Nothing matches: there is nothing to open.
                app.open(Modal::SidebarSearch(search));
                return None;
            };
            app.leave_sidebar();
            app.reveal_sidebar_again();
            let changed = view != app.list().view() && app.set_view(view);
            app.view_changed(changed)
        }
        Outcome::Consumed | Outcome::Ignored => {
            if search.field().text() != before {
                search.text_changed();
                app.sidebar_to_top();
            }
            app.open(Modal::SidebarSearch(search));
            None
        }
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
