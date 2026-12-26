//! The factory view: the list grouped by stage, one section per stage.

use std::collections::HashMap;

use nudo_core::model::{StageDef, StageId, Task, TaskId};

use super::grouped::Grouped;
use super::{CompletedFilter, Data, ListView, RowsChanged, SectionKey};
use crate::tui::shared::factory_layout::FactoryLayout;

impl ListView {
    /// How the factory view is drawn.
    pub fn factory_layout(&self) -> FactoryLayout {
        self.factory_layout
    }

    /// Draws the factory view another way. The rows are the same.
    pub(in crate::tui::app) fn set_factory_layout(&mut self, layout: FactoryLayout) {
        self.factory_layout = layout;
    }

    /// Takes the stages the view's project has, which order the factory view's sections.
    pub(super) fn set_stage_order(&mut self, data: &Data) {
        self.stages = data.view_stage_defs(self.view);
    }

    /// The section of a stage: the sections sort by their rank, which is the position of the
    /// stage in the view's stages; any other id follows, alphabetically, and `unknown` is
    /// last.
    pub(super) fn stage_key(&self, stage: StageId) -> SectionKey {
        let rank = if stage == StageId::UNKNOWN {
            u16::MAX
        } else {
            self.stages
                .iter()
                .position(|def| def.id == stage)
                .unwrap_or(self.stages.len())
                .try_into()
                .unwrap_or(u16::MAX - 1)
        };
        SectionKey::Stage(rank, stage)
    }

    /// The name of a stage's section: the one the view's project gives it.
    pub(super) fn stage_title(&self, stage: StageId) -> String {
        let def: Option<&StageDef> = self.stages.iter().find(|def| def.id == stage);
        crate::i18n::stage_label(stage, def)
    }

    /// Whether the view has a factory: it is a project's view and the project has a stage
    /// besides the mandatory ones, as `Project::has_factory` says. Today, Upcoming and All
    /// have none.
    pub fn factory_available(&self) -> bool {
        self.stages.iter().any(|def| !def.is_mandatory())
    }

    /// Whether the list is the factory view: wanted, and the view has a factory.
    pub fn factory(&self) -> bool {
        self.factory_wanted && self.factory_available()
    }

    /// Whether the user wants the factory view, which is what `tui.json` remembers.
    pub fn factory_wanted(&self) -> bool {
        self.factory_wanted
    }

    /// Shows or hides the factory view, from its first task. Returns the rows when it
    /// changed.
    pub(in crate::tui::app) fn set_factory(
        &mut self,
        on: bool,
        data: &Data,
    ) -> Option<RowsChanged> {
        if self.factory_wanted == on {
            return None;
        }
        self.factory_wanted = on;
        let rows = self.refresh(data);
        self.select_first_task();
        Some(rows)
    }

    /// Whether the factory view leaves a task out: it lists only those with a stage and
    /// the completed ones finished in the factory that the `c` filter shows.
    pub(super) fn factory_hides(&self, task: &Task) -> bool {
        self.factory()
            && if task.is_completed() {
                !self.finished_in_factory(task)
            } else {
                task.stage.is_none()
            }
    }

    /// Whether a task was finished in the factory and the `c` filter shows it.
    fn finished_in_factory(&self, task: &Task) -> bool {
        task.completed_from
            .is_some_and(StageId::finished_in_factory)
            && self.done_section(task, self.done).is_some()
    }

    /// The section of a task in the factory view: its stage's, or the completed ones'.
    pub(super) fn stage_section(&self, task: &Task) -> Option<SectionKey> {
        if !self.factory() {
            return None;
        }
        if task.is_completed() {
            self.finished_in_factory(task)
                .then_some(SectionKey::FactoryDone)
        } else {
            task.stage.map(|stage| self.stage_key(stage))
        }
    }

    /// Whether a subtask goes under its parent: always, but in the factory view, where it
    /// does only if the parent is in the same stage's section.
    pub(super) fn nests_under(&self, task: &Task, parent: &Task) -> bool {
        !self.factory() || task.stage == parent.stage
    }

    /// The tasks by id, to find the parent of a subtask.
    pub(super) fn by_id<'a>(shown: &[&'a Task]) -> HashMap<TaskId, &'a Task> {
        shown.iter().map(|t| (t.id, *t)).collect()
    }

    /// In the factory view, the Completed section is there even when empty, unless `c`
    /// hides it. The stages have a section only while a task shown is in them.
    pub(super) fn seed_done(&self, grouped: &mut Grouped) {
        if self.factory() && self.done != CompletedFilter::Hidden {
            grouped.sections.entry(SectionKey::FactoryDone).or_default();
        }
    }
}
