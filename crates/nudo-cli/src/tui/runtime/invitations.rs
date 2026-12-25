//! Answering an invitation to a project, and what its refusals mean to the person who
//! answered.

use nudo_core::api::AcceptInvitation;
use nudo_core::text::escape_line;

use super::effect::{EffectResult, Feedback};
use crate::client::Client;
use crate::error::{Error, Result};
use crate::tui::shared::effect::Answer;

/// Accepting sends the keys the popup showed: one the project got since is not accepted.
/// When one of them already leads to another project of the user, the invitation stays.
pub(super) fn answer(client: &Client, answer: Answer) -> Result<EffectResult> {
    let Answer {
        accept,
        project,
        name,
        keys,
    } = answer;
    let (sent, said) = if accept {
        let request = AcceptInvitation { keys };
        let sent = client.accept_invitation(project, &request).map(drop);
        (sent, Feedback::InvitationAccepted(name.clone()))
    } else {
        let sent = client.decline_invitation(project);
        (sent, Feedback::InvitationDeclined(name.clone()))
    };
    match sent {
        Ok(()) => Ok(told(said)),
        Err(error) if error.code() == "key_taken" => Err(Error::Refused {
            code: "key_taken",
            message: fl!("tui-invitation-key-taken"),
        }),
        Err(error) => gone(error, &name),
    }
}

fn told(feedback: Feedback) -> EffectResult {
    EffectResult {
        feedback: Some(feedback),
        ..Default::default()
    }
}

/// An invitation taken back before it was answered is told as an error of a write that went
/// through, so that the reload takes it off the screen. Any other error is just that.
fn gone(error: Error, name: &str) -> Result<EffectResult> {
    if error.code() != "not_found" {
        return Err(error);
    }
    let name = escape_line(name);
    let message = fl!("tui-invitation-gone", name = name.as_ref());
    Ok(EffectResult {
        failed: Some(Error::Refused {
            code: "not_found",
            message,
        }),
        ..Default::default()
    })
}
