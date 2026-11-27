//! Comments on tasks (ADR 0030): Markdown, oldest first, deleted for good. They travel
//! inside their task, read with one query per listing, never one per task, and go with
//! it when it is purged or its project is deleted (`ON DELETE CASCADE`). Adding or
//! deleting one, or editing its body (ADR 0041), leaves the task's `updated_at` alone: a
//! comment is not an edit of it.

use std::borrow::Cow;
use std::collections::HashMap;

use chrono::Utc;
use rusqlite::{Connection, OptionalExtension, Row, params};

use super::{Store, check_text, is_id_fragment, json_ids};
use crate::model::{
    Comment, CommentId, MAX_AUTHOR_CHARS, MAX_COMMENT_CHARS, SearchHit, Task, TaskId,
};
use crate::text::{forbidden_in_line, forbidden_in_notes, normalize_line_breaks};
use crate::{Entity, Error, Result, TextField};

/// Qualified with `c.`, so queries select them `FROM comments c`.
const COMMENT_COLS: &str = "c.id, c.task_id, c.body_md, c.created_at, c.author";

impl Store {
    /// Adds a comment to a task that is not deleted. The body follows the notes' rule:
    /// line breaks and tabs, but no other control character; and it can't be blank. The
    /// author is trimmed and follows the one-line rule, with at most
    /// [`MAX_AUTHOR_CHARS`] characters; empty is allowed (ADR 0040).
    pub fn add_comment(&mut self, task: TaskId, author: &str, body: &str) -> Result<Comment> {
        let author = author.trim();
        let author_chars = author.chars().count();
        if author_chars > MAX_AUTHOR_CHARS {
            return Err(Error::Invalid(format!(
                "a comment author can have at most {MAX_AUTHOR_CHARS} characters (this one has {author_chars})"
            )));
        }
        check_text(author, TextField::Author, forbidden_in_line)?;
        let body = clean_comment_body(body)?;
        self.live_task(task)?;
        let comment = Comment {
            id: CommentId::now_v7(),
            task_id: task,
            body_md: body.into_owned(),
            author: author.to_string(),
            created_at: Utc::now(),
        };
        self.conn.execute(
            "INSERT INTO comments (id, task_id, body_md, author, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                comment.id,
                comment.task_id,
                comment.body_md,
                comment.author,
                comment.created_at
            ],
        )?;
        Ok(comment)
    }

    /// The comment whose full ID is `reference`, or whose ID starts or ends with it, as
    /// [`Self::find_task`] finds tasks. Comments of deleted tasks are not found.
    pub fn find_comment(&self, reference: &str) -> Result<Comment> {
        let fragment = reference.trim().to_lowercase();
        if let Ok(id) = fragment.parse::<CommentId>() {
            return self
                .conn
                .query_row(
                    &format!(
                        "SELECT {COMMENT_COLS} FROM comments c JOIN tasks t ON t.id = c.task_id
                         WHERE c.id = ?1 AND t.deleted_at IS NULL"
                    ),
                    params![id],
                    comment_from_row,
                )
                .optional()?
                .ok_or_else(|| Error::not_found(Entity::Comment, id));
        }
        if !is_id_fragment(&fragment) {
            return Err(Error::Invalid(format!("invalid ID: '{fragment}'")));
        }
        // Only hex digits and `-` get here, so `LIKE` sees no `%` or `_` from the user.
        let mut stmt = self.conn.prepare(&format!(
            "SELECT {COMMENT_COLS} FROM comments c JOIN tasks t ON t.id = c.task_id
             WHERE t.deleted_at IS NULL AND (c.id LIKE ?1 || '%' OR c.id LIKE '%' || ?1)
             LIMIT 2"
        ))?;
        let mut found = stmt
            .query_map(params![fragment], comment_from_row)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        match found.len() {
            0 => Err(Error::not_found(Entity::Comment, fragment)),
            1 => Ok(found.remove(0)),
            _ => Err(Error::ambiguous(Entity::Comment, fragment)),
        }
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
    /// [`Self::find_comment`], it doesn't reach comments of deleted tasks.
    pub fn delete_comment(&mut self, id: CommentId) -> Result<TaskId> {
        let task = self.find_comment(&id.to_string())?.task_id;
        self.conn
            .execute("DELETE FROM comments WHERE id = ?1", params![id])?;
        Ok(task)
    }
}

/// The body of a comment as it is stored: line breaks normalized like notes, then not
/// blank, at most [`MAX_COMMENT_CHARS`] characters, and no control character but line
/// breaks and tabs.
fn clean_comment_body(body: &str) -> Result<Cow<'_, str>> {
    let body = normalize_line_breaks(body);
    if body.trim().is_empty() {
        return Err(Error::Invalid("a comment can't be empty".into()));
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

/// Fills in the comments of `tasks`, with one query.
pub(super) fn attach_comments(conn: &Connection, tasks: &mut [Task]) -> Result<()> {
    let mut comments = comments_by_task(conn, tasks.iter().map(|t| t.id))?;
    for task in tasks {
        task.comments = comments.remove(&task.id).unwrap_or_default();
    }
    Ok(())
}

/// Fills in the comments of the tasks of `hits`, with one query.
pub(super) fn attach_hit_comments(conn: &Connection, hits: &mut [SearchHit]) -> Result<()> {
    let mut comments = comments_by_task(conn, hits.iter().map(|h| h.task.id))?;
    for hit in hits {
        hit.task.comments = comments.remove(&hit.task.id).unwrap_or_default();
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
fn comment_from_row(r: &Row) -> rusqlite::Result<Comment> {
    Ok(Comment {
        id: r.get(0)?,
        task_id: r.get(1)?,
        body_md: r.get(2)?,
        created_at: r.get(3)?,
        author: r.get(4)?,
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
            .add_comment(first, "", "kept until the project goes")
            .unwrap();
        let gone = store
            .add_task(&NewTask {
                project_id: project,
                title: "gone".into(),
                ..Default::default()
            })
            .unwrap()
            .id;
        store.add_comment(gone, "", "one").unwrap();
        store.add_comment(gone, "", "two").unwrap();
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
        let comment = store.add_comment(task, "Diego", "first").unwrap();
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
        let comment = store.add_comment(task, "", "kept").unwrap();
        let too_long = "x".repeat(crate::model::MAX_COMMENT_CHARS + 1);
        for body in ["", " \n ", &too_long] {
            let err = store.edit_comment(comment.id, body).unwrap_err();
            assert!(matches!(err, crate::Error::Invalid(_)), "{err}");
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
        let comment = store.add_comment(task, "", "c").unwrap();
        store.delete_task(task).unwrap();
        let err = store.edit_comment(comment.id, "d").unwrap_err();
        assert!(matches!(err, crate::Error::NotFound { .. }), "{err}");
    }

    #[test]
    fn a_malformed_comment_id_reads_back_as_an_error() {
        let (mut store, id) = store_with_task("t");
        store.add_comment(id, "", "c").unwrap();
        store
            .conn
            .execute("UPDATE comments SET id = 'not-a-uuid'", [])
            .unwrap();
        assert!(store.task(id).is_err());
    }
}
