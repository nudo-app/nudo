//! The server calls of the Labels tab: renaming or recolouring a label, and deleting it
//! (ADR 0144). What the filter of the list must do about it goes back in the result.

use nudo_core::api::UpdateLabel;
use nudo_core::model::LabelId;

use super::effect::{EffectResult, Feedback, LabelEdit};
use crate::client::Client;
use crate::error::Result;

/// Changes the label `id`, called `from` now, as `patch` says.
pub(super) fn update(
    client: &Client,
    id: LabelId,
    from: String,
    patch: &UpdateLabel,
) -> Result<EffectResult> {
    let label = client.update_label(id, patch)?;
    Ok(EffectResult {
        feedback: Some(Feedback::LabelUpdated(label.name.clone())),
        label_edit: Some(LabelEdit::Updated { from, label }),
        ..EffectResult::default()
    })
}

/// Deletes the label `id`, called `name`.
pub(super) fn delete(client: &Client, id: LabelId, name: String) -> Result<EffectResult> {
    client.delete_label(id)?;
    Ok(EffectResult {
        feedback: Some(Feedback::LabelDeleted(name.clone())),
        label_edit: Some(LabelEdit::Deleted(name)),
        ..EffectResult::default()
    })
}
