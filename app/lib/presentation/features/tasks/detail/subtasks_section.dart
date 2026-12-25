import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/task_tree.dart';
import 'package:nudo/domain/tasks/subtasks_provider.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/l10n/error_message.dart';
import 'package:nudo/presentation/widgets/task_tree.dart';
import 'package:nudo_api/nudo_api.dart';

/// The subtree of [task] as a tree per direct subtask, with a checkbox each; the page's add
/// button adds them. Tapping a row opens that task. With no subtasks there is nothing to
/// show.
class SubtasksSection extends ConsumerWidget {
  const SubtasksSection({super.key, required this.task});

  final Task task;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final t = context.t;
    final theme = Theme.of(context);
    final subtasks = ref.watch(subtasksProvider(task.id));
    final shown = subtasks.value?.rows ?? const <TaskRow>[];
    if (shown.isEmpty && !subtasks.hasError) return const SizedBox.shrink();
    return Padding(
      padding: const EdgeInsets.fromLTRB(20, 8, 20, 8),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Padding(
            padding: const EdgeInsets.symmetric(vertical: 8),
            child: Text(
              t.tasks.subtasks,
              style: theme.textTheme.titleSmall?.copyWith(
                color: theme.colorScheme.onSurfaceVariant,
                fontWeight: FontWeight.w700,
              ),
            ),
          ),
          // A reload keeps the list shown until the new one arrives.
          for (final row in shown)
            Padding(
              key: ValueKey(row.task.id.value),
              padding: const EdgeInsets.symmetric(vertical: 8),
              child: TaskTree(row: row, keyPrefix: 'subtask'), // i18n-ignore: part of a widget key
            ),
          if (subtasks.hasError && !subtasks.hasValue)
            Padding(
              padding: const EdgeInsets.symmetric(vertical: 8),
              child: Row(
                children: [
                  Expanded(
                    child: Text(
                      errorMessage(t, subtasks.error!),
                      style: TextStyle(color: theme.colorScheme.error),
                    ),
                  ),
                  TextButton(
                    key: const Key('subtasks-retry'),
                    onPressed: () => ref.invalidate(subtasksProvider(task.id)),
                    child: Text(t.views.retry),
                  ),
                ],
              ),
            ),
        ],
      ),
    );
  }
}
