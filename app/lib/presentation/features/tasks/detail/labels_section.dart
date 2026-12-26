import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/tasks/task_writer.dart';
import 'package:nudo/domain/tasks/undo.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/tasks/labels/label_chip.dart';
import 'package:nudo/presentation/features/tasks/labels/label_sheet.dart';
import 'package:nudo/presentation/widgets/undo_notice.dart';
import 'package:nudo_api/nudo_api.dart';

/// The labels of [task] as chips under its title; a tap on them, or on the empty chip when it
/// has none, opens the selection sheet. Checking or
/// unchecking a label there sends only that label (`add_labels` or `remove_labels`): the
/// task's other labels are never touched, so a change another session made meanwhile stays.
class LabelsSection extends ConsumerWidget {
  const LabelsSection({super.key, required this.task});

  final Task task;

  /// The sheet writes on each tap, so one notice follows its closing, with the net change.
  Future<void> _open(BuildContext context, WidgetRef ref) async {
    final writer = ref.read(taskWriterProvider.notifier);
    final messenger = ScaffoldMessenger.of(context);
    final t = context.t;
    final asked = <String>{};
    var after = task;
    // The sheet can be closed while a write is on its way; it shows the failures itself.
    var writing = Future<void>.value();
    await showLabelSheet(
      context,
      project: task.projectId,
      selected: [for (final label in task.labels) label.name],
      onChange: (name, checked) {
        final write = writer
            .edit(task.id, checked ? TaskPatch(addLabels: [name]) : TaskPatch(removeLabels: [name]))
            .then((saved) {
              after = saved;
              asked.add(name);
            });
        writing = write.onError((_, _) {});
        return write;
      },
    );
    await writing;
    final undo = undoLabels(task, after, asked);
    if (undo == null) return;
    showUndoNotice(messenger, t, t.tasks.labelsChanged, undo: () => writer.undo(undo));
  }

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final t = context.t;
    final theme = Theme.of(context);
    final muted = theme.colorScheme.onSurfaceVariant;
    return Padding(
      padding: const EdgeInsets.fromLTRB(20, 0, 20, 8),
      child: Align(
        alignment: Alignment.centerLeft,
        child: Semantics(
          button: true,
          label: t.tasks.editLabels,
          child: InkWell(
            key: Key(task.labels.isEmpty ? 'labels-empty' : 'labels-edit'),
            borderRadius: BorderRadius.circular(12),
            onTap: () => _open(context, ref),
            child: task.labels.isEmpty
                ? DecoratedBox(
                    decoration: BoxDecoration(
                      border: Border.all(color: theme.colorScheme.outline),
                      borderRadius: BorderRadius.circular(12),
                    ),
                    child: Padding(
                      padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 3),
                      child: Row(
                        mainAxisSize: MainAxisSize.min,
                        children: [
                          Icon(Icons.label_outline, size: 16, color: muted),
                          const SizedBox(width: 6),
                          Text(
                            t.tasks.labels,
                            style: theme.textTheme.labelMedium?.copyWith(color: muted),
                          ),
                        ],
                      ),
                    ),
                  )
                : Wrap(
                    spacing: 8,
                    runSpacing: 8,
                    children: [
                      for (final label in task.labels)
                        LabelChip(name: label.name, color: label.color),
                    ],
                  ),
          ),
        ),
      ),
    );
  }
}
