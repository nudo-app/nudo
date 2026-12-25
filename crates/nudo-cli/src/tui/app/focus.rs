//! Where the user is: the panel the keys act on, what they act on there, and what the
//! footer hints depend on.

use nudo_core::model::{StageId, Task, TaskId};
use ratatui::crossterm::event::KeyEvent;

use super::{App, DetailItem, Modal, Row, RowId, SectionKey, View};
use crate::tui::shared::keymap::{self, Action};

/// Where the user is, to tell afterwards whether they moved on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Viewpoint {
    pub(super) view: View,
    pub(super) focus: Focus,
    /// `None` only when the list has no rows.
    pub(super) selected: Option<RowId>,
    /// The open task and its highlighted subtask or comment.
    pub(super) detail: Option<(TaskId, Option<DetailItem>)>,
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

/// What `o` would do to the task the keys act on, for the footer to say so.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenHint {
    /// Hand the task to the factory: move it to `open`.
    Open,
    /// Take the task back: clear its stage.
    TakeBack,
}

/// What the footer hints depend on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "independent facts the footer hints depend on, not a state machine"
)]
pub struct HintContext {
    pub focus: Focus,
    pub target: Target,
    /// A search is narrowing the list.
    pub filtered: bool,
    pub task_open: bool,
    /// The view is a project that can be deleted.
    pub project_deletable: bool,
    /// The list is grouped by stage, which has no search.
    pub factory: bool,
    /// A comment of the open task is highlighted, with the keys on the open task.
    pub comment: bool,
    /// Whether the user may edit the highlighted comment, and delete it.
    pub comment_rights: (bool, bool),
    /// `j`/`k` can move the task selected in the list.
    pub reorderable: bool,
    /// What `o` does to the task, when its project has a factory and the key can move it.
    pub open: Option<OpenHint>,
}

impl App {
    /// The state of the keys, for the footer to offer only those that do something.
    pub fn hint_context(&self) -> HintContext {
        let target = match self.list.selected_row() {
            Some(Row::Section { collapsed, .. }) if self.focus != Focus::Detail => {
                Target::Section {
                    collapsed: *collapsed,
                }
            }
            _ => self
                .task_target()
                .map_or(Target::Nothing, |t| Target::Task {
                    completed: t.is_completed(),
                }),
        };
        HintContext {
            focus: self.focus,
            target,
            filtered: self.search_active(),
            task_open: self.detail_open(),
            project_deletable: self.deletable_project().is_some(),
            factory: self.list.factory(),
            comment: self.focus == Focus::Detail && self.detail_comment().is_some(),
            comment_rights: (self.detail_comment())
                .map_or((false, false), |comment| self.may_change(comment)),
            reorderable: self.reorderable(),
            open: self.open_hint(),
        }
    }

    /// What `o` does to the task the keys act on, if its project has a factory and the task
    /// is not completed nor in a stage `o` leaves alone: the rule of the key itself.
    fn open_hint(&self) -> Option<OpenHint> {
        let task = self.task_target()?;
        if !self.data().has_factory(task.project_id) {
            return None;
        }
        match self.open_target(task) {
            Ok((Some(StageId::OPEN | StageId::NEEDS_INPUT), _)) => Some(OpenHint::Open),
            Ok((None, _)) => Some(OpenHint::TakeBack),
            _ => None,
        }
    }

    /// Whether `j`/`k` can move the task selected in the list: not a completed one nor
    /// a search result, which have no order, and a top-level one only in a project's
    /// view and outside the sections sorted by due date or grouped by stage.
    fn reorderable(&self) -> bool {
        let Some(task) = self.selected_task() else {
            return false;
        };
        if self.focus != Focus::List || task.is_completed() || self.searched() {
            return false;
        }
        if task.parent_id.is_some() {
            return true;
        }
        matches!(self.list.view(), View::Project(_))
            && self.list.siblings(task.id).is_some_and(|s| {
                !matches!(
                    s.section,
                    Some(SectionKey::Overdue | SectionKey::Upcoming | SectionKey::Stage(..))
                )
            })
    }

    /// The task `key` would mark done or not done as things are now, if it is `x` on
    /// a task; a section header, the sidebar or anything open over the panels take it
    /// otherwise.
    pub fn toggle_target(&self, key: KeyEvent) -> Option<TaskId> {
        let toggles = self.modal == Modal::None
            && self.focus != Focus::Sidebar
            && keymap::action(key) == Some(Action::ToggleDone);
        toggles.then(|| self.task_target()).flatten().map(|t| t.id)
    }

    /// The task the keys for a task act on: in the open task its highlighted subtask or
    /// itself, in the list the selected row's task (none on a section header).
    fn task_target(&self) -> Option<&Task> {
        if self.focus == Focus::Detail {
            self.detail_subtask().or(self.open_task())
        } else {
            self.selected_task()
        }
    }
}
