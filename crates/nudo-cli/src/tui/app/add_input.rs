//! What the new-task input does with the app around it: its text and its chosen labels go
//! out with the task and come back if adding fails, and the labels it offers arrive from
//! the server after it opens.

use nudo_core::model::{ProjectId, Rgb};

use crate::tui::components::label_picker::LabelPicker;

use super::{AddPlace, App, Input, InputKind, Modal, Viewpoint};

impl App {
    /// The input of a new subtask typed in the open task, which the detail draws where the new
    /// subtask lands, with the input open or under the labels popup.
    pub(in crate::tui) fn subtask_draft(&self) -> Option<&Input> {
        let (Modal::Input(input) | Modal::AddLabels { input, .. }) = &self.modal else {
            return None;
        };
        let InputKind::Add {
            place: AddPlace::Detail(open),
            ..
        } = input.kind
        else {
            return None;
        };
        (self.open_task()?.id == open).then_some(input)
    }

    /// Drops the input of a new subtask if the task it was typed in is no longer the open one,
    /// or its parent is no longer that task or under it: a change from another client deleted
    /// or moved it, so the detail has no place for the draft.
    pub(super) fn drop_orphan_subtask_draft(&mut self) {
        let (Modal::Input(input) | Modal::AddLabels { input, .. }) = &self.modal else {
            return;
        };
        // A sibling typed in the list stays: if its parent is gone the server rejects it and
        // the text comes back, as with any failure.
        let InputKind::Add {
            parent: Some(parent),
            place: AddPlace::Detail(open),
            ..
        } = input.kind
        else {
            return;
        };
        let under = parent == open || self.detail_row_for(open, parent).is_some();
        if self.open_task().is_none_or(|task| task.id != open) || !under {
            self.modal = Modal::None;
            self.set_status(fl!("tui-add-parent-gone"), true);
        }
    }

    /// Takes the labels of the project the new-task input was opened for, if that input is
    /// still open for that project: a late answer for another one is ignored. They go
    /// most-used first, ties by name, and keep that order while the input is open.
    pub(in crate::tui) fn set_add_labels(
        &mut self,
        asked: Option<ProjectId>,
        labels: Vec<(String, Rgb, u64)>,
    ) {
        let Modal::Input(input) = &mut self.modal else {
            return;
        };
        let (project, draft) = match &mut input.kind {
            InputKind::Add { project, draft, .. } => (*project, draft),
            InputKind::Edit { project, draft, .. } => (Some(*project), draft),
            _ => return,
        };
        if project != asked {
            return;
        }
        let mut labels = labels;
        labels.sort_by_cached_key(|(name, _, open)| {
            (std::cmp::Reverse(*open), name.to_ascii_lowercase())
        });
        draft.labels = Some(
            labels
                .into_iter()
                .map(|(name, color, _)| (name, color))
                .collect(),
        );
    }

    /// Closes the edit of a task whose row is no longer in the list (deleted, done and
    /// hidden, moved, out of the filter): the row it is typed in is gone.
    pub(super) fn drop_orphan_edit(&mut self) {
        let (Modal::Input(input) | Modal::AddLabels { input, .. }) = &self.modal else {
            return;
        };
        let InputKind::Edit { id, .. } = input.kind else {
            return;
        };
        if !self.list.shows(id) {
            self.modal = Modal::None;
            self.set_status(fl!("tui-edit-row-gone"), true);
        }
    }

    /// The add input as its task goes to the server. Both the New task and the New subtask
    /// prompts close.
    pub fn take_added(&mut self) -> Option<Input> {
        let input = match &self.modal {
            Modal::Input(input) if matches!(input.kind, InputKind::Add { .. }) => input.clone(),
            _ => return None,
        };
        self.modal = Modal::None;
        Some(input)
    }

    /// Brings back the text of a task that could not be added: into the add input if it
    /// is open and empty, or by reopening the prompt if nothing else has been opened and
    /// the user is still at `viewpoint`. Returns whether it did.
    pub fn restore_added(&mut self, added: &Input, viewpoint: &Viewpoint) -> bool {
        let still = self.still_at(viewpoint);
        match &mut self.modal {
            Modal::Input(input)
                if matches!(input.kind, InputKind::Add { .. }) && input.field.text().is_empty() =>
            {
                restore_into(input, added);
                true
            }
            // The popup of labels over the input keeps it parked: it comes back to it, and
            // the popup is rebuilt with the labels restored, or `enter` would drop them.
            Modal::AddLabels { input, picker }
                if matches!(input.kind, InputKind::Add { .. }) && input.field.text().is_empty() =>
            {
                restore_into(input, added);
                if let Some(draft) = input.draft() {
                    let labels = draft.labels.clone().unwrap_or_default();
                    *picker = LabelPicker::draft(input.prompt().0, labels, &draft.chosen);
                }
                true
            }
            Modal::None if still => {
                let mut input = added.clone();
                input.field.set_text(added.field.text());
                self.modal = Modal::Input(input);
                true
            }
            _ => false,
        }
    }
}

/// Puts the text and the chosen labels of the `added` task back into `input`.
fn restore_into(input: &mut Input, added: &Input) {
    input.field.set_text(added.field.text());
    if let (Some(draft), Some(back)) = (input.draft_mut(), added.draft()) {
        draft.chosen.clone_from(&back.chosen);
        draft.pinned.clone_from(&back.pinned);
    }
}
