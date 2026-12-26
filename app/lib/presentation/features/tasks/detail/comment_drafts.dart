import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:nudo/domain/providers/app_startup_provider.dart';
import 'package:nudo/domain/tasks/task_writer.dart';
import 'package:nudo_api/nudo_api.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

part 'comment_drafts.g.dart';

/// Where a comment is being written: on [task], in reply to its comment [replyTo], or over
/// the text of its comment [edit].
typedef CommentTarget = ({TaskId task, CommentId? replyTo, CommentId? edit});

/// A comment written but not on the server yet: [text], on its way while [sending], with
/// why the last send of it failed.
class CommentDraft {
  const CommentDraft(
    this.text, {
    this.base,
    this.sent = const {},
    this.sending = false,
    this.failure,
  });

  final String text;

  /// The text that an edit started from, to tell a change made elsewhere.
  final String? base;

  /// The texts sent since [base] whose save failed or is on its way: the server may have
  /// applied them, so finding one of them on the comment is not a change made elsewhere.
  final Set<String> sent;
  final bool sending;
  final Object? failure;
}

/// The comments being written, so that what was written outlives the sheet it was written
/// in: a send may fail once the sheet or the page is closed. In memory only, and emptied
/// when the pairing changes.
@Riverpod(keepAlive: true)
class CommentDrafts extends _$CommentDrafts {
  @override
  Map<CommentTarget, CommentDraft> build() {
    ref.watch(appStartupProvider.select((session) => session.value?.pairing));
    return const {};
  }

  /// Keeps [text] for [target], unless its draft is being sent. [current] is the text of
  /// the comment being edited: the same text is nothing to keep, and an emptied one is.
  void write(CommentTarget target, String text, {String? current}) {
    final draft = state[target];
    if (draft?.sending ?? false) return;
    if (target.edit == null ? text.isEmpty : text == current) {
      _drop(target);
    } else if (text != draft?.text) {
      _put(target, CommentDraft(text, base: draft?.base ?? current, sent: draft?.sent ?? const {}));
    }
  }

  /// Sends the draft of [target], as a comment by [author] or as the new text of the comment
  /// it edits, and drops it once the server has it. Returns false if there is nothing to
  /// send, or it is already on its way. A failure is kept in the draft, with the text, and
  /// thrown.
  Future<bool> send(CommentTarget target, {required String author}) async {
    final draft = state[target];
    if (draft == null || draft.sending || draft.text.trim().isEmpty) return false;
    final sent = {...draft.sent, draft.text};
    final sending = CommentDraft(draft.text, base: draft.base, sent: sent, sending: true);
    _put(target, sending);
    try {
      final writer = ref.read(taskWriterProvider.notifier);
      if (target.edit case final comment?) {
        await writer.editComment(target.task, comment, draft.text);
      } else {
        await writer.addComment(
          target.task,
          AddComment(author: author, bodyMd: draft.text, replyTo: target.replyTo?.value),
        );
      }
    } on Object catch (error) {
      // Not after the pairing changed meanwhile: the text is of the other server.
      if (identical(state[target], sending)) {
        _put(target, CommentDraft(draft.text, base: draft.base, sent: sent, failure: error));
      }
      rethrow;
    }
    if (identical(state[target], sending)) _drop(target);
    return true;
  }

  /// Moves to the comment on the task what was written in reply to, or over, a comment that
  /// [task] no longer has: there is no other way back to it.
  void adopt(Task task) {
    final present = {for (final comment in task.comments) comment.id};
    final onTask = (task: task.id, replyTo: null, edit: null);
    for (final MapEntry(key: target, value: draft) in state.entries.toList()) {
      final comment = target.edit ?? target.replyTo;
      if (target.task != task.id || comment == null || present.contains(comment)) continue;
      // Neither a text on its way nor the comment being sent is touched.
      if (draft.sending || (state[onTask]?.sending ?? false)) continue;
      _drop(target);
      if (draft.text.isEmpty) continue;
      _put(onTask, CommentDraft([?state[onTask]?.text, draft.text].join('\n\n')));
    }
  }

  void _put(CommentTarget target, CommentDraft draft) => state = {...state, target: draft};

  void _drop(CommentTarget target) {
    if (state.containsKey(target)) state = {...state}..remove(target);
  }
}
