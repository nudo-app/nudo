import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/tasks/task_writer.dart';
import 'package:nudo/domain/tasks/undo.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/widgets/undo_notice.dart';
import 'package:nudo_api/nudo_api.dart';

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
  final text = subtasks == 0 ? t.tasks.deleted : t.tasks.deletedWithSubtasks(n: subtasks);
  showUndoNotice(messenger, t, text, undo: () => writer.undo(UndoDeleted(task.id)));
}
