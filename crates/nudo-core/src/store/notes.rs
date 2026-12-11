//! A task's notes: cleaning new text and applying an edit to the stored notes.

use std::borrow::Cow;

use super::check_text;
use crate::model::MAX_NOTES_CHARS;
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
            let mut notes = current.to_string();
            if let Some(text) = added_text(prepend)? {
                notes = join(&text, &notes);
            }
            if let Some(text) = added_text(append)? {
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
    use crate::model::{TaskFilter, TaskId, TaskPatch};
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

    #[test]
    fn search_finds_the_appended_word() {
        let (mut store, id) = with_notes("old");
        notes_after(&mut store, id, extend(None, Some("zebrafish")));
        let hits = store.search("zebrafish", &TaskFilter::default()).unwrap();
        assert_eq!(hits.len(), 1);
    }
}
