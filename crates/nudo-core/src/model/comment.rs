//! Comments on a task (ADR 0030), and the questions among them (ADR 0103).

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{CommentId, Task, TaskId, short_id};

/// Most options a question can offer.
pub const MAX_OPTIONS: usize = 9;

/// Longest option a question can offer, in characters.
pub const MAX_OPTION_CHARS: usize = 100;

/// What a comment is: a note, or a question that waits for an answer (ADR 0103).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "json-schema", schemars(extend("x-nudo-unknown" = "unknown")))]
pub enum CommentKind {
    #[default]
    Note,
    Question,
    /// What a kind this build does not know reads as. Last: serde only takes `other` on
    /// the last variant. The store refuses to write it.
    #[serde(other)]
    Unknown,
}

impl CommentKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Note => "note",
            Self::Question => "question",
            Self::Unknown => "unknown",
        }
    }
}

/// What [`crate::Store::add_comment`] needs to add a comment. Options make it a question
/// whatever its `kind` says.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NewComment {
    pub body_md: String,
    pub author: String,
    pub kind: CommentKind,
    pub options: Vec<String>,
    pub reply_to: Option<CommentId>,
}

/// A comment on a task: Markdown, like the notes, and kept apart from them (ADR 0030).
/// Serializes with an extra `short_id` after `id`, as [`Task`] does; deserializing
/// ignores it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct Comment {
    pub id: CommentId,
    pub task_id: TaskId,
    pub body_md: String,
    /// Who wrote it, as shown (ADR 0040); empty for comments written before authors
    /// existed or by a client that gave none.
    #[serde(default)]
    pub author: String,
    pub created_at: DateTime<Utc>,
    /// A note, or a question (ADR 0103). Missing from an older server's comments.
    #[serde(default)]
    pub kind: CommentKind,
    /// The answers a question suggests, in order; empty for none and for notes. Missing
    /// from an older server's comments.
    #[serde(default)]
    pub options: Vec<String>,
    /// The comment of the same task that this one replies to. Missing from an older
    /// server's comments.
    #[serde(default)]
    pub reply_to: Option<CommentId>,
    /// When the question was withdrawn; `None` for anything else. Missing from an older
    /// server's comments.
    #[serde(default)]
    pub withdrawn_at: Option<DateTime<Utc>>,
    /// The user who wrote it; null for a comment nobody wrote through the server. Missing
    /// from an older server's comments. `author` stays the name the client gave.
    #[serde(default)]
    pub created_by: Option<Uuid>,
}

impl Comment {
    pub fn short_id(&self) -> String {
        short_id(&self.id)
    }

    /// The comments of `task` that reply directly to this one: replies to a reply are not
    /// among them.
    pub fn answers<'a>(&'a self, task: &'a Task) -> impl Iterator<Item = &'a Self> + 'a {
        task.comments
            .iter()
            .filter(move |c| c.reply_to == Some(self.id))
    }

    /// Whether this is a question that nobody withdrew (ADR 0103).
    pub fn is_live_question(&self) -> bool {
        self.kind == CommentKind::Question && self.withdrawn_at.is_none()
    }
}

impl Task {
    /// The questions of this task that are still open: not withdrawn, and with no comment
    /// that replies to them directly, from whoever (ADR 0103). The one definition: the
    /// store, the CLI and the TUI all use it. It reads `comments`, so it is empty for a
    /// task that was not loaded with them.
    pub fn open_questions(&self) -> Vec<&Comment> {
        self.comments
            .iter()
            .filter(|c| c.is_live_question() && c.answers(self).next().is_none())
            .collect()
    }

    /// The comments of this task in threads: each one, oldest first, followed by its
    /// replies, each of those followed by its own, and so on. A reply whose comment is not
    /// among them (deleted) stands where it was written.
    pub fn threaded_comments(&self) -> Vec<&Comment> {
        let is_here = |id: &CommentId| self.comments.iter().any(|c| c.id == *id);
        let mut out = Vec::with_capacity(self.comments.len());
        let roots = self
            .comments
            .iter()
            .filter(|c| !c.reply_to.as_ref().is_some_and(is_here));
        for root in roots {
            self.push_thread(root, &mut out);
        }
        // Only replies that answer each other in a loop are left; they go at the end.
        for comment in &self.comments {
            self.push_thread(comment, &mut out);
        }
        out
    }

    /// Pushes `comment` and, under it, its replies with theirs. A comment already pushed is
    /// not pushed again, so a loop of replies cannot run forever.
    fn push_thread<'a>(&'a self, comment: &'a Comment, out: &mut Vec<&'a Comment>) {
        if out.iter().any(|c| c.id == comment.id) {
            return;
        }
        out.push(comment);
        for reply in comment.answers(self) {
            self.push_thread(reply, out);
        }
    }
}

/// Wire form of `Comment`: keep its fields in sync.
#[derive(Serialize)]
#[cfg_attr(
    feature = "json-schema",
    derive(schemars::JsonSchema),
    schemars(rename = "Comment")
)]
struct CommentWire<'a> {
    id: &'a CommentId,
    short_id: String,
    task_id: &'a TaskId,
    body_md: &'a str,
    author: &'a str,
    created_at: &'a DateTime<Utc>,
    kind: CommentKind,
    options: &'a [String],
    reply_to: &'a Option<CommentId>,
    withdrawn_at: &'a Option<DateTime<Utc>>,
    created_by: &'a Option<Uuid>,
}

impl Serialize for Comment {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        CommentWire {
            id: &self.id,
            short_id: self.short_id(),
            task_id: &self.task_id,
            body_md: &self.body_md,
            author: &self.author,
            created_at: &self.created_at,
            kind: self.kind,
            options: &self.options,
            reply_to: &self.reply_to,
            withdrawn_at: &self.withdrawn_at,
            created_by: &self.created_by,
        }
        .serialize(serializer)
    }
}

#[cfg(feature = "json-schema")]
crate::schema::delegate_json_schema!(Comment => CommentWire<'static>);

#[cfg(test)]
mod tests {
    use serde_json::json;
    use uuid::Uuid;

    use super::*;

    fn comment(n: u128, kind: CommentKind, reply_to: Option<u128>) -> Comment {
        Comment {
            id: CommentId::from_uuid(Uuid::from_u128(n)),
            kind,
            reply_to: reply_to.map(|r| CommentId::from_uuid(Uuid::from_u128(r))),
            ..Comment::default()
        }
    }

    fn task_with(comments: Vec<Comment>) -> Task {
        Task {
            comments,
            ..crate::model::tests::fixed_task()
        }
    }

    /// The ids of `task`'s comments in threads, as their numbers.
    fn threaded(task: &Task) -> Vec<u128> {
        (task.threaded_comments().iter())
            .map(|c| c.id.as_uuid().as_u128())
            .collect()
    }

    #[test]
    fn a_reply_comes_right_under_its_comment_and_a_reply_to_it_under_it() {
        use CommentKind::Note;
        let task = task_with(vec![
            comment(1, Note, None),
            comment(2, Note, None),
            comment(3, Note, Some(1)),
            comment(4, Note, Some(2)),
            comment(5, Note, Some(3)),
            comment(6, Note, Some(1)),
        ]);
        assert_eq!(threaded(&task), [1, 3, 5, 6, 2, 4]);
    }

    #[test]
    fn a_reply_to_a_deleted_comment_stays_where_it_was_written() {
        use CommentKind::Note;
        let task = task_with(vec![
            comment(1, Note, None),
            comment(2, Note, Some(9)),
            comment(3, Note, None),
        ]);
        assert_eq!(threaded(&task), [1, 2, 3]);
    }

    #[test]
    fn replies_that_answer_each_other_still_show_once() {
        use CommentKind::Note;
        let task = task_with(vec![
            comment(1, Note, None),
            comment(2, Note, Some(3)),
            comment(3, Note, Some(2)),
        ]);
        assert_eq!(threaded(&task), [1, 2, 3]);
    }

    #[test]
    fn an_open_question_has_no_direct_answer_and_is_not_withdrawn() {
        use CommentKind::{Note, Question};
        let mut withdrawn = comment(3, Question, None);
        withdrawn.withdrawn_at = Some(Utc::now());
        let task = task_with(vec![
            comment(1, Question, None),
            comment(2, Question, None),
            withdrawn,
            comment(4, Note, Some(2)),
            // A reply to the answer does not answer the question again.
            comment(5, Note, Some(4)),
            comment(6, Question, Some(4)),
        ]);
        let open: Vec<_> = task.open_questions().iter().map(|c| c.id).collect();
        assert_eq!(
            open,
            [1, 6].map(|n| CommentId::from_uuid(Uuid::from_u128(n)))
        );
        let answers: Vec<_> = task.comments[1].answers(&task).map(|c| c.id).collect();
        assert_eq!(answers, [CommentId::from_uuid(Uuid::from_u128(4))]);
    }

    #[test]
    fn a_comment_from_an_older_server_reads_as_a_note() {
        let json = json!({
            "id": "00000000-0000-0000-0000-000000000001",
            "task_id": "00000000-0000-0000-0000-000000000002",
            "body_md": "old",
            "created_at": "2026-11-08T11:00:00Z",
        });
        let read = serde_json::from_value::<Comment>(json).unwrap();
        assert_eq!(read.kind, CommentKind::Note);
        assert!(read.options.is_empty() && read.reply_to.is_none());
        assert!(read.withdrawn_at.is_none());
    }

    #[test]
    fn a_kind_this_build_does_not_know_reads_as_unknown() {
        assert_eq!(
            serde_json::from_value::<CommentKind>(json!("poll")).unwrap(),
            CommentKind::Unknown
        );
        assert_eq!(
            serde_json::to_value(CommentKind::Question).unwrap(),
            json!("question")
        );
        assert_eq!(CommentKind::Unknown.as_str(), "unknown");
    }
}
