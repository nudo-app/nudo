import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/tasks/task_writer.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/l10n/error_message.dart';
import 'package:nudo_api/nudo_api.dart';

/// Shows [text] for 4 seconds, with an Undo action when [onUndo] is given. A notice with an
/// action would otherwise stay until dismissed.
void showUndoNotice(
  ScaffoldMessengerState messenger,
  String text, {
  String? undoLabel,
  VoidCallback? onUndo,
}) {
  messenger
    ..hideCurrentSnackBar()
    ..showSnackBar(
      SnackBar(
        content: Text(text),
        action: onUndo == null || undoLabel == null
            ? null
            : SnackBarAction(label: undoLabel, onPressed: onUndo),
        duration: const Duration(seconds: 4),
        persist: false,
      ),
    );
}

/// The notice that follows a deletion of [task]: "Deleted", with the number of [subtasks]
/// that went with it, and an Undo that restores them all by the task's full id. A failure of the restore (the task was purged, or another session did it)
/// shows its reason. [messenger] must outlive the detail page, which is closing.
void showDeletedNotice(
  ScaffoldMessengerState messenger,
  Translations t,
  TaskWriter writer,
  Task task, {
  int subtasks = 0,
}) {
  Future<void> undo() async {
    try {
      await writer.restore(task.id);
    } on Object catch (error) {
      showUndoNotice(messenger, errorMessage(t, error));
    }
  }

  final text = subtasks == 0 ? t.tasks.deleted : t.tasks.deletedWithSubtasks(n: subtasks);
  showUndoNotice(messenger, text, undoLabel: t.tasks.undo, onUndo: undo);
}
