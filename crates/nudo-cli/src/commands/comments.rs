//! `nudo comment add|ls|edit|withdraw|rm`: the comments of a task (ADR 0030). They are read
//! with their task, so `ls` asks for the task; `edit`, `withdraw` and `rm` name comments
//! alone.

use std::io::{self, Write};

use nudo_core::model::{Comment, CommentId, Task};
use serde::Serialize;

use super::Ctx;
use crate::author;
use crate::cli::{CommentAction, CommentArgs};
use crate::client::NewComment;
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
            CommentAction::Add {
                task,
                text,
                author,
                reply_to,
                question,
                option,
            } => {
                let author = author::resolve(author.as_deref(), config.author());
                let body = text.join(" ");
                let new = NewComment {
                    author: &author,
                    body: &body,
                    reply_to: reply_to.as_deref(),
                    question: *question,
                    options: option,
                };
                self.comment_add(task, &new)
            }
            CommentAction::Ls { task } => self.comment_ls(task),
            CommentAction::Edit { comment, text } => self.comment_edit(comment, &text.join(" ")),
            CommentAction::Withdraw { comment } => self.comment_withdraw(comment),
            CommentAction::Rm { comments } => {
                self.comment_rm_to(&mut io::stdout().lock(), comments)
            }
        }
    }

    fn comment_add(&self, task: &str, new: &NewComment<'_>) -> Result<()> {
        // Asked for first, for its title, and so the comment lands on the task found.
        let task = self.client.task(task)?;
        let comment =
            self.client
                .add_comment(&task.id.to_string(), new)
                .map_err(|err| match new.reply_to {
                    Some(reference) => comment_error(err, reference),
                    None => err,
                })?;
        self.confirmed(&comment, || {
            output::comment_added(&comment, &task, &self.style)
        })
    }

    fn comment_edit(&self, reference: &str, body: &str) -> Result<()> {
        let comment = self
            .client
            .edit_comment(reference, body)
            .map_err(|err| comment_error(err, reference))?;
        self.confirmed(&comment, || {
            crate::output::comments::comment_edited(&comment, &self.style)
        })
    }

    fn comment_withdraw(&self, reference: &str) -> Result<()> {
        let comment = self
            .client
            .withdraw_comment(reference)
            .map_err(|err| comment_error(err, reference))?;
        self.confirmed(&comment, || {
            crate::output::comments::comment_withdrawn(&comment, &self.style)
        })
    }

    fn comment_ls(&self, task: &str) -> Result<()> {
        let comments = self.client.task(task)?.comments;
        self.emit(&comments, || {
            crate::output::comments::comment_list(&comments, &self.style)
        })
    }

    /// Deletes the comments named. Every reference is looked up before any comment is
    /// deleted, so a typo or an ambiguous fragment deletes nothing. Only a server failure
    /// midway leaves some of them deleted: a person sees those, and `--json` finds them in
    /// the error's `deleted`.
    fn comment_rm_to(&self, out: &mut impl Write, references: &[String]) -> Result<()> {
        let targets = self.resolve_comments(references)?;
        let mut deleted: Vec<String> = Vec::new();
        for (reference, id) in targets {
            if let Err(err) = self.client.delete_comment(&id.to_string()) {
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

    /// The comment each reference names, looked up in turn, or the first reason one can't
    /// be. A comment named twice, in another case or once by its full ID and once by its
    /// short one, comes once, with the first of its names.
    fn resolve_comments<'r>(
        &self,
        references: &'r [String],
    ) -> Result<Vec<(&'r String, CommentId)>> {
        let mut targets: Vec<(&String, CommentId)> = Vec::new();
        for reference in references {
            let comment = self
                .client
                .comment(reference)
                .map_err(|err| comment_error(err, reference))?;
            if !targets.iter().any(|(_, id)| *id == comment.id) {
                targets.push((reference, comment.id));
            }
        }
        Ok(targets)
    }
}

/// The refusal of an edit that takes `task` out of `needs-input` while it has open
/// questions, naming them and saying how to close them; `None` when it has none. Like
/// `dependency_cycle`, the server's English text names full IDs.
pub(crate) fn open_questions_error(task: &Task) -> Option<Error> {
    let open = task.open_questions();
    if open.is_empty() {
        return None;
    }
    let questions: Vec<String> = open.iter().map(|c| c.short_id()).collect();
    let refused = Error::Refused {
        code: "open_questions",
        message: fl!(
            "error-open-questions",
            task = task.short_id(),
            questions = questions.join(", ")
        ),
    };
    Some(refused.with_hint(fl!("cli-hint-open-questions")))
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
            reason: None,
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
            reason: None,
        };
        let err = comment_error(api, "AB");
        assert!(matches!(err, Error::Api { .. }), "{err:?}");
    }
}
