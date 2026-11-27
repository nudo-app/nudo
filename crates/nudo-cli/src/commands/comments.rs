//! `nudo comment add|ls|edit|rm`: the comments of a task (ADR 0030). They are read with
//! their task, so `ls` asks for the task; `edit` and `rm` name comments alone.

use std::io::{self, Write};

use nudo_core::model::{Comment, CommentId};
use serde::Serialize;

use super::Ctx;
use crate::author;
use crate::cli::{CommentAction, CommentArgs};
use crate::client_settings::Config;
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
    pub(crate) fn comment(&self, args: &CommentArgs, config: &Config) -> Result<()> {
        match &args.action {
            CommentAction::Add { task, text, author } => {
                let author = author::resolve(author.as_deref(), config.author());
                self.comment_add(task, &author, &text.join(" "))
            }
            CommentAction::Ls { task } => self.comment_ls(task),
            CommentAction::Edit { comment, text } => self.comment_edit(comment, &text.join(" ")),
            CommentAction::Rm { comments } => {
                self.comment_rm_to(&mut io::stdout().lock(), comments)
            }
        }
    }

    fn comment_add(&self, task: &str, author: &str, body: &str) -> Result<()> {
        // Asked for first, for its title, and so the comment lands on the task found.
        let task = self.client.task(task)?;
        let comment = self
            .client
            .add_comment(&task.id.to_string(), author, body)?;
        self.emit(&comment, || {
            output::comment_added(&comment, &task, &self.style)
        })
    }

    fn comment_edit(&self, reference: &str, body: &str) -> Result<()> {
        let comment = self
            .client
            .edit_comment(reference, body)
            .map_err(|err| comment_error(err, reference))?;
        self.emit(&comment, || {
            crate::output_comments::comment_edited(&comment, &self.style)
        })
    }

    fn comment_ls(&self, task: &str) -> Result<()> {
        let comments = self.client.task(task)?.comments;
        self.emit(&comments, || {
            crate::output_comments::comment_list(&comments, &self.style)
        })
    }

    /// Deletes the comments named, up to one that fails. A typo stops the command after
    /// the comments named before it are gone: a person sees them, and `--json` finds them
    /// in the error's `deleted`.
    fn comment_rm_to(&self, out: &mut impl Write, references: &[String]) -> Result<()> {
        let (targets, mut failure) = self.resolve_comments(references);
        let mut deleted: Vec<String> = Vec::new();
        for (reference, id) in targets {
            if let Err(err) = self.client.delete_comment(&id.to_string()) {
                failure = Some(comment_error(err, reference));
                break;
            }
            deleted.push(reference.clone());
        }
        if let Some(err) = failure {
            if !self.json && !deleted.is_empty() {
                let lines = || output::comments_deleted(&deleted, &self.style);
                let _ = self.emit_to(out, &deleted, lines);
            }
            return Err(err.with_deleted_comments(deleted));
        }
        let deleted = CommentsDeleted { deleted };
        self.emit_to(out, &deleted, || {
            output::comments_deleted(&deleted.deleted, &self.style)
        })
    }

    /// The comment each reference names, looked up in turn, up to the first that can't
    /// be, and why it can't. A comment named twice, in another case or once by its full ID
    /// and once by its short one, comes once, with the first of its names.
    fn resolve_comments<'r>(
        &self,
        references: &'r [String],
    ) -> (Vec<(&'r String, CommentId)>, Option<Error>) {
        let mut targets: Vec<(&String, CommentId)> = Vec::new();
        for reference in references {
            match self.client.comment(reference) {
                Ok(comment) if targets.iter().any(|(_, id)| *id == comment.id) => {}
                Ok(comment) => targets.push((reference, comment.id)),
                Err(err) => return (targets, Some(comment_error(err, reference))),
            }
        }
        (targets, None)
    }
}

/// `err`, from naming a comment by `reference`, in words about comments: the server's
/// `ambiguous` text of a server that predates `entity` speaks of tasks, as it does for every
/// ID fragment; one that reports the entity already says it right.
fn comment_error(err: Error, reference: &str) -> Error {
    if err.code() != "ambiguous" || err.subject().is_some() {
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
            subject: None,
        };
        let err = comment_error(api("ambiguous"), " AB ");
        assert_eq!(err.code(), "ambiguous");
        assert_eq!(err.to_string(), "prefix 'ab' matches more than one comment");
        assert_eq!(err.localized(), err.to_string());
        let other = comment_error(api("not_found"), "ab");
        assert_eq!(other.to_string(), "prefix 'ab' matches more than one task");
    }

    #[test]
    fn a_server_that_names_the_entity_is_not_reworded() {
        let api = Error::Api {
            code: "ambiguous".into(),
            message: "prefix 'ab' matches more than one comment".into(),
            subject: Some(crate::error::Subject {
                entity: "comment".into(),
                reference: "ab".into(),
            }),
        };
        let err = comment_error(api, "AB");
        assert!(matches!(err, Error::Api { .. }), "{err:?}");
    }
}
