//! `nudo comment add|ls|rm`: the comments of a task (ADR 0030). They are read with their
//! task, so `ls` asks for the task; `rm` names comments alone.

use std::io::{self, Write};

use nudo_core::model::Comment;
use serde::Serialize;

use super::Ctx;
use crate::cli::{CommentAction, CommentArgs};
use crate::error::{Error, Result};
use crate::output::{self, JsonLayout, JsonOutput};

impl JsonOutput for Comment {}

/// `nudo comment rm`: the comments deleted, as they were named. A deleted comment can't
/// be read back, and the server answers a delete with nothing.
#[derive(Serialize)]
pub(crate) struct CommentsDeleted {
    pub(crate) deleted: Vec<String>,
}

impl JsonOutput for CommentsDeleted {
    const LAYOUT: JsonLayout = JsonLayout::PrettySorted;
}

impl Ctx<'_> {
    pub(crate) fn comment(&self, args: &CommentArgs) -> Result<()> {
        match &args.action {
            CommentAction::Add { task, text } => self.comment_add(task, &text.join(" ")),
            CommentAction::Ls { task } => self.comment_ls(task),
            CommentAction::Rm { comments } => {
                self.comment_rm_to(&mut io::stdout().lock(), comments)
            }
        }
    }

    fn comment_add(&self, task: &str, body: &str) -> Result<()> {
        // Asked for first, for its title, and so the comment lands on the task found.
        let task = self.client.task(task)?;
        let comment = self.client.add_comment(&task.id.to_string(), body)?;
        self.emit(&comment, || {
            output::comment_added(&comment, &task, &self.style)
        })
    }

    fn comment_ls(&self, task: &str) -> Result<()> {
        let comments = self.client.task(task)?.comments;
        self.emit(&comments, || output::comment_list(&comments, &self.style))
    }

    /// Deletes each comment in turn, until one fails. There is no route to look one up
    /// first, so a typo stops the command after the comments named before it are gone:
    /// a person sees them, and `--json` finds them in the error's `deleted`.
    fn comment_rm_to(&self, out: &mut impl Write, references: &[String]) -> Result<()> {
        let mut deleted: Vec<String> = Vec::new();
        for reference in references {
            // A comment named twice is deleted once.
            if deleted.contains(reference) {
                continue;
            }
            if let Err(err) = self.client.delete_comment(reference) {
                if !self.json && !deleted.is_empty() {
                    let lines = || output::comments_deleted(&deleted, &self.style);
                    let _ = self.emit_to(out, &deleted, lines);
                }
                return Err(comment_error(err, reference).with_deleted_comments(deleted));
            }
            deleted.push(reference.clone());
        }
        let deleted = CommentsDeleted { deleted };
        self.emit_to(out, &deleted, || {
            output::comments_deleted(&deleted.deleted, &self.style)
        })
    }
}

/// `err`, from naming a comment by `reference`, in words about comments: the server's
/// `ambiguous` text speaks of tasks, as it does for every ID fragment.
fn comment_error(err: Error, reference: &str) -> Error {
    if err.code() != "ambiguous" {
        return err;
    }
    Error::Refused {
        code: "ambiguous",
        message: fl!(
            "error-ambiguous-comment",
            prefix = reference.trim().to_lowercase()
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::comment_error;
    use crate::error::Error;

    #[test]
    fn an_ambiguous_comment_is_named_a_comment() {
        let api = |code: &str| Error::Api {
            code: code.into(),
            message: "prefix 'ab' matches more than one task".into(),
        };
        let err = comment_error(api("ambiguous"), " AB ");
        assert_eq!(err.code(), "ambiguous");
        assert_eq!(err.to_string(), "prefix 'ab' matches more than one comment");
        assert_eq!(err.localized(), err.to_string());
        let other = comment_error(api("not_found"), "ab");
        assert_eq!(other.to_string(), "prefix 'ab' matches more than one task");
    }
}
