//! What the user may do with the comments of a task: the rule of the server, to offer only
//! what it accepts (ADR 2026-12-25, a comment is edited only by its author).

use nudo_core::model::Comment;
use uuid::Uuid;

/// The user and their role in the project of the task.
#[derive(Debug, Clone, Copy, Default)]
pub struct CommentRights {
    /// `None` until the server says who the user is: everything is offered then, and the
    /// server decides.
    pub user: Option<Uuid>,
    pub owner: bool,
}

impl CommentRights {
    /// Only who wrote it, and the owner for a comment with no account.
    pub fn edits(self, comment: &Comment) -> bool {
        self.user
            .is_none_or(|user| comment.created_by.map_or(self.owner, |by| by == user))
    }

    /// Who wrote it, and the owner.
    pub fn deletes(self, comment: &Comment) -> bool {
        self.owner || self.edits(comment)
    }
}
