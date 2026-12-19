//! The range of tasks marked with `shift+↑`/`shift+↓`, to act on them together.
//!
//! A range holds tasks that are siblings: the same parent and project as the task it started
//! on (the anchor), in the same section of the list and, as that task, open or completed.
//! The subtasks shown under a task of the range travel with it, so they never join it.
//! Whatever changes the rows ([`ListView::refresh`]) drops the tasks that no longer fit, and a
//! range of fewer than two is no range.

use nudo_core::model::{ProjectId, Task, TaskId};

use super::{ListView, Row};
use crate::tui::app::data::Data;

/// The tasks marked, in list order, and what they have in common.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Marked {
    /// The task the range grows from: the cursor is at its other end.
    anchor: TaskId,
    ids: Vec<TaskId>,
    parent: Option<TaskId>,
    project: ProjectId,
    completed: bool,
    /// The indent of their rows.
    depth: u8,
    /// They are the subtasks of the open task, marked in its detail: the rows of the list
    /// have nothing to do with them.
    detail: bool,
}

impl Marked {
    fn starting_at(task: &Task, depth: u8, detail: bool) -> Self {
        Self {
            anchor: task.id,
            ids: vec![task.id],
            parent: task.parent_id,
            project: task.project_id,
            completed: task.is_completed(),
            depth,
            detail,
        }
    }

    /// Whether `task` is a sibling of the range.
    fn fits(&self, task: &Task) -> bool {
        task.parent_id == self.parent
            && task.project_id == self.project
            && task.is_completed() == self.completed
    }
}

impl ListView {
    /// The tasks marked, in list order; none when there is no range.
    pub fn marked(&self) -> &[TaskId] {
        self.marked.as_ref().map_or(&[], |marked| &marked.ids)
    }

    /// Whether the task is in the range.
    pub fn is_marked(&self, id: TaskId) -> bool {
        self.marked().contains(&id)
    }

    /// Forgets the range. Returns whether there was one.
    pub(in crate::tui::app) fn clear_marked(&mut self) -> bool {
        self.marked.take().is_some()
    }

    /// Takes the range, or starts one at the task selected. None when no task is selected.
    fn take_marked(&mut self, data: &Data) -> Option<Marked> {
        let &Row::Task { id, depth, .. } = self.selected_row()? else {
            return None;
        };
        let task = data.task(id)?;
        Some(match self.marked.take() {
            Some(marked) if !marked.detail && self.position_of(marked.anchor).is_some() => marked,
            _ => Marked::starting_at(task, depth, false),
        })
    }

    /// Moves the selection to the next sibling in the direction, skipping the subtasks shown
    /// under the tasks it passes, and makes the range run from the anchor to it: the range
    /// grows as the cursor goes away from the anchor and shrinks as it comes back. With no
    /// range, the task selected is the anchor. When no sibling follows, nothing moves.
    /// Returns whether the selection moved.
    pub(in crate::tui::app) fn extend_marked(&mut self, down: bool, data: &Data) -> bool {
        let Some(marked) = self.take_marked(data) else {
            return false;
        };
        let Some(target) = self.next_sibling(&marked, down, data) else {
            self.marked = (marked.ids.len() > 1).then_some(marked);
            return false;
        };
        self.mark_through(marked, target, data)
    }

    /// Makes the range run from the anchor to the task at row `target`, as the keys would if
    /// the cursor went there: the same rules, so a task that does not fit the range changes
    /// nothing. With no range, the task selected is the anchor. Returns whether the selection
    /// moved.
    pub(in crate::tui::app) fn extend_marked_to(&mut self, target: usize, data: &Data) -> bool {
        let Some(marked) = self.take_marked(data) else {
            return false;
        };
        let fits = match self.rows.get(target) {
            Some(Row::Task { id, depth, .. }) if *depth == marked.depth => {
                data.task(*id).is_some_and(|task| marked.fits(task))
            }
            _ => false,
        };
        if !fits {
            self.marked = (marked.ids.len() > 1).then_some(marked);
            return false;
        }
        self.mark_through(marked, target, data)
    }

    /// Marks the tasks of the range's level from its anchor to row `target`, and selects it.
    fn mark_through(&mut self, marked: Marked, target: usize, data: &Data) -> bool {
        let Some(anchor) = self.position_of(marked.anchor) else {
            self.marked = (marked.ids.len() > 1).then_some(marked);
            return false;
        };
        let (from, to) = (anchor.min(target), anchor.max(target));
        // The keys stop at a section header, so a click does not go past one either.
        if self.rows[from..=to]
            .iter()
            .any(|row| matches!(row, Row::Section { .. }))
        {
            self.marked = (marked.ids.len() > 1).then_some(marked);
            return false;
        }
        let ids: Vec<TaskId> = self.rows[from..=to]
            .iter()
            .filter_map(|row| match row {
                Row::Task { id, depth, .. } if *depth == marked.depth => Some(*id),
                _ => None,
            })
            .filter(|id| data.task(*id).is_some_and(|task| marked.fits(task)))
            .collect();
        self.marked = (ids.len() > 1).then_some(Marked { ids, ..marked });
        self.select_row(target);
        true
    }

    /// As [`Self::extend_marked`], among the `siblings` the detail lists as the subtasks of
    /// the open task, in order, with `cursor` the one highlighted. Returns the subtask to
    /// highlight when the range moved.
    pub(in crate::tui::app) fn extend_marked_among(
        &mut self,
        siblings: &[TaskId],
        cursor: TaskId,
        down: bool,
        data: &Data,
    ) -> Option<TaskId> {
        let at = siblings.iter().position(|id| *id == cursor)?;
        let task = data.task(cursor)?;
        let marked = match self.marked.take() {
            Some(marked) if marked.detail && siblings.contains(&marked.anchor) => marked,
            _ => Marked::starting_at(task, 0, true),
        };
        let next = if down {
            at.checked_add(1)
        } else {
            at.checked_sub(1)
        };
        let target = next.filter(|next| {
            siblings
                .get(*next)
                .and_then(|id| data.task(*id))
                .is_some_and(|task| marked.fits(task))
        });
        let anchor = siblings.iter().position(|id| *id == marked.anchor);
        let (Some(target), Some(anchor)) = (target, anchor) else {
            self.marked = (marked.ids.len() > 1).then_some(marked);
            return None;
        };
        let ids: Vec<TaskId> = siblings[anchor.min(target)..=anchor.max(target)]
            .iter()
            .copied()
            .filter(|id| data.task(*id).is_some_and(|task| marked.fits(task)))
            .collect();
        self.marked = (ids.len() > 1).then_some(Marked { ids, ..marked });
        Some(siblings[target])
    }

    /// The row of the next sibling of the range from the selection, in the direction.
    fn next_sibling(&self, marked: &Marked, down: bool, data: &Data) -> Option<usize> {
        let mut at = self.selected;
        loop {
            at = if down {
                at.checked_add(1)?
            } else {
                at.checked_sub(1)?
            };
            match self.rows.get(at)? {
                // The subtasks of the task it passes.
                Row::Task { depth, .. } if *depth > marked.depth => {}
                Row::Task { id, depth, .. } if *depth == marked.depth => {
                    return data.task(*id).filter(|t| marked.fits(t)).map(|_| at);
                }
                _ => return None,
            }
        }
    }

    /// Takes out of the range the tasks that left the list or stopped being siblings of the
    /// others, after the rows were rebuilt; with fewer than two left there is no range.
    pub(super) fn prune_marked(&mut self, data: &Data) {
        let Some(marked) = self.marked.as_mut() else {
            return;
        };
        let rows = &self.rows;
        let siblings = marked.clone();
        marked.ids.retain(|id| {
            let shown = siblings.detail
                || rows.iter().any(
                |row| matches!(row, Row::Task { id: t, depth, .. } if t == id && *depth == siblings.depth),
            );
            shown && data.task(*id).is_some_and(|task| siblings.fits(task))
        });
        if marked.ids.len() < 2 {
            self.marked = None;
            return;
        }
        if !marked.ids.contains(&marked.anchor) {
            marked.anchor = marked.ids[0];
        }
    }
}
