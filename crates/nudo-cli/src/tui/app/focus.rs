//! Where the user is: the panel the keys act on, what they act on there, and what the
//! footer hints depend on.

use nudo_core::model::{Task, TaskId};

use super::{App, Row, RowId, View};

/// Where the user is, to tell afterwards whether they moved on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Viewpoint {
    pub(super) view: View,
    pub(super) focus: Focus,
    /// `None` only when the list has no rows.
    pub(super) selected: Option<RowId>,
    /// The open task and its highlighted subtask.
    pub(super) detail: Option<(TaskId, Option<TaskId>)>,
}

/// The panel the keys act on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    Sidebar,
    List,
    Detail,
}

/// What `space` and the other keys for a task act on right now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Nothing,
    Section { collapsed: bool },
    Task { completed: bool },
}

/// What the footer hints depend on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "four independent facts the footer hints depend on, not a state machine"
)]
pub struct HintContext {
    pub focus: Focus,
    pub target: Target,
    /// A search is narrowing the list.
    pub filtered: bool,
    pub task_open: bool,
    /// The view is a project that can be deleted.
    pub project_deletable: bool,
    /// The open task is a subtask whose parent the view lists.
    pub to_parent: bool,
}

impl App {
    /// The state of the keys, for the footer to offer only those that do something.
    pub fn hint_context(&self) -> HintContext {
        let task = |t: &Task| Target::Task {
            completed: t.is_completed(),
        };
        let target = if self.focus == Focus::Detail {
            self.detail_subtask()
                .or(self.open_task())
                .map_or(Target::Nothing, task)
        } else {
            match self.list.selected_row() {
                Some(Row::Section { collapsed, .. }) => Target::Section {
                    collapsed: *collapsed,
                },
                _ => self.selected_task().map_or(Target::Nothing, task),
            }
        };
        HintContext {
            focus: self.focus,
            target,
            filtered: self.search_active(),
            task_open: self.detail_open(),
            project_deletable: self.deletable_project().is_some(),
            to_parent: self.parent_in_view().is_some(),
        }
    }
}
