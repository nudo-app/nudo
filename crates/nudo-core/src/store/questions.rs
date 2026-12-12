//! Questions among the comments of a task, and what they do to its stage (ADR 0103): a
//! live task that is not completed and has open questions is in `needs-input`, or has no
//! stage at all (parked). A question moves the task there, the task can lose its stage but
//! can't go to another one while a question is open, and deleting an answer, or reopening
//! the task, applies the rule again; a note moves nothing, and closing the last open question
//! (an answer, a withdrawal or a deletion) sends a `needs-input` task to `open`. Which questions are open is
//! decided once, by [`Task::open_questions`].

use chrono::Utc;
use rusqlite::params;

use super::{Store, set_stage_sql};
use crate::model::{Comment, CommentId, CommentKind, StageId, Task};
use crate::{Error, Rejection, Result};

/// Refuses a stage patch that gives a task with open questions a stage other than
/// `needs-input`. Losing the stage (`None`) is allowed: the task is parked and its
/// questions stay open without effect, like when it is completed (ADR 0114).
pub(super) fn check_stage_leaves(task: &Task, new_stage: Option<StageId>) -> Result<()> {
    if task.is_completed() || new_stage.is_none() || new_stage == Some(StageId::NEEDS_INPUT) {
        return Ok(());
    }
    let open = task.open_questions();
    if open.is_empty() {
        return Ok(());
    }
    Err(Error::OpenQuestions {
        task: task.id,
        questions: open.into_iter().map(|c| c.id).collect(),
    })
}

impl Store {
    /// Moves the task to `needs-input` when the rule asks for it: it is not completed, it
    /// has open questions and it is not there yet. The move changes `updated_at`, like a
    /// stage patch. Call it inside the transaction that wrote the comment.
    pub(super) fn hold_for_questions(&mut self, id: crate::model::TaskId) -> Result<()> {
        let task = self.task(id)?;
        if task.is_completed()
            || task.stage == Some(StageId::NEEDS_INPUT)
            || task.open_questions().is_empty()
        {
            return Ok(());
        }
        self.enter_stage(id, StageId::NEEDS_INPUT)
    }

    /// Puts the task in `stage` as of now, stamping `stage_entered_at` and `updated_at`.
    fn enter_stage(&mut self, id: crate::model::TaskId, stage: StageId) -> Result<()> {
        let set = set_stage_sql("?2", "?3");
        self.conn.execute(
            &format!("UPDATE tasks SET {set}, updated_at = ?3 WHERE id = ?1"),
            params![id, stage, Utc::now()],
        )?;
        Ok(())
    }

    /// Moves the task from `needs-input` to `open` when a write closed its last open
    /// question: `before` questions were open, none is now, the task is in `needs-input`
    /// and not completed. `open` is the green light, as the previous stage isn't kept.
    /// Call it inside the transaction that wrote the comment.
    pub(super) fn release_if_answered(
        &mut self,
        id: crate::model::TaskId,
        before: usize,
    ) -> Result<()> {
        let task = self.task(id)?;
        if before == 0
            || !task.open_questions().is_empty()
            || task.is_completed()
            || task.stage != Some(StageId::NEEDS_INPUT)
        {
            return Ok(());
        }
        self.enter_stage(id, StageId::OPEN)
    }

    /// Withdraws a question, given by its ID, so it no longer waits for an answer. It is
    /// returned as it is, with nothing written, when it is already closed: answered or
    /// withdrawn. Closing the last open question of a `needs-input` task sends it to
    /// `open`, like answering it; otherwise the task's stage and `updated_at` stay as
    /// they are. A comment that is not a question is refused (ADR 0103).
    pub fn withdraw_comment(&mut self, id: CommentId) -> Result<Comment> {
        let comment = self.find_comment(&id.to_string())?;
        if comment.kind != CommentKind::Question {
            return Err(Error::Rejected(Rejection::NotAQuestion));
        }
        let task = self.task(comment.task_id)?;
        let closed = comment.withdrawn_at.is_some() || comment.answers(&task).next().is_some();
        if closed {
            return Ok(comment);
        }
        let now = Utc::now();
        let before = task.open_questions().len();
        self.immediate(|store| {
            store.conn.execute(
                "UPDATE comments SET withdrawn_at = ?2 WHERE id = ?1",
                params![id, now],
            )?;
            store.release_if_answered(comment.task_id, before)
        })?;
        Ok(Comment {
            withdrawn_at: Some(now),
            ..comment
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::{store_with_factory, store_with_task};
    use crate::model::{CommentKind, NewComment, StageId, TaskId, TaskPatch};
    use crate::{Error, Rejection, Store};

    fn question(store: &mut Store, task: TaskId, body: &str) -> crate::model::Comment {
        store
            .add_comment(
                task,
                &NewComment {
                    body_md: body.into(),
                    kind: CommentKind::Question,
                    ..NewComment::default()
                },
            )
            .unwrap()
    }

    fn answer(store: &mut Store, task: TaskId, to: crate::model::CommentId) {
        store
            .add_comment(
                task,
                &NewComment {
                    body_md: "yes".into(),
                    reply_to: Some(to),
                    ..NewComment::default()
                },
            )
            .unwrap();
    }

    fn stage(store: &Store, task: TaskId) -> Option<StageId> {
        store.task(task).unwrap().stage
    }

    fn set_stage(store: &mut Store, task: TaskId, stage: Option<StageId>) -> crate::Result<()> {
        store
            .update_task(
                task,
                TaskPatch {
                    stage: Some(stage),
                    ..TaskPatch::default()
                },
            )
            .map(|_| ())
    }

    fn reason(err: &Error) -> Option<&Rejection> {
        err.reason()
    }

    #[test]
    fn a_question_moves_the_task_to_needs_input_and_another_does_not_move_it_again() {
        let (mut store, task) = store_with_task("t");
        let before = store.task(task).unwrap().updated_at;
        question(&mut store, task, "which one?");
        let moved = store.task(task).unwrap();
        assert_eq!(moved.stage, Some(StageId::NEEDS_INPUT));
        assert!(moved.updated_at > before);
        question(&mut store, task, "and this?");
        assert_eq!(store.task(task).unwrap().updated_at, moved.updated_at);
        assert_eq!(store.task(task).unwrap().open_questions().len(), 2);
    }

    #[test]
    fn a_task_with_open_questions_cannot_leave_needs_input() {
        let (mut store, task) = store_with_factory("t");
        let first = question(&mut store, task, "one?");
        let second = question(&mut store, task, "two?");
        for stage in [
            Some(StageId::IN_PROGRESS),
            Some(StageId::OPEN),
            Some(StageId::READY),
        ] {
            match set_stage(&mut store, task, stage).unwrap_err() {
                Error::OpenQuestions { task: t, questions } => {
                    assert_eq!(t, task);
                    assert_eq!(questions, [first.id, second.id]);
                }
                other => panic!("{other}"),
            }
        }
        set_stage(&mut store, task, Some(StageId::NEEDS_INPUT)).unwrap();
        assert_eq!(stage(&store, task), Some(StageId::NEEDS_INPUT));
    }

    #[test]
    fn a_task_with_open_questions_can_lose_its_stage() {
        let (mut store, task) = store_with_factory("t");
        question(&mut store, task, "one?");
        set_stage(&mut store, task, None).unwrap();
        assert_eq!(stage(&store, task), None);
        assert_eq!(store.task(task).unwrap().open_questions().len(), 1);
        for other in [StageId::OPEN, StageId::READY] {
            assert!(matches!(
                set_stage(&mut store, task, Some(other)).unwrap_err(),
                Error::OpenQuestions { .. }
            ));
        }
        set_stage(&mut store, task, Some(StageId::NEEDS_INPUT)).unwrap();
        assert_eq!(stage(&store, task), Some(StageId::NEEDS_INPUT));
    }

    fn note(store: &mut Store, task: TaskId) -> crate::model::Comment {
        store
            .add_comment(
                task,
                &NewComment {
                    body_md: "a note".into(),
                    ..NewComment::default()
                },
            )
            .unwrap()
    }

    #[test]
    fn a_note_an_answer_or_a_deleted_note_does_not_move_a_task_without_stage() {
        let (mut store, task) = store_with_factory("t");
        let first = question(&mut store, task, "one?");
        set_stage(&mut store, task, None).unwrap();
        let n = note(&mut store, task);
        assert_eq!(stage(&store, task), None);
        store.delete_comment(n.id).unwrap();
        assert_eq!(stage(&store, task), None);
        answer(&mut store, task, first.id);
        assert_eq!(stage(&store, task), None);
        question(&mut store, task, "two?");
        set_stage(&mut store, task, None).unwrap();
        store.withdraw_comment(first.id).unwrap();
        assert_eq!(stage(&store, task), None);
    }

    #[test]
    fn a_new_question_or_a_deleted_answer_moves_a_task_without_stage_to_needs_input() {
        let (mut store, task) = store_with_factory("t");
        let first = question(&mut store, task, "one?");
        answer(&mut store, task, first.id);
        let reply = store.task(task).unwrap().comments.last().unwrap().id;
        set_stage(&mut store, task, None).unwrap();
        store.delete_comment(reply).unwrap();
        assert_eq!(stage(&store, task), Some(StageId::NEEDS_INPUT));

        set_stage(&mut store, task, None).unwrap();
        question(&mut store, task, "two?");
        assert_eq!(stage(&store, task), Some(StageId::NEEDS_INPUT));
    }

    #[test]
    fn leaving_is_allowed_once_answered_or_withdrawn_and_only_the_last_one_releases_it() {
        let (mut store, task) = store_with_factory("t");
        let first = question(&mut store, task, "one?");
        let second = question(&mut store, task, "two?");
        answer(&mut store, task, first.id);
        assert_eq!(stage(&store, task), Some(StageId::NEEDS_INPUT));
        assert!(set_stage(&mut store, task, Some(StageId::IN_PROGRESS)).is_err());
        store.withdraw_comment(second.id).unwrap();
        assert_eq!(stage(&store, task), Some(StageId::OPEN));
        set_stage(&mut store, task, Some(StageId::IN_PROGRESS)).unwrap();
        assert_eq!(stage(&store, task), Some(StageId::IN_PROGRESS));
    }

    #[test]
    fn the_last_answer_sends_the_task_to_open_with_a_new_mark() {
        let (mut store, task) = store_with_factory("t");
        let first = question(&mut store, task, "one?");
        let second = question(&mut store, task, "two?");
        let held = store.task(task).unwrap();
        answer(&mut store, task, first.id);
        assert_eq!(stage(&store, task), Some(StageId::NEEDS_INPUT));
        assert_eq!(store.task(task).unwrap().updated_at, held.updated_at);
        answer(&mut store, task, second.id);
        let released = store.task(task).unwrap();
        assert_eq!(released.stage, Some(StageId::OPEN));
        assert!(released.updated_at > held.updated_at);
        assert_eq!(released.stage_entered_at, Some(released.updated_at));
    }

    #[test]
    fn withdrawing_or_deleting_the_last_open_question_sends_the_task_to_open() {
        let (mut store, task) = store_with_factory("t");
        let asked = question(&mut store, task, "one?");
        store.withdraw_comment(asked.id).unwrap();
        assert_eq!(stage(&store, task), Some(StageId::OPEN));

        let (mut store, task) = store_with_factory("t");
        let asked = question(&mut store, task, "one?");
        let other = question(&mut store, task, "two?");
        store.delete_comment(asked.id).unwrap();
        assert_eq!(stage(&store, task), Some(StageId::NEEDS_INPUT));
        store.delete_comment(other.id).unwrap();
        assert_eq!(stage(&store, task), Some(StageId::OPEN));
    }

    #[test]
    fn parked_completed_and_question_less_tasks_are_not_released() {
        let (mut store, task) = store_with_factory("t");
        let asked = question(&mut store, task, "one?");
        set_stage(&mut store, task, None).unwrap();
        answer(&mut store, task, asked.id);
        assert_eq!(stage(&store, task), None);

        let (mut store, task) = store_with_factory("t");
        let asked = question(&mut store, task, "one?");
        store.complete_task(task).unwrap();
        store.withdraw_comment(asked.id).unwrap();
        assert_eq!(stage(&store, task), None);

        // `needs-input` set by hand, with no question ever asked.
        let (mut store, task) = store_with_factory("t");
        set_stage(&mut store, task, Some(StageId::NEEDS_INPUT)).unwrap();
        let note = note(&mut store, task);
        store.delete_comment(note.id).unwrap();
        assert_eq!(stage(&store, task), Some(StageId::NEEDS_INPUT));
    }

    #[test]
    fn a_failed_release_rolls_the_answer_back() {
        let (mut store, task) = store_with_factory("t");
        let asked = question(&mut store, task, "one?");
        store
            .conn
            .execute_batch(
                "CREATE TRIGGER no_release BEFORE UPDATE OF stage ON tasks
                 WHEN NEW.stage = 'open' BEGIN SELECT RAISE(ABORT, 'no'); END;",
            )
            .unwrap();
        let err = store
            .add_comment(
                task,
                &NewComment {
                    body_md: "yes".into(),
                    reply_to: Some(asked.id),
                    ..NewComment::default()
                },
            )
            .unwrap_err();
        assert!(matches!(err, Error::Db(_)), "{err}");
        assert_eq!(store.task(task).unwrap().comments.len(), 1);
        assert_eq!(stage(&store, task), Some(StageId::NEEDS_INPUT));
        assert!(store.withdraw_comment(asked.id).is_err());
        assert_eq!(store.task(task).unwrap().open_questions().len(), 1);
    }

    #[test]
    fn a_reply_to_a_reply_does_not_answer() {
        let (mut store, task) = store_with_task("t");
        let asked = question(&mut store, task, "one?");
        let reply = store
            .add_comment(
                task,
                &NewComment {
                    body_md: "hm".into(),
                    reply_to: Some(asked.id),
                    ..NewComment::default()
                },
            )
            .unwrap();
        answer(&mut store, task, reply.id);
        assert_eq!(store.task(task).unwrap().open_questions().len(), 0);
        // A reply can itself be a question.
        let nested = store
            .add_comment(
                task,
                &NewComment {
                    body_md: "and?".into(),
                    kind: CommentKind::Question,
                    reply_to: Some(reply.id),
                    ..NewComment::default()
                },
            )
            .unwrap();
        assert_eq!(store.task(task).unwrap().open_questions().len(), 1);
        assert_eq!(nested.reply_to, Some(reply.id));
    }

    #[test]
    fn deleting_the_only_answer_reopens_the_question() {
        let (mut store, task) = store_with_factory("t");
        let asked = question(&mut store, task, "one?");
        answer(&mut store, task, asked.id);
        set_stage(&mut store, task, Some(StageId::IN_PROGRESS)).unwrap();
        let answer_id = store.task(task).unwrap().comments[1].id;
        store.delete_comment(answer_id).unwrap();
        assert_eq!(stage(&store, task), Some(StageId::NEEDS_INPUT));
    }

    #[test]
    fn a_question_marks_the_entry_into_needs_input_and_another_does_not_renew_it() {
        let (mut store, task) = store_with_task("t");
        let asked = question(&mut store, task, "one?");
        let held = store.task(task).unwrap();
        assert_eq!(held.stage_entered_at, Some(held.updated_at));
        question(&mut store, task, "two?");
        assert_eq!(
            store.task(task).unwrap().stage_entered_at,
            held.stage_entered_at
        );

        // Deleting the answer of a task that went elsewhere brings it back, with a new mark;
        // reopening a task with questions does too.
        answer(&mut store, task, asked.id);
        set_stage(&mut store, task, Some(StageId::NEEDS_INPUT)).unwrap();
        set_stage(&mut store, task, None).unwrap();
        assert_eq!(store.task(task).unwrap().stage_entered_at, None);
        store.complete_task(task).unwrap();
        let reopened = store.uncomplete_task(task).unwrap();
        assert_eq!(reopened.stage, Some(StageId::NEEDS_INPUT));
        assert!(reopened.stage_entered_at > held.stage_entered_at);
    }

    #[test]
    fn deleting_a_question_keeps_the_stage_and_unlinks_its_answers() {
        let (mut store, task) = store_with_task("t");
        let asked = question(&mut store, task, "one?");
        answer(&mut store, task, asked.id);
        store.delete_comment(asked.id).unwrap();
        let after = store.task(task).unwrap();
        assert_eq!(after.stage, Some(StageId::OPEN));
        assert_eq!(after.comments.len(), 1);
        assert_eq!(after.comments[0].reply_to, None);
        set_stage(&mut store, task, None).unwrap();
    }

    #[test]
    fn completing_is_allowed_and_reopening_goes_back_to_needs_input_if_questions_remain() {
        let (mut store, task) = store_with_task("t");
        question(&mut store, task, "one?");
        let done = store.complete_task(task).unwrap();
        assert_eq!(done.stage, None);
        assert_eq!(done.completed_from, Some(StageId::NEEDS_INPUT));
        let reopened = store.uncomplete_task(task).unwrap();
        assert_eq!(reopened.stage, Some(StageId::NEEDS_INPUT));

        let (mut store, task) = store_with_task("t");
        let asked = question(&mut store, task, "one?");
        answer(&mut store, task, asked.id);
        store.complete_task(task).unwrap();
        assert_eq!(store.uncomplete_task(task).unwrap().stage, None);
    }

    #[test]
    fn a_question_on_a_completed_task_is_refused() {
        let (mut store, task) = store_with_task("t");
        store.complete_task(task).unwrap();
        let err = store
            .add_comment(
                task,
                &NewComment {
                    body_md: "q".into(),
                    options: vec!["a".into()],
                    ..NewComment::default()
                },
            )
            .unwrap_err();
        assert_eq!(reason(&err), Some(&Rejection::QuestionOnCompletedTask));
        // A note is fine.
        store.add_note(task, "", "n").unwrap();
    }

    #[test]
    fn a_reply_must_be_on_the_same_task() {
        let (mut store, task) = store_with_task("t");
        let project_id = store.task(task).unwrap().project_id;
        let other = store
            .add_task(&crate::model::NewTask {
                project_id,
                title: "other".into(),
                ..Default::default()
            })
            .unwrap()
            .id;
        let elsewhere = store.add_note(other, "", "there").unwrap();
        let err = store
            .add_comment(
                task,
                &NewComment {
                    body_md: "r".into(),
                    reply_to: Some(elsewhere.id),
                    ..NewComment::default()
                },
            )
            .unwrap_err();
        assert_eq!(reason(&err), Some(&Rejection::ReplyInOtherTask));
        let err = store
            .add_comment(
                task,
                &NewComment {
                    body_md: "r".into(),
                    reply_to: Some(crate::model::CommentId::now_v7()),
                    ..NewComment::default()
                },
            )
            .unwrap_err();
        assert!(matches!(err, Error::NotFound { .. }), "{err}");
    }

    fn with_options(options: &[&str]) -> NewComment {
        NewComment {
            body_md: "q".into(),
            options: options.iter().map(ToString::to_string).collect(),
            ..NewComment::default()
        }
    }

    #[test]
    fn options_make_a_question_and_follow_their_rules() {
        let (mut store, task) = store_with_task("t");
        let asked = store
            .add_comment(task, &with_options(&["  yes ", "no"]))
            .unwrap();
        assert_eq!(asked.kind, CommentKind::Question);
        assert_eq!(asked.options, ["yes", "no"]);
        assert_eq!(store.task(task).unwrap().comments[0], asked);

        let long = "x".repeat(101);
        let ten: Vec<String> = (0..10).map(|n| n.to_string()).collect();
        let ten: Vec<&str> = ten.iter().map(String::as_str).collect();
        let cases: [(&[&str], Rejection); 4] = [
            (&ten, Rejection::TooManyOptions { count: 10 }),
            (&["a", " "], Rejection::OptionEmpty),
            (&[&long], Rejection::OptionTooLong { chars: 101 }),
            (
                &["a", "b", " a"],
                Rejection::OptionRepeated { option: "a".into() },
            ),
        ];
        for (options, expected) in cases {
            let err = store.add_comment(task, &with_options(options)).unwrap_err();
            assert_eq!(reason(&err), Some(&expected), "{err}");
        }
        let err = store
            .add_comment(task, &with_options(&["two\nlines"]))
            .unwrap_err();
        assert!(matches!(err, Error::Invalid(_)), "{err}");
        let nine: Vec<&str> = ten[..9].to_vec();
        store.add_comment(task, &with_options(&nine)).unwrap();
    }

    #[test]
    fn an_unknown_kind_is_refused_on_write_and_reads_as_unknown() {
        let (mut store, task) = store_with_task("t");
        let err = store
            .add_comment(
                task,
                &NewComment {
                    body_md: "x".into(),
                    kind: CommentKind::Unknown,
                    ..NewComment::default()
                },
            )
            .unwrap_err();
        assert!(matches!(err, Error::Invalid(_)), "{err}");
        let note = store.add_note(task, "", "n").unwrap();
        store
            .conn
            .execute("UPDATE comments SET kind = 'poll'", [])
            .unwrap();
        assert_eq!(
            store.find_comment(&note.short_id()).unwrap().kind,
            CommentKind::Unknown
        );
    }

    #[test]
    fn withdrawing_closes_a_question_once_and_only_a_question() {
        let (mut store, task) = store_with_task("t");
        let note = store.add_note(task, "", "n").unwrap();
        let err = store.withdraw_comment(note.id).unwrap_err();
        assert_eq!(reason(&err), Some(&Rejection::NotAQuestion));

        let asked = question(&mut store, task, "one?");
        let stamp = store.task(task).unwrap().updated_at;
        let first = store.withdraw_comment(asked.id).unwrap();
        assert!(first.withdrawn_at.is_some());
        assert_eq!(store.find_comment(&asked.short_id()).unwrap(), first);
        assert_eq!(store.withdraw_comment(asked.id).unwrap(), first);
        // The last open question closed: the task goes to open, once.
        let released = store.task(task).unwrap();
        assert_eq!(released.stage, Some(StageId::OPEN));
        assert!(released.updated_at > stamp);

        // An answered question is returned as it is.
        let other = question(&mut store, task, "two?");
        answer(&mut store, task, other.id);
        assert_eq!(store.withdraw_comment(other.id).unwrap().withdrawn_at, None);
    }
}
