import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/tasks/task_writer.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/tasks/labels/label_chip.dart';
import 'package:nudo/presentation/features/tasks/labels/label_sheet.dart';
import 'package:nudo_api/nudo_api.dart';

/// The labels of [task] as chips, and the pencil that opens the selection sheet. Checking or
/// unchecking a label there sends only that label (`add_labels` or `remove_labels`): the
/// task's other labels are never touched, so a change another session made meanwhile stays.
class LabelsSection extends ConsumerWidget {
  const LabelsSection({super.key, required this.task});

  final Task task;

  Future<void> _open(BuildContext context, WidgetRef ref) {
    final writer = ref.read(taskWriterProvider.notifier);
    return showLabelSheet(
      context,
      project: task.projectId,
      selected: [for (final label in task.labels) label.name],
      onChange: (name, checked) => writer.edit(
        task.id,
        checked ? TaskPatch(addLabels: [name]) : TaskPatch(removeLabels: [name]),
      ),
    );
  }

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final t = context.t;
    final theme = Theme.of(context);
    return Padding(
      padding: const EdgeInsets.fromLTRB(20, 8, 12, 8),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              Text(
                t.tasks.labels,
                style: theme.textTheme.titleSmall?.copyWith(
                  color: theme.colorScheme.onSurfaceVariant,
                  fontWeight: FontWeight.w700,
                ),
              ),
              const Spacer(),
              IconButton(
                key: const Key('labels-edit'),
                tooltip: t.tasks.editLabels,
                icon: const Icon(Icons.edit_outlined),
                onPressed: () => _open(context, ref),
              ),
            ],
          ),
          if (task.labels.isEmpty)
            InkWell(
              key: const Key('labels-empty'),
              onTap: () => _open(context, ref),
              child: Padding(
                padding: const EdgeInsets.symmetric(vertical: 8),
                child: Text(
                  t.tasks.noLabels,
                  style: theme.textTheme.bodyLarge?.copyWith(
                    color: theme.colorScheme.onSurfaceVariant,
                  ),
                ),
              ),
            )
          else
            Wrap(
              spacing: 8,
              runSpacing: 8,
              children: [
                for (final label in task.labels) LabelChip(name: label.name, color: label.color),
              ],
            ),
        ],
      ),
    );
  }
}
