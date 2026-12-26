import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:nudo/domain/providers/app_startup_provider.dart';
import 'package:nudo/domain/tasks/task_writer.dart';
import 'package:nudo_api/nudo_api.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

part 'comment_drafts.g.dart';

/// Where a comment is being written: on [task], or in reply to its comment [replyTo].
typedef CommentTarget = ({TaskId task, CommentId? replyTo});

/// A comment written but not on the server yet: [text], on its way while [sending], with
/// why the last send of it failed.
class CommentDraft {
  const CommentDraft(this.text, {this.sending = false, this.failure});

  final String text;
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

  /// Keeps [text] for [target], unless its draft is being sent.
  void write(CommentTarget target, String text) {
    final draft = state[target];
    if (draft?.sending ?? false) return;
    if (text.isEmpty) {
      _drop(target);
    } else if (text != draft?.text) {
      _put(target, CommentDraft(text));
    }
  }

  /// Sends the draft of [target] as a comment by [author], and drops it once the server has
  /// it. Returns false if there is nothing to send, or it is already on its way. A failure is
  /// kept in the draft, with the text, and thrown.
  Future<bool> send(CommentTarget target, {required String author}) async {
    final draft = state[target];
    if (draft == null || draft.sending || draft.text.trim().isEmpty) return false;
    final sending = CommentDraft(draft.text, sending: true);
    _put(target, sending);
    try {
      await ref
          .read(taskWriterProvider.notifier)
          .addComment(
            target.task,
            AddComment(author: author, bodyMd: draft.text, replyTo: target.replyTo?.value),
          );
    } on Object catch (error) {
      // Not after the pairing changed meanwhile: the text is of the other server.
      if (identical(state[target], sending)) {
        _put(target, CommentDraft(draft.text, failure: error));
      }
      rethrow;
    }
    if (identical(state[target], sending)) _drop(target);
    return true;
  }

  /// Moves to the comment on the task what was written in reply to a comment that [task] no
  /// longer has: there is no other way back to it.
  void adopt(Task task) {
    final present = {for (final comment in task.comments) comment.id};
    final onTask = (task: task.id, replyTo: null);
    for (final MapEntry(key: target, value: draft) in state.entries.toList()) {
      final replyTo = target.replyTo;
      if (target.task != task.id || replyTo == null || present.contains(replyTo)) continue;
      // Neither a reply on its way nor the comment being sent is touched.
      if (draft.sending || (state[onTask]?.sending ?? false)) continue;
      _drop(target);
      _put(onTask, CommentDraft([?state[onTask]?.text, draft.text].join('\n\n')));
    }
  }

  void _put(CommentTarget target, CommentDraft draft) => state = {...state, target: draft};

  void _drop(CommentTarget target) {
    if (state.containsKey(target)) state = {...state}..remove(target);
  }
}
