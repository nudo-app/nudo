//! The factory view (ADR 0097): the list grouped by stage, one section per stage.

use std::collections::HashMap;

use nudo_core::model::{Stage, Task, TaskId};

use super::grouped::Grouped;
use super::{Data, ListView, RowsChanged, SectionKey};

impl ListView {
    /// Whether the list is the factory view.
    pub fn factory(&self) -> bool {
        self.factory
    }

    /// Shows or hides the factory view, from its first task. Returns the rows when it
    /// changed.
    pub(in crate::tui::app) fn set_factory(
        &mut self,
        on: bool,
        data: &Data,
    ) -> Option<RowsChanged> {
        if self.factory == on {
            return None;
        }
        self.factory = on;
        let rows = self.refresh(data);
        self.select_first_task();
        Some(rows)
    }

    /// Whether the factory view leaves a task out: it lists only those with a stage.
    pub(super) fn factory_hides(&self, task: &Task) -> bool {
        self.factory && task.stage.is_none()
    }

    /// The section of a task in the factory view: its stage's.
    pub(super) fn stage_section(&self, task: &Task) -> Option<SectionKey> {
        task.stage.filter(|_| self.factory).map(SectionKey::Stage)
    }

    /// Whether a subtask goes under its parent: always, but in the factory view, where it
    /// does only if the parent is in the same stage's section.
    pub(super) fn nests_under(&self, task: &Task, parent: &Task) -> bool {
        !self.factory || task.stage == parent.stage
    }

    /// The tasks by id, to find the parent of a subtask.
    pub(super) fn by_id<'a>(shown: &[&'a Task]) -> HashMap<TaskId, &'a Task> {
        shown.iter().map(|t| (t.id, *t)).collect()
    }

    /// In the factory view, a section for each stage, empty or not.
    pub(super) fn seed_stages(&self, grouped: &mut Grouped) {
        if self.factory {
            for stage in Stage::ALL {
                grouped
                    .sections
                    .entry(SectionKey::Stage(stage))
                    .or_default();
            }
        }
    }
}
