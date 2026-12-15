//! The text of the notes and comment inputs, kept in memory when the input is closed with
//! `esc` or its write fails, so that opening the same input again brings it back.

use std::collections::HashMap;

use nudo_core::model::{CommentId, TaskId};

use super::{App, Input, InputKind};
use crate::tui::shared::effect::Effect;

/// Whose text a draft is: the notes of a task, a new comment on a task, a reply to a
/// comment, or the body being edited of a comment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DraftKey {
    Notes(TaskId),
    Comment(TaskId),
    /// A reply to a comment.
    Reply(CommentId),
    EditComment(CommentId),
}

impl DraftKey {
    /// The draft of an input, if its text is kept.
    pub fn of(kind: &InputKind) -> Option<Self> {
        match kind {
            InputKind::Notes(id) => Some(Self::Notes(*id)),
            InputKind::Comment(id) => Some(Self::Comment(*id)),
            InputKind::Reply(id) => Some(Self::Reply(*id)),
            InputKind::EditComment(id) => Some(Self::EditComment(*id)),
            _ => None,
        }
    }

    /// The draft that a write closes once it succeeds.
    pub fn of_effect(effect: &Effect) -> Option<Self> {
        match effect {
            Effect::SetNotes { id, .. } => Some(Self::Notes(*id)),
            Effect::AddComment {
                reply_to: Some(comment),
                ..
            } => Some(Self::Reply(*comment)),
            Effect::AddComment { id, .. } => Some(Self::Comment(*id)),
            Effect::EditComment { id, .. } => Some(Self::EditComment(*id)),
            _ => None,
        }
    }
}

/// The drafts of the session.
#[derive(Debug, Default)]
pub struct Drafts {
    texts: HashMap<DraftKey, String>,
    /// For the notes of a task being edited: the hash of the notes the editing started from,
    /// which the save sends so that notes changed by someone else are not overwritten.
    bases: HashMap<TaskId, String>,
}

impl Drafts {
    /// How many drafts there are.
    pub fn count(&self) -> usize {
        self.texts.len()
    }

    pub(super) fn get(&self, key: DraftKey) -> Option<&str> {
        self.texts.get(&key).map(String::as_str)
    }

    pub(super) fn store(&mut self, key: DraftKey, text: String) {
        self.texts.insert(key, text);
    }

    pub(super) fn remove(&mut self, key: DraftKey) {
        self.texts.remove(&key);
        if let DraftKey::Notes(id) = key {
            self.bases.remove(&id);
        }
    }
}

/// Whether `text` is not worth keeping next to `base`: blank, or what is saved already.
fn is_trivial(text: &str, base: &str) -> bool {
    text.trim().is_empty() || text.trim_end() == base.trim_end()
}

impl App {
    /// Whether `key` has a draft to reopen.
    pub fn has_draft(&self, key: DraftKey) -> bool {
        self.session().drafts().get(key).is_some()
    }

    /// Keeps `text` as the draft of `key`.
    pub fn store_draft(&mut self, key: DraftKey, text: String) {
        self.session.drafts_mut().store(key, text);
    }

    /// Takes the notes on screen of task `id` as the base of the editing that opens. A draft
    /// that still has its base keeps it: its text was written over those older notes, and the
    /// save is checked against them. `fresh` starts over, as the editor always opens the
    /// notes on screen.
    pub fn open_notes_base(&mut self, id: TaskId, fresh: bool) {
        let Some(task) = self.task(id) else {
            return;
        };
        let hash = nudo_core::model::notes_hash(&task.notes_md);
        let bases = &mut self.session.drafts_mut().bases;
        if fresh {
            bases.insert(id, hash);
        } else {
            bases.entry(id).or_insert(hash);
        }
    }

    /// The hash of the notes the editing of task `id` started from.
    pub fn notes_base(&self, id: TaskId) -> Option<String> {
        self.session().drafts().bases.get(&id).cloned()
    }

    /// Forgets the base of task `id`, so that the next editing takes the current notes. The
    /// draft stays.
    pub fn drop_notes_base(&mut self, id: TaskId) {
        self.session.drafts_mut().bases.remove(&id);
    }

    /// Forgets the draft of `key`.
    pub fn drop_draft(&mut self, key: DraftKey) {
        self.session.drafts_mut().remove(key);
    }

    /// Keeps what was typed in `input`, closed with `esc`, or forgets the draft if there
    /// is nothing worth keeping next to the saved text. Says so in the footer.
    pub fn keep_draft(&mut self, input: &Input) {
        let Some(key) = DraftKey::of(&input.kind) else {
            return;
        };
        let base = self.saved_text(&input.kind);
        let text = input.field.text();
        if is_trivial(text, &base) {
            self.drop_draft(key);
        } else {
            self.store_draft(key, text.to_string());
            self.set_status(fl!("tui-draft-kept"), false);
        }
    }

    /// The text saved for the input of `kind`: the notes of the task, nothing for a new
    /// comment, the body of the comment.
    fn saved_text(&self, kind: &InputKind) -> String {
        match kind {
            InputKind::Notes(id) => self.task(*id).map(|t| t.notes_md.clone()),
            InputKind::EditComment(id) => self.comment(*id).map(|c| c.body_md.clone()),
            _ => None,
        }
        .unwrap_or_default()
    }

    /// The input of `kind` opened over `base`, with its draft if it has one that differs
    /// from `base`, saying so in the footer.
    pub fn input_with_draft(&mut self, kind: InputKind, base: &str) -> Input {
        let Some(key) = DraftKey::of(&kind) else {
            return Input::new(kind, base);
        };
        let draft = self.session().drafts().get(key).map(str::to_owned);
        match draft {
            Some(draft) if !is_trivial(&draft, base) => {
                self.set_status(fl!("tui-draft-restored"), false);
                Input::new(kind, &draft)
            }
            Some(_) => {
                self.drop_draft(key);
                Input::new(kind, base)
            }
            None => Input::new(kind, base),
        }
    }
}
