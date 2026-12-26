import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/providers/app_startup_provider.dart';
import 'package:nudo/domain/tasks/stage.dart';
import 'package:nudo/domain/tasks/task_writer.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/tasks/detail/task_detail_controller.dart';
import 'package:nudo/presentation/l10n/error_message.dart';
import 'package:nudo/services/error_wire.dart';
import 'package:nudo_api/nudo_api.dart';

/// Deletes [comment] of [task] once the user confirms it: it cannot be undone.
Future<void> confirmCommentDeletion(
  BuildContext context,
  WidgetRef ref,
  Task task,
  Comment comment,
) async {
  // The comment, and its tile with it, may be gone by the time the user answers.
  final writer = ref.read(taskWriterProvider.notifier);
  final messenger = ScaffoldMessenger.of(context);
  final t = context.t;
  // A deletion that ends once this pairing is gone says nothing.
  final startup = ref.read(appStartupProvider.notifier);
  final pairing = ref.read(appStartupProvider).value?.pairing;
  final sure = await showDialog<bool>(
    context: context,
    builder: (context) => _DeleteCommentDialog(task: task, comment: comment),
  );
  if (sure != true) return;
  var notice = t.tasks.commentDeleted;
  try {
    await writer.deleteComment(task.id, comment.id);
  } on Object catch (error) {
    // Deleted elsewhere, or the answer to an earlier try was lost: it is done.
    if (!_isCommentGone(error)) notice = errorMessage(t, error);
  }
  if (!startup.holds(pairing)) return;
  messenger
    ..hideCurrentSnackBar()
    ..showSnackBar(SnackBar(content: Text(notice)));
}

bool _isCommentGone(Object error) =>
    error is NudoApiException &&
    ErrorCode.parse(error.body?.code) == ErrorCode.notFound &&
    error.body?.entity == 'comment'; // i18n-ignore: an entity name of the wire

/// The confirmation, which follows the task: it says when the comment answers a question
/// that would be open again, and when it was changed or deleted elsewhere meanwhile.
class _DeleteCommentDialog extends ConsumerWidget {
  const _DeleteCommentDialog({required this.task, required this.comment});

  /// The task and the comment as they were when the dialog opened.
  final Task task;
  final Comment comment;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final t = context.t;
    final now = ref.watch(taskDetailControllerProvider(task.id)).value ?? task;
    final current = now.comments.where((c) => c.id == comment.id).firstOrNull;
    final without = now.copyWith(
      comments: [
        for (final other in now.comments)
          if (other.id != comment.id) other,
      ],
    );
    final reopens = openQuestions(without).any((q) => !openQuestions(now).contains(q));
    // The server moves neither a completed task nor one that already needs input.
    final moves = now.completedAt == null && now.stage != StageId.needsInput;
    return AlertDialog(
      title: Text(t.tasks.deleteCommentTitle),
      content: Text(
        current == null
            ? t.tasks.deleteCommentGone
            : [
                if (current.bodyMd != comment.bodyMd) t.tasks.deleteCommentChanged,
                if (reopens)
                  moves ? t.tasks.deleteCommentReopens : t.tasks.deleteCommentReopensQuestion,
                t.tasks.deleteCommentBody,
              ].join('\n\n'),
      ),
      actions: [
        TextButton(
          key: const Key('comment-delete-cancel'),
          onPressed: () => Navigator.of(context).pop(false),
          child: Text(current == null ? t.tasks.close : t.tasks.cancel),
        ),
        if (current != null)
          FilledButton(
            key: const Key('comment-delete-confirm'),
            onPressed: () => Navigator.of(context).pop(true),
            child: Text(t.tasks.delete),
          ),
      ],
    );
  }
}
