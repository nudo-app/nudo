//! What the new-task input does with the app around it: its text and its chosen labels go
//! out with the task and come back if adding fails, and the labels it offers arrive from
//! the server after it opens.

use nudo_core::model::{ProjectId, Rgb};

use crate::tui::components::label_picker::LabelPicker;

use super::{App, Input, InputKind, Modal, Viewpoint};

impl App {
    /// Empties the subtask input, which stays open after a subtask was saved, ready for
    /// the next one.
    pub fn added(&mut self) {
        if let Modal::Input(input) = &mut self.modal
            && matches!(input.kind, InputKind::Add { .. })
        {
            input.field.clear();
            if let Some(draft) = input.draft_mut() {
                draft.chosen.clear();
            }
        }
    }

    /// The input of a new subtask of the open task, which the detail draws after its last
    /// subtask (ADR 0139), with the input open or under the labels popup.
    pub(in crate::tui) fn subtask_draft(&self) -> Option<&Input> {
        let (Modal::Input(input) | Modal::AddLabels { input, .. }) = &self.modal else {
            return None;
        };
        let InputKind::Add {
            parent: Some(parent),
            ..
        } = input.kind
        else {
            return None;
        };
        (self.open_task()?.id == parent).then_some(input)
    }

    /// Drops the input of a new subtask whose task is no longer the open one: a change from
    /// another client deleted or moved it, so the detail has no place for the draft.
    pub(super) fn drop_orphan_subtask_draft(&mut self) {
        let (Modal::Input(input) | Modal::AddLabels { input, .. }) = &self.modal else {
            return;
        };
        let InputKind::Add {
            parent: Some(parent),
            ..
        } = input.kind
        else {
            return;
        };
        if self.open_task().is_none_or(|task| task.id != parent) {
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
        let InputKind::Add { project, draft, .. } = &mut input.kind else {
            return;
        };
        if *project != asked {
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

    /// The add input as its task goes to the server. The New task prompt closes; the
    /// subtask prompt stays open, emptied for the next subtask.
    pub fn take_added(&mut self) -> Option<Input> {
        let input = match &self.modal {
            Modal::Input(input) if matches!(input.kind, InputKind::Add { .. }) => input.clone(),
            _ => return None,
        };
        if matches!(input.kind, InputKind::Add { parent: None, .. }) {
            self.modal = Modal::None;
        } else {
            self.added();
        }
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
