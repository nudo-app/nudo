import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/tasks/task_writer.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/l10n/error_message.dart';
import 'package:nudo_api/nudo_api.dart';

/// What tapping the checkbox of [task] does: completes it if it is open, reopens it if it is
/// completed. The write waits for the server (the checkbox is disabled meanwhile, through the
/// pending writes); then a notice offers to undo it for 4 seconds, as in the TUI. A failure
/// shows its reason instead. Completing a parent leaves its subtasks as they are.
Future<void> toggleTask(BuildContext context, WidgetRef ref, Task task) async {
  final writer = ref.read(taskWriterProvider.notifier);
  final messenger = ScaffoldMessenger.of(context);
  final t = context.t;
  final previous = task.completedAt;
  final wasDone = previous != null;
  try {
    if (wasDone) {
      await writer.uncomplete(task.id);
    } else {
      await writer.complete(task.id);
    }
  } on Object catch (error) {
    _show(messenger, errorMessage(t, error));
    return;
  }

  // Undoing a completion reopens; undoing a reopening completes again at the time the task
  // had, so that it does not move between the "completed" days.
  Future<void> undo() async {
    try {
      if (wasDone) {
        await writer.complete(task.id, at: previous);
      } else {
        await writer.uncomplete(task.id);
      }
    } on Object catch (error) {
      _show(messenger, errorMessage(t, error));
    }
  }

  _show(
    messenger,
    wasDone ? t.tasks.reopened : t.tasks.completed,
    action: SnackBarAction(label: t.tasks.undo, onPressed: undo),
  );
}

void _show(ScaffoldMessengerState messenger, String text, {SnackBarAction? action}) {
  messenger
    ..hideCurrentSnackBar()
    ..showSnackBar(
      SnackBar(
        content: Text(text),
        action: action,
        duration: const Duration(seconds: 4),
        // A notice with an action would otherwise stay until dismissed.
        persist: false,
      ),
    );
}
