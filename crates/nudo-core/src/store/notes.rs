//! A task's notes: cleaning new text, applying an edit to the stored notes, and keeping the
//! versions that a change replaces (ADR 0116).

use std::borrow::Cow;

use chrono::{DateTime, Utc};
use rusqlite::{Connection, params};
use uuid::Uuid;

use super::access::accessible_sql;
use super::{Store, check_text, clean_author};
use crate::model::{MAX_NOTES_CHARS, NotesVersion, Task, TaskId, notes_hash};
use crate::text::{forbidden_in_notes, normalize_line_breaks};
use crate::{Error, Result, TextField};

/// What a patch does to a task's notes.
pub(super) enum NotesEdit {
    /// Replaces them.
    Replace(String),
    /// Joins text to them, in the same write that stores them, so that no client has to read
    /// them first.
    Extend {
        prepend: Option<String>,
        append: Option<String>,
    },
}

impl NotesEdit {
    /// The edit a patch asks for, if any. Replacing the notes and adding to them are
    /// exclusive; adding at both ends is not.
    pub(super) fn from_patch(
        replace: Option<String>,
        prepend: Option<String>,
        append: Option<String>,
    ) -> Result<Option<Self>> {
        match (replace, prepend.is_some() || append.is_some()) {
            (Some(_), true) => Err(Error::Invalid(
                "replace the notes or add to them, not both".into(),
            )),
            (Some(notes), false) => Ok(Some(Self::Replace(notes))),
            (None, true) => Ok(Some(Self::Extend { prepend, append })),
            (None, false) => Ok(None),
        }
    }
}

/// Refuses a patch that says it read other notes than the task has now (ADR 0115).
pub(super) fn check_notes_hash(task: &Task, read: Option<&str>) -> Result<()> {
    match read {
        Some(read) if read != notes_hash(&task.notes_md) => {
            Err(Error::NotesChanged { task: task.id })
        }
        _ => Ok(()),
    }
}

/// How many replaced versions of a task's notes are kept; the oldest go first, whatever
/// their age.
pub(super) const NOTES_VERSIONS_KEPT: u32 = 20;

/// Keeps the notes of `task` as a version, if `changed` says the write replaces them and they
/// have text; then drops the versions beyond [`NOTES_VERSIONS_KEPT`]. It runs in the
/// transaction that writes the new notes, for every edit of them: replacing, adding and
/// putting a version back. Numbers go up by one from the highest the task had, so a pruned
/// number is never reused.
pub(super) fn record_replaced_notes(
    tx: &Connection,
    task: &Task,
    changed: bool,
    author: &str,
    now: DateTime<Utc>,
) -> Result<()> {
    if !changed || task.notes_md.is_empty() {
        return Ok(());
    }
    let seq: u32 = tx.query_row(
        "SELECT COALESCE(MAX(seq), 0) + 1 FROM task_notes_versions WHERE task_id = ?1",
        [task.id],
        |row| row.get(0),
    )?;
    tx.execute(
        "INSERT INTO task_notes_versions
             (task_id, seq, notes_md, replaced_at, replaced_by, project_id, owner_id)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6,
                 (SELECT user_id FROM project_members WHERE project_id = ?6 AND role = 'owner'))",
        params![task.id, seq, task.notes_md, now, author, task.project_id],
    )?;
    tx.execute(
        "DELETE FROM task_notes_versions WHERE task_id = ?1 AND seq <= ?2",
        params![task.id, i64::from(seq) - i64::from(NOTES_VERSIONS_KEPT)],
    )?;
    Ok(())
}

/// The author of a patch, cleaned, or empty if it has none.
pub(super) fn patch_author(author: Option<&str>) -> Result<&str> {
    author.map_or(Ok(""), clean_author)
}

impl Store {
    /// The versions of the notes of a task that is not deleted, newest first.
    pub fn notes_history(&self, task: TaskId) -> Result<Vec<NotesVersion>> {
        self.live_task(task)?;
        versions(&self.conn, task, None)
    }

    /// Like [`Self::notes_history`], without the versions from when the task was in a project
    /// that `user` does not reach: moving it to a shared project does not share its past.
    /// Those of a project that is gone are for who owned it.
    pub fn notes_history_for(&self, user: Uuid, task: TaskId) -> Result<Vec<NotesVersion>> {
        self.live_task(task)?;
        versions(&self.conn, task, Some(user))
    }
}

fn versions(conn: &Connection, task: TaskId, viewer: Option<Uuid>) -> Result<Vec<NotesVersion>> {
    let mut statement = conn.prepare(&format!(
        "SELECT seq, notes_md, replaced_at, replaced_by FROM task_notes_versions
         WHERE task_id = ?1
           AND (?2 IS NULL OR project_id IN {}
                OR (owner_id = ?2
                    AND NOT EXISTS (SELECT 1 FROM projects WHERE id = project_id)))
         ORDER BY seq DESC",
        accessible_sql(2)
    ))?;
    let viewer = viewer.map(|user| user.to_string());
    let rows = statement.query_map(params![task, viewer], |row| {
        Ok(NotesVersion {
            seq: row.get(0)?,
            notes_md: row.get(1)?,
            replaced_at: row.get(2)?,
            replaced_by: row.get(3)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// The notes `edit` leaves in a task that has `current`, or `None` if they stay as they are.
///
/// Notes may predate a rule (the length, control characters), so only new text is checked:
/// sending the stored notes back, or adding to them, never fails because of the old text.
/// A replacement may differ from the stored notes and clean to the same text (a Windows line
/// ending is a newline), which is no change.
///
/// Added text is cleaned like new notes and joined with a blank line; the line breaks at
/// its ends and at the seam are dropped, and there is no separator to empty notes. Blank
/// text adds nothing. The length limit applies to the result.
pub(super) fn edited_notes(current: &str, edit: NotesEdit) -> Result<Option<String>> {
    let notes = match edit {
        NotesEdit::Replace(notes) if notes == current => return Ok(None),
        NotesEdit::Replace(notes) => clean_notes(&notes)?.into_owned(),
        NotesEdit::Extend { prepend, append } => {
            let (prepend, append) = (added_text(prepend)?, added_text(append)?);
            if prepend.is_none() && append.is_none() {
                return Ok(None);
            }
            let mut notes = current.to_string();
            if let Some(text) = prepend {
                notes = join(&text, &notes);
            }
            if let Some(text) = append {
                notes = join(&notes, &text);
            }
            let chars = notes.chars().count();
            if chars > MAX_NOTES_CHARS {
                return Err(too_long(chars));
            }
            notes
        }
    };
    Ok((notes != current).then_some(notes))
}

/// The text to add, cleaned and without the line breaks at its ends; `None` if it is blank.
fn added_text(text: Option<String>) -> Result<Option<String>> {
    let Some(text) = text.filter(|text| !text.trim().is_empty()) else {
        return Ok(None);
    };
    Ok(Some(clean_notes(&text)?.trim_matches('\n').to_string()))
}

/// `first` and `second` one blank line apart, or the one that has text if the other is blank.
fn join(first: &str, second: &str) -> String {
    let (first, second) = (
        first.trim_end_matches('\n'),
        second.trim_start_matches('\n'),
    );
    if first.trim().is_empty() {
        second.to_string()
    } else if second.trim().is_empty() {
        first.to_string()
    } else {
        format!("{first}\n\n{second}")
    }
}

/// Notes with their line ends as `\n`, rejected if they have a control character other
/// than a line break or a tab ([`forbidden_in_notes`]). `\r\n` and a lone `\r` become `\n`:
/// text copied from elsewhere often has them, and a raw `\r` would let text overwrite its
/// own line in a terminal.
pub(super) fn clean_notes(notes: &str) -> Result<Cow<'_, str>> {
    let notes = normalize_line_breaks(notes);
    let chars = notes.chars().count();
    if chars > MAX_NOTES_CHARS {
        return Err(too_long(chars));
    }
    check_text(&notes, TextField::Notes, forbidden_in_notes)?;
    Ok(notes)
}

fn too_long(chars: usize) -> Error {
    Error::Invalid(format!(
        "task notes can have at most {MAX_NOTES_CHARS} characters (these have {chars})"
    ))
}

#[cfg(test)]
mod tests {
    use super::super::testing::store_with_task;
    use super::*;
    use crate::model::{StageId, TaskFilter, TaskId, TaskPatch};
    use crate::store::Store;

    fn extend(prepend: Option<&str>, append: Option<&str>) -> TaskPatch {
        TaskPatch {
            notes_prepend: prepend.map(Into::into),
            notes_append: append.map(Into::into),
            ..Default::default()
        }
    }

    fn notes_after(store: &mut Store, id: TaskId, patch: TaskPatch) -> String {
        store.update_task(id, patch).unwrap().notes_md
    }

    fn with_notes(notes: &str) -> (Store, TaskId) {
        let (store, id) = store_with_task("t");
        store
            .conn
            .execute("UPDATE tasks SET notes_md = ?1", [notes])
            .unwrap();
        (store, id)
    }

    #[test]
    fn appending_to_empty_notes_adds_no_separator() {
        let (mut store, id) = store_with_task("t");
        assert_eq!(
            notes_after(&mut store, id, extend(None, Some("one"))),
            "one"
        );
        assert_eq!(
            notes_after(&mut store, id, extend(None, Some("two"))),
            "one\n\ntwo"
        );
    }

    #[test]
    fn line_breaks_at_the_seam_and_the_ends_are_dropped() {
        let (mut store, id) = with_notes("old\n\n");
        let patch = extend(Some("\n\nbefore\n"), Some("\nafter\n\n"));
        assert_eq!(notes_after(&mut store, id, patch), "before\n\nold\n\nafter");
    }

    #[test]
    fn text_is_cleaned_like_new_notes() {
        let (mut store, id) = with_notes("old");
        assert_eq!(
            notes_after(&mut store, id, extend(None, Some("a\r\nb\rc"))),
            "old\n\na\nb\nc"
        );
        let err = store
            .update_task(id, extend(None, Some("x\u{1b}[2Jy")))
            .unwrap_err();
        assert!(matches!(err, Error::ControlCharacter { .. }), "{err:?}");
    }

    #[test]
    fn the_limit_applies_to_the_total() {
        let (mut store, id) = with_notes(&"a".repeat(MAX_NOTES_CHARS - 3));
        let err = store
            .update_task(id, extend(None, Some("bcd")))
            .unwrap_err();
        assert!(matches!(err, Error::Invalid(_)), "{err:?}");
        // 2 for the separator and 1 for the text: exactly at the limit.
        let task = store.update_task(id, extend(None, Some("b"))).unwrap();
        assert_eq!(task.notes_md.chars().count(), MAX_NOTES_CHARS);
    }

    #[test]
    fn old_notes_that_would_not_pass_today_do_not_stop_an_append() {
        let (mut store, id) = with_notes("old \u{1b}[2J notes");
        assert_eq!(
            notes_after(&mut store, id, extend(None, Some("new"))),
            "old \u{1b}[2J notes\n\nnew"
        );
    }

    #[test]
    fn blank_text_changes_nothing() {
        let (mut store, id) = with_notes("old\n");
        let before = store.live_task(id).unwrap();
        for patch in [extend(None, Some("")), extend(Some("  \n"), Some("\n\n"))] {
            let task = store.update_task(id, patch).unwrap();
            assert_eq!(task.notes_md, "old\n");
            assert_eq!(task.updated_at, before.updated_at);
        }
    }

    #[test]
    fn blank_text_changes_nothing_even_if_the_notes_are_over_the_limit() {
        let (mut store, id) = with_notes(&"a".repeat(MAX_NOTES_CHARS + 5));
        let task = store.update_task(id, extend(None, Some("  "))).unwrap();
        assert_eq!(task.notes_md.chars().count(), MAX_NOTES_CHARS + 5);
    }

    #[test]
    fn replacing_and_adding_together_is_refused() {
        let (mut store, id) = store_with_task("t");
        for patch in [
            TaskPatch {
                notes_md: Some("new".into()),
                notes_append: Some("x".into()),
                ..Default::default()
            },
            TaskPatch {
                notes_md: Some("new".into()),
                notes_prepend: Some("x".into()),
                ..Default::default()
            },
        ] {
            assert!(matches!(
                store.update_task(id, patch),
                Err(Error::Invalid(_))
            ));
        }
    }

    fn guarded(hash: &str, notes: Option<&str>, stage: Option<StageId>) -> TaskPatch {
        TaskPatch {
            if_notes_hash: Some(hash.into()),
            notes_md: notes.map(Into::into),
            stage: stage.map(Some),
            ..Default::default()
        }
    }

    #[test]
    fn notes_are_replaced_when_the_hash_matches() {
        let (mut store, id) = with_notes("old");
        let patch = guarded(&notes_hash("old"), Some("new"), None);
        assert_eq!(notes_after(&mut store, id, patch), "new");
    }

    #[test]
    fn stale_notes_are_refused_and_nothing_is_written() {
        let (mut store, id) = with_notes("old");
        let before = store.live_task(id).unwrap();
        let patch = guarded(
            &notes_hash("older"),
            Some("new"),
            Some(StageId::NEEDS_INPUT),
        );
        let err = store.update_task(id, patch).unwrap_err();
        assert!(
            matches!(err, Error::NotesChanged { task } if task == id),
            "{err:?}"
        );
        assert_eq!(store.live_task(id).unwrap(), before);
    }

    #[test]
    fn the_hash_is_checked_before_nothing_changes_is_decided() {
        let (mut store, id) = with_notes("old");
        let err = store
            .update_task(id, guarded("0000000000000000", Some("old"), None))
            .unwrap_err();
        assert!(matches!(err, Error::NotesChanged { .. }), "{err:?}");
    }

    #[test]
    fn a_change_of_stage_in_between_is_no_conflict() {
        let (mut store, id) = with_notes("old");
        let hash = notes_hash("old");
        store
            .update_task(
                id,
                TaskPatch {
                    stage: Some(Some(StageId::NEEDS_INPUT)),
                    ..Default::default()
                },
            )
            .unwrap();
        let task = store
            .update_task(id, guarded(&hash, Some("new"), None))
            .unwrap();
        assert_eq!(task.notes_md, "new");
    }

    #[test]
    fn search_finds_the_appended_word() {
        let (mut store, id) = with_notes("old");
        notes_after(&mut store, id, extend(None, Some("zebrafish")));
        let hits = store.search("zebrafish", &TaskFilter::default()).unwrap();
        assert_eq!(hits.len(), 1);
    }
    fn replace(notes: &str, author: Option<&str>) -> TaskPatch {
        TaskPatch {
            notes_md: Some(notes.into()),
            author: author.map(Into::into),
            ..Default::default()
        }
    }

    fn history(store: &Store, id: TaskId) -> Vec<(u32, String, String)> {
        let versions = store.notes_history(id).unwrap();
        let tuple = |v: NotesVersion| (v.seq, v.notes_md, v.replaced_by);
        versions.into_iter().map(tuple).collect()
    }

    #[test]
    fn a_change_keeps_the_previous_notes_with_their_author() {
        let (mut store, id) = with_notes("one");
        store
            .update_task(id, replace("two", Some(" Opus ")))
            .unwrap();
        notes_after(&mut store, id, extend(None, Some("three")));
        store.update_task(id, replace("four", None)).unwrap();
        assert_eq!(
            history(&store, id),
            [
                (3, "two\n\nthree".into(), String::new()),
                (2, "two".into(), String::new()),
                (1, "one".into(), "Opus".into()),
            ]
        );
    }

    #[test]
    fn nothing_is_kept_when_the_notes_do_not_change_or_were_empty() {
        let (mut store, id) = store_with_task("t");
        store.update_task(id, replace("a\nb", None)).unwrap();
        assert_eq!(history(&store, id).len(), 0);
        store.update_task(id, replace("a\nb", None)).unwrap();
        store.update_task(id, replace("a\r\nb", None)).unwrap();
        let title = TaskPatch {
            title: Some("other".into()),
            ..Default::default()
        };
        store.update_task(id, title).unwrap();
        assert_eq!(history(&store, id).len(), 0);
    }

    #[test]
    fn only_the_last_versions_are_kept_and_numbers_are_not_reused() {
        let (mut store, id) = with_notes("v0");
        for n in 1..=21 {
            store
                .update_task(id, replace(&format!("v{n}"), None))
                .unwrap();
        }
        let seqs: Vec<u32> = history(&store, id).iter().map(|v| v.0).collect();
        assert_eq!(seqs.len(), NOTES_VERSIONS_KEPT as usize);
        assert_eq!((seqs[0], seqs[19]), (21, 2));
        store.update_task(id, replace("v22", None)).unwrap();
        let versions = history(&store, id);
        assert_eq!((versions[0].0, versions[0].1.as_str()), (22, "v21"));
        assert_eq!(versions.len(), 20);
    }

    #[test]
    fn a_bad_author_refuses_the_patch() {
        let (mut store, id) = with_notes("one");
        for author in ["a\nb", &"x".repeat(101)] {
            let err = store.update_task(id, replace("two", Some(author)));
            assert!(err.is_err(), "{author:?}");
        }
        assert_eq!(store.live_task(id).unwrap().notes_md, "one");
        assert_eq!(history(&store, id).len(), 0);
    }

    #[test]
    fn the_history_goes_with_a_purged_task_and_needs_a_live_one() {
        let (mut store, id) = with_notes("one");
        store.update_task(id, replace("two", None)).unwrap();
        store.delete_task(id).unwrap();
        assert!(matches!(
            store.notes_history(id),
            Err(Error::NotFound { .. })
        ));
        store
            .purge_deleted_tasks(Utc::now() + chrono::Duration::days(1))
            .unwrap();
        let left: i64 = store
            .conn
            .query_row("SELECT COUNT(*) FROM task_notes_versions", [], |r| r.get(0))
            .unwrap();
        assert_eq!(left, 0);
    }
}
