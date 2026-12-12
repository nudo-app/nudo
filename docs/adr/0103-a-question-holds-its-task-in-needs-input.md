# 0103. A question holds its task in `needs-input`

- Status: Accepted; amends [0030](0030-task-comments.md), [0041](0041-a-comment-body-can-be-edited.md) and [0072](0072-a-task-has-a-stage.md); amended by [0114](0114-a-task-with-open-questions-can-lose-its-stage.md) and [0136](0136-closing-the-last-open-question-sends-the-task-to-open.md)
- Date: 2026-12-09

## Context

An agent that needs an answer from the user writes a comment and sets the stage `needs-input` ([0072](0072-a-task-has-a-stage.md)) by hand. Nothing ties the two: the comment is not marked as a question, nothing says which comment answers it, and any client can move the task away while the question is still unanswered. The user cannot tell which comments are waiting for them, and a client cannot offer the answers as buttons.

## Decision

**Invariant:** a live task that is not completed and has open questions is in `needs-input`. The store enforces it.

1. **A comment has a `kind`** (`note`, the default, or `question`; an unknown one reads as `unknown` and is never written), **`options`** (the answers a question suggests, a JSON array in the database), **`reply_to`** (a comment of the same task) and **`withdrawn_at`**. They are columns of `comments` (migration V16), and they are missing from an older server's comments, which read as notes.
2. **An open question** has `kind = question`, no `withdrawn_at`, and no comment with `reply_to` equal to its id. Any comment, from any author, that replies directly to it answers it; a reply to a reply does not. The rule lives once, in `Task::open_questions()`, and the store, the CLI and the TUI use it.
3. **Creating a question** moves the task to `needs-input` if it is not there, and changes its `updated_at` like a stage patch. On a completed task it is refused (`invalid`, reason `question_on_completed_task`), because a completed task has no stage ([0099](0099-a-completed-task-keeps-the-stage-it-had.md)).
4. **Changing the stage** of a task with open questions to anything but `needs-input`, `null` included, is refused with `409 open_questions`, whose message names the questions by their short ids. It covers every client, old ones included, which see the text. Answering the last open question sends the task to `open` ([0136](0136-closing-the-last-open-question-sends-the-task-to-open.md)); otherwise leaving stays manual.
5. **Completing** a task with open questions is allowed: it clears the stage as always, and the questions stay open without effect. **Reopening** it puts it back in `needs-input` if open questions remain; otherwise it has no stage, as before.
6. **Deleting a comment.** Deleting the answer of a question reopens it, and the task goes back to `needs-input` unless it is completed. Deleting a question removes it, leaves the stage alone, and its answers keep their text with `reply_to` null (`ON DELETE SET NULL`).
7. **Editing** still changes only the body ([0041](0041-a-comment-body-can-be-edited.md)). `kind` and `options` do not change after creation: to drop options, withdraw the question and ask another.
8. **Withdrawing.** `POST /comments/{comment}/withdraw` sets `withdrawn_at` and answers the comment; it announces the task as `task_updated`. A comment that is not a question is refused (`not_a_question`). A question already closed, answered or withdrawn, is returned as it is and nothing is written. It is not undone.
9. **`reply_to`** is given in `POST /tasks/{task}/comments` by id or fragment and must name a comment of the same task (`reply_in_other_task`). A withdrawn or answered question can be replied to, and a reply can be a question itself.
10. **Options** make a comment a question whatever its `kind` says. There are 1 to 9, each trimmed, not empty, on one line, at most 100 characters and none repeated (`too_many_options`, `option_empty`, `option_too_long`, `option_repeated`).
11. **API level 11** (`API_VERSION_QUESTIONS`).

## Consequences

- `Store::add_comment` takes a `NewComment`; `add_note` keeps the old shape for the common case.
- `delete_comment`, `uncomplete_task` and `add_comment` run in one transaction with the stage move.
- A client that has not learned the new fields still shows questions as plain comments, and sees `open_questions` as an error text when it moves the task.
- The CLI and the TUI show and answer questions in their own changes; the Flutter app does not draw comments yet.

## Alternatives considered

- **A derived `open_questions` in the wire `Task`.** It would grow every task on the wire for something computed from `comments`.
- **Moving the task out of `needs-input` when the last question is answered.** The stage before is not kept, and leaving is the user's decision. Later adopted, towards `open` ([0136](0136-closing-the-last-open-question-sends-the-task-to-open.md)).
- **Refusing to complete a task with open questions.** The user decided that completing is allowed.
