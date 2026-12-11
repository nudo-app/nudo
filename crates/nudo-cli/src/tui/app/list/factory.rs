//! The factory view (ADR 0097): the list grouped by stage, one section per stage.

use std::collections::HashMap;

use nudo_core::model::{StageId, Task, TaskId};

use super::grouped::Grouped;
use super::{CompletedFilter, Data, ListView, RowsChanged, SectionKey};

impl SectionKey {
    /// The section of a stage: the sections sort by their rank, which is the position of the
    /// stage in the flow; any other id (from a newer server) follows, alphabetically, and
    /// `unknown` is last.
    pub(super) fn stage(stage: StageId) -> Self {
        let rank = if stage == StageId::UNKNOWN {
            u16::MAX
        } else {
            stage
                .flow_rank()
                .unwrap_or(StageId::FLOW.len())
                .try_into()
                .unwrap_or(u16::MAX - 1)
        };
        Self::Stage(rank, stage)
    }
}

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

    /// Whether the factory view leaves a task out: it lists only those with a stage and
    /// the completed ones finished in the factory today or yesterday.
    pub(super) fn factory_hides(&self, task: &Task) -> bool {
        self.factory
            && if task.is_completed() {
                !self.finished_in_factory(task)
            } else {
                task.stage.is_none()
            }
    }

    /// The completed filter that applies: in the factory view the window is always
    /// today's and yesterday's, whatever `c` says, as the TUI loads no more.
    pub(super) fn done_in_factory(&self, done: CompletedFilter) -> CompletedFilter {
        if self.factory {
            CompletedFilter::Recent
        } else {
            done
        }
    }

    /// Whether a task was finished in the factory today or yesterday.
    fn finished_in_factory(&self, task: &Task) -> bool {
        task.completed_from
            .is_some_and(StageId::finished_in_factory)
            && self.done_section(task, CompletedFilter::Recent).is_some()
    }

    /// The section of a task in the factory view: its stage's, or the completed ones'.
    pub(super) fn stage_section(&self, task: &Task) -> Option<SectionKey> {
        if !self.factory {
            return None;
        }
        if task.is_completed() {
            self.finished_in_factory(task)
                .then_some(SectionKey::FactoryDone)
        } else {
            task.stage.map(SectionKey::stage)
        }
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
            for stage in StageId::FLOW {
                grouped
                    .sections
                    .entry(SectionKey::stage(stage))
                    .or_default();
            }
            grouped.sections.entry(SectionKey::FactoryDone).or_default();
        }
    }
}
