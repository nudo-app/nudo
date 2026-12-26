import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/providers/tasks_snapshot.dart';
import 'package:nudo/domain/tasks/move_targets.dart';
import 'package:nudo/domain/tasks/subtasks_provider.dart';
import 'package:nudo/domain/tasks/task_writer.dart';
import 'package:nudo/domain/tasks_data.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/tasks/detail/delete_action.dart';
import 'package:nudo/presentation/features/tasks/move/move_sheet.dart';
import 'package:nudo/presentation/l10n/error_message.dart';
import 'package:nudo/presentation/l10n/project_name.dart';
import 'package:nudo_api/nudo_api.dart';

/// Asks where [task] goes, moves it there and says so, or says why it could not. With nowhere
/// to go it only says that. A failure is never taken as [task] being gone: a `not_found` may
/// be about the destination.
Future<void> moveTask(BuildContext context, WidgetRef ref, Task task) async {
  // Saves the field being edited, and keeps the keyboard from coming back after the sheet.
  FocusManager.instance.primaryFocus?.unfocus();
  final writer = ref.read(taskWriterProvider.notifier);
  final messenger = ScaffoldMessenger.of(context);
  final t = context.t;
  // The page keeps it loaded; it has what is under old completed tasks, which the reload lacks.
  final below = ref.read(subtasksProvider(task.id)).value?.ids ?? const <TaskId>{};
  List<MoveTarget> targets(TasksData data) {
    // As the last reload has it, which may be under another parent by now.
    var current = task;
    for (final other in data.tasks) {
      if (other.id == task.id) current = other;
    }
    return moveTargets(data, current, below: below);
  }

  final data = ref.read(tasksSnapshotProvider).value;
  if (data != null && targets(data).isEmpty) {
    showUndoNotice(messenger, t.tasks.nowhereToMove);
    return;
  }
  final target = await showMoveSheet(context, targets: targets);
  if (target == null) return;
  try {
    await writer.edit(task.id, target.patch);
  } on Object catch (error) {
    showUndoNotice(messenger, errorMessage(t, error));
    return;
  }
  showUndoNotice(messenger, switch (target) {
    TopLevel() => t.tasks.movedToTopLevel,
    Under(task: final parent) => t.tasks.movedUnder(parent: parent.title),
    ToProject(:final project) => t.tasks.movedToProject(
      project: projectName(t, isInbox: project.kind == ProjectKind.inbox, name: project.name),
    ),
  });
}
