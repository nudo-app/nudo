//! Comments on tasks (ADR 0030): Markdown, oldest first, deleted for good. They travel
//! inside their task, read with one query per listing, never one per task, and go with
//! it when it is purged or its project is deleted (`ON DELETE CASCADE`). Adding or
//! deleting one, or editing its body (ADR 0041), leaves the task's `updated_at` alone: a
//! comment is not an edit of it. Questions, replies and what they do to the task's stage
//! (ADR 0103) are in [`super::questions`].

use std::borrow::Cow;
use std::collections::HashMap;

use chrono::Utc;
use rusqlite::{Connection, OptionalExtension, Row, params};
use uuid::Uuid;

use super::{
    Store, TaskSlot, check_text, clean_author, is_id_fragment, json_ids, single, user_from_row,
};
use crate::model::{
    Comment, CommentId, CommentKind, MAX_COMMENT_CHARS, MAX_OPTION_CHARS, MAX_OPTIONS, NewComment,
    Role, TaskId,
};
use crate::text::{forbidden_in_line, forbidden_in_notes, normalize_line_breaks};
use crate::{Entity, Error, Rejection, Result, TextField};

/// Qualified with `c.`, so queries select them `FROM comments c`.
pub(super) const COMMENT_COLS: &str = "c.id, c.task_id, c.body_md, c.created_at, c.author, c.kind, c.options, c.reply_to, c.withdrawn_at, c.created_by";

impl Store {
    /// Adds a note by `author` to a task that is not deleted: [`Self::add_comment`] for the
    /// common case.
    pub fn add_note(&mut self, task: TaskId, author: &str, body: &str) -> Result<Comment> {
        self.add_comment(
            task,
            &NewComment {
                body_md: body.to_string(),
                author: author.to_string(),
                ..NewComment::default()
            },
        )
    }

    /// Adds a comment to a task that is not deleted. The body follows the notes' rule:
    /// line breaks and tabs, but no other control character; and it can't be blank. The
    /// author is trimmed and follows the one-line rule, with at most
    /// [`crate::model::MAX_AUTHOR_CHARS`] characters; empty is allowed (ADR 0040).
    ///
    /// A comment with options is a question, and a question moves its task to
    /// `needs-input`; a reply names a comment of the same task (ADR 0103).
    pub fn add_comment(&mut self, task: TaskId, new: &NewComment) -> Result<Comment> {
        self.add_comment_by(task, new, None)
    }

    /// [`Self::add_comment`] for a comment written by the user `by`, if anyone: the server
    /// records who wrote it in shared projects.
    pub fn add_comment_by(
        &mut self,
        task: TaskId,
        new: &NewComment,
        by: Option<Uuid>,
    ) -> Result<Comment> {
        let author = clean_author(&new.author)?;
        let body = clean_comment_body(&new.body_md)?;
        let options = clean_options(&new.options)?;
        let kind = match new.kind {
            _ if !options.is_empty() => CommentKind::Question,
            CommentKind::Unknown => return Err(Error::Invalid("unknown comment kind".into())),
            kind => kind,
        };
        let found = self.live_task(task)?;
        if kind == CommentKind::Question && found.is_completed() {
            return Err(Error::Rejected(Rejection::QuestionOnCompletedTask));
        }
        if let Some(parent) = new.reply_to
            && self.find_comment(&parent.to_string())?.task_id != task
        {
            return Err(Error::Rejected(Rejection::ReplyInOtherTask));
        }
        let comment = Comment {
            id: CommentId::now_v7(),
            task_id: task,
            body_md: body.into_owned(),
            author: author.to_string(),
            created_at: Utc::now(),
            kind,
            options,
            reply_to: new.reply_to,
            withdrawn_at: None,
            created_by: by,
        };
        self.immediate(|store| {
            let before = store.task(task)?.open_questions().len();
            store.conn.execute(
                "INSERT INTO comments (id, task_id, body_md, author, created_at, kind, options, reply_to,
                                      created_by)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                params![
                    comment.id,
                    comment.task_id,
                    comment.body_md,
                    comment.author,
                    comment.created_at,
                    comment.kind.as_str(),
                    serde_json::to_string(&comment.options).expect("strings serialize"),
                    comment.reply_to,
                    comment.created_by.map(|user| user.to_string()),
                ],
            )?;
            if comment.kind == CommentKind::Question {
                store.hold_for_questions(task)?;
            }
            if comment.reply_to.is_some() {
                store.release_if_answered(task, before)?;
            }
            Ok(())
        })?;
        Ok(comment)
    }

    /// The comment with this ID, whether its task was deleted or not.
    pub(super) fn comment(&self, id: CommentId) -> Result<Comment> {
        self.conn
            .query_row(
                &format!("SELECT {COMMENT_COLS} FROM comments c WHERE c.id = ?1"),
                params![id],
                comment_from_row,
            )
            .optional()?
            .ok_or_else(|| Error::not_found(Entity::Comment, id))
    }

    /// The comment whose full ID is `reference`, or whose ID starts or ends with it, as
    /// [`Self::find_task`] finds tasks. Comments of deleted tasks are not found.
    pub fn find_comment(&self, reference: &str) -> Result<Comment> {
        self.find_comment_scoped(None, reference)
    }

    /// Like [`Self::find_comment`], among the comments of the projects `user` can reach.
    pub fn find_comment_for(&self, user: Uuid, reference: &str) -> Result<Comment> {
        self.find_comment_scoped(Some(user), reference)
    }

    fn find_comment_scoped(&self, viewer: Option<Uuid>, reference: &str) -> Result<Comment> {
        let fragment = reference.trim().to_lowercase();
        let viewer = viewer.map(|user| user.to_string());
        // `?2` is the viewer, or null for nobody in particular.
        let scope = format!(
            " AND (?2 IS NULL OR t.project_id IN {})",
            super::access::accessible_sql(2)
        );
        if let Ok(id) = fragment.parse::<CommentId>() {
            return self
                .conn
                .query_row(
                    &format!(
                        "SELECT {COMMENT_COLS} FROM comments c JOIN tasks t ON t.id = c.task_id
                         WHERE c.id = ?1 AND t.deleted_at IS NULL{scope}"
                    ),
                    params![id, viewer],
                    comment_from_row,
                )
                .optional()?
                .ok_or_else(|| Error::not_found(Entity::Comment, id));
        }
        if !is_id_fragment(&fragment) {
            return Err(Error::invalid_id(fragment));
        }
        // Only hex digits and `-` get here, so `LIKE` sees no `%` or `_` from the user.
        let mut stmt = self.conn.prepare(&format!(
            "SELECT {COMMENT_COLS} FROM comments c JOIN tasks t ON t.id = c.task_id
             WHERE t.deleted_at IS NULL AND (c.id LIKE ?1 || '%' OR c.id LIKE '%' || ?1){scope}
             LIMIT 2"
        ))?;
        let found = stmt
            .query_map(params![fragment, viewer], comment_from_row)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        single(found, Entity::Comment, &fragment)
    }

    /// Checks that `user` may put other words in a comment: only the user who wrote it, by
    /// their account and not by the name it is signed with, which anyone can type. The owner of
    /// the project stands in for a comment with no account.
    ///
    /// # Errors
    ///
    /// [`Error::Forbidden`] for anyone else, the owner included, and not found for whoever
    /// does not reach the comment.
    pub fn check_comment_edit(&self, user: Uuid, id: CommentId) -> Result<()> {
        let role = self.check_comment_access(user, id)?;
        let allowed = self
            .find_comment(&id.to_string())?
            .created_by
            .map_or(role == Role::Owner, |by| by == user);
        if allowed {
            return Ok(());
        }
        Err(Error::Forbidden(
            "only the user who wrote a comment can edit it".into(),
        ))
    }

    /// Checks that `user` may delete a comment: the user who wrote it, or the owner of the
    /// project, who moderates it. Fails like [`Self::check_comment_edit`].
    pub fn check_comment_delete(&self, user: Uuid, id: CommentId) -> Result<()> {
        let role = self.check_comment_access(user, id)?;
        if role == Role::Owner || self.find_comment(&id.to_string())?.created_by == Some(user) {
            return Ok(());
        }
        Err(Error::Forbidden(
            "only the user who wrote a comment or the owner of the project can delete it".into(),
        ))
    }

    /// Replaces the body of a comment, which follows the same rules as when it is added.
    /// Its author, its time and its task's `updated_at` stay as they are. Like
    /// [`Self::find_comment`], it doesn't reach comments of deleted tasks.
    pub fn edit_comment(&mut self, id: CommentId, body: &str) -> Result<Comment> {
        let mut comment = self.find_comment(&id.to_string())?;
        let body = clean_comment_body(body)?;
        self.conn.execute(
            "UPDATE comments SET body_md = ?2 WHERE id = ?1",
            params![id, body.as_ref()],
        )?;
        comment.body_md = body.into_owned();
        Ok(comment)
    }

    /// Deletes a comment for good, and returns the task it was on. Like
    /// [`Self::find_comment`], it doesn't reach comments of deleted tasks. Deleting the
    /// answer to a question reopens it, and the task goes back to `needs-input`, even when
    /// it had no stage; deleting the last open question of a `needs-input` task sends it to
    /// `open`; deleting anything else moves nothing. The
    /// answers to a question that is deleted lose their `reply_to` (ADR 0103).
    pub fn delete_comment(&mut self, id: CommentId) -> Result<TaskId> {
        let task = self.find_comment(&id.to_string())?.task_id;
        self.immediate(|store| {
            let before = store.task(task)?.open_questions().len();
            store
                .conn
                .execute("DELETE FROM comments WHERE id = ?1", params![id])?;
            if store.task(task)?.open_questions().len() > before {
                store.hold_for_questions(task)?;
            } else {
                store.release_if_answered(task, before)?;
            }
            Ok(())
        })?;
        Ok(task)
    }
}

/// The body of a comment as it is stored: line breaks normalized like notes, then not
/// blank, at most [`MAX_COMMENT_CHARS`] characters, and no control character but line
/// breaks and tabs.
fn clean_comment_body(body: &str) -> Result<Cow<'_, str>> {
    let body = normalize_line_breaks(body);
    if body.trim().is_empty() {
        return Err(Error::Rejected(Rejection::CommentEmpty));
    }
    let chars = body.chars().count();
    if chars > MAX_COMMENT_CHARS {
        return Err(Error::Invalid(format!(
            "a comment can have at most {MAX_COMMENT_CHARS} characters (this one has {chars})"
        )));
    }
    check_text(&body, TextField::Comment, forbidden_in_notes)?;
    Ok(body)
}

/// The options of a question as they are stored: each trimmed, on one line, not empty, at
/// most [`MAX_OPTION_CHARS`] characters, none repeated, and 1 to [`MAX_OPTIONS`] of them
/// when there are any (ADR 0103).
fn clean_options(options: &[String]) -> Result<Vec<String>> {
    if options.len() > MAX_OPTIONS {
        return Err(Error::Rejected(Rejection::TooManyOptions {
            count: options.len(),
        }));
    }
    let mut clean: Vec<String> = Vec::with_capacity(options.len());
    for option in options {
        let option = option.trim();
        if option.is_empty() {
            return Err(Error::Rejected(Rejection::OptionEmpty));
        }
        if let Some(found) = option.chars().find(|c| forbidden_in_line(*c)) {
            return Err(Error::Invalid(format!(
                "a question option can't contain line breaks or control characters (found U+{:04X})",
                u32::from(found)
            )));
        }
        let chars = option.chars().count();
        if chars > MAX_OPTION_CHARS {
            return Err(Error::Rejected(Rejection::OptionTooLong { chars }));
        }
        if clean.iter().any(|o| o == option) {
            return Err(Error::Rejected(Rejection::OptionRepeated {
                option: option.to_string(),
            }));
        }
        clean.push(option.to_string());
    }
    Ok(clean)
}

/// Fills in the comments of `tasks`, with one query.
pub(super) fn attach_comments(conn: &Connection, tasks: &mut [impl TaskSlot]) -> Result<()> {
    let mut comments = comments_by_task(conn, tasks.iter().map(|t| t.task().id))?;
    for slot in tasks {
        let task = slot.task_mut();
        task.comments = comments.remove(&task.id).unwrap_or_default();
    }
    Ok(())
}

/// The comments of each of `ids` that has any, oldest first. One query, whatever the
/// number of tasks: the ids go in as one JSON array.
fn comments_by_task(
    conn: &Connection,
    ids: impl ExactSizeIterator<Item = TaskId>,
) -> Result<HashMap<TaskId, Vec<Comment>>> {
    let mut found: HashMap<TaskId, Vec<Comment>> = HashMap::new();
    if ids.len() == 0 {
        return Ok(found);
    }
    let json = json_ids(ids);
    let mut stmt = conn.prepare(&format!(
        "SELECT {COMMENT_COLS} FROM comments c
         WHERE c.task_id IN (SELECT value FROM json_each(?1))
         ORDER BY c.created_at, c.id"
    ))?;
    for comment in stmt.query_map(params![json], comment_from_row)? {
        let comment = comment?;
        found.entry(comment.task_id).or_default().push(comment);
    }
    Ok(found)
}

/// A comment from the [`COMMENT_COLS`] of a row.
pub(super) fn comment_from_row(r: &Row) -> rusqlite::Result<Comment> {
    Ok(Comment {
        id: r.get(0)?,
        task_id: r.get(1)?,
        body_md: r.get(2)?,
        created_at: r.get(3)?,
        author: r.get(4)?,
        kind: match r.get::<_, String>(5)?.as_str() {
            "note" => CommentKind::Note,
            "question" => CommentKind::Question,
            _ => CommentKind::Unknown,
        },
        options: serde_json::from_str(&r.get::<_, String>(6)?).map_err(|e| {
            rusqlite::Error::FromSqlConversionFailure(6, rusqlite::types::Type::Text, Box::new(e))
        })?,
        reply_to: r.get(7)?,
        withdrawn_at: r.get(8)?,
        created_by: user_from_row(r, 9)?,
    })
}

#[cfg(test)]
mod tests {
    use chrono::{TimeDelta, Utc};

    use super::super::testing::store_with_task;
    use crate::model::{NewTask, ProjectKind};
    use crate::project::ProjectIdentity;

    /// How many rows `comments` has.
    fn comments(store: &super::Store) -> u64 {
        store
            .conn
            .query_row("SELECT count(*) FROM comments", [], |r| r.get(0))
            .unwrap()
    }

    #[test]
    fn purging_and_deleting_a_project_take_their_comments_along() {
        let (mut store, first) = store_with_task("first");
        let project = store.task(first).unwrap().project_id;
        store
            .add_note(first, "", "kept until the project goes")
            .unwrap();
        let gone = store
            .add_task(&NewTask {
                project_id: project,
                title: "gone".into(),
                ..Default::default()
            })
            .unwrap()
            .id;
        store.add_note(gone, "", "one").unwrap();
        store.add_note(gone, "", "two").unwrap();
        assert_eq!(comments(&store), 3);

        store.delete_task(gone).unwrap();
        // A deleted task keeps its comments until the purge.
        assert_eq!(comments(&store), 3);
        store
            .purge_deleted_tasks(Utc::now() + TimeDelta::seconds(1))
            .unwrap();
        assert_eq!(comments(&store), 1);

        // A project to keep, so that the inbox isn't the one deleted.
        let identity = ProjectIdentity {
            aliases: Vec::new(),
            key: "forgejo/xleon/bar".into(),
            name: "bar".into(),
            kind: ProjectKind::Git,
            root: "/src/bar".into(),
        };
        store.resolve_project(&identity, "laptop").unwrap();
        store.delete_project(project).unwrap();
        assert_eq!(comments(&store), 0);
    }

    #[test]
    fn editing_a_comment_changes_only_its_body() {
        let (mut store, task) = store_with_task("t");
        let before = store.task(task).unwrap().updated_at;
        let comment = store.add_note(task, "Diego", "first").unwrap();
        let edited = store.edit_comment(comment.id, "second\nline").unwrap();
        assert_eq!(edited.body_md, "second\nline");
        assert_eq!(edited.author, "Diego");
        assert_eq!(edited.created_at, comment.created_at);
        assert_eq!(store.find_comment(&comment.short_id()).unwrap(), edited);
        assert_eq!(store.task(task).unwrap().comments, [edited]);
        assert_eq!(store.task(task).unwrap().updated_at, before);
    }

    #[test]
    fn a_comment_edit_follows_the_rules_of_a_new_comment() {
        let (mut store, task) = store_with_task("t");
        let comment = store.add_note(task, "", "kept").unwrap();
        let too_long = "x".repeat(crate::model::MAX_COMMENT_CHARS + 1);
        for body in ["", " \n ", &too_long] {
            let err = store.edit_comment(comment.id, body).unwrap_err();
            assert!(
                matches!(err, crate::Error::Invalid(_) | crate::Error::Rejected(_)),
                "{err}"
            );
        }
        let err = store.edit_comment(comment.id, "a\u{1b}[31m").unwrap_err();
        assert!(
            matches!(err, crate::Error::ControlCharacter { .. }),
            "{err}"
        );
        assert_eq!(store.find_comment(&comment.short_id()).unwrap(), comment);
    }

    #[test]
    fn a_missing_comment_is_not_found_whatever_the_body() {
        let (mut store, _) = store_with_task("t");
        let err = store
            .edit_comment(crate::model::CommentId::now_v7(), " ")
            .unwrap_err();
        assert!(matches!(err, crate::Error::NotFound { .. }), "{err}");
    }

    #[test]
    fn a_comment_of_a_deleted_task_cannot_be_edited() {
        let (mut store, task) = store_with_task("t");
        let comment = store.add_note(task, "", "c").unwrap();
        store.delete_task(task).unwrap();
        let err = store.edit_comment(comment.id, "d").unwrap_err();
        assert!(matches!(err, crate::Error::NotFound { .. }), "{err}");
    }

    #[test]
    fn a_malformed_comment_id_reads_back_as_an_error() {
        let (mut store, id) = store_with_task("t");
        store.add_note(id, "", "c").unwrap();
        store
            .conn
            .execute("UPDATE comments SET id = 'not-a-uuid'", [])
            .unwrap();
        assert!(matches!(
            store.task(id),
            Err(crate::Error::Db(rusqlite::Error::FromSqlConversionFailure(
                ..
            )))
        ));
    }
}
