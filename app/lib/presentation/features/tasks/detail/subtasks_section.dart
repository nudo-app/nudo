import 'package:auto_route/auto_route.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/tasks/pending_writes_provider.dart';
import 'package:nudo/domain/tasks/subtasks_provider.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/tasks/complete/complete_action.dart';
import 'package:nudo/presentation/features/tasks/labels/label_chip.dart';
import 'package:nudo/presentation/l10n/error_message.dart';
import 'package:nudo/presentation/navigation/app_router.dart';
import 'package:nudo/presentation/theme/app_theme.dart';
import 'package:nudo/presentation/widgets/round_checkbox.dart';
import 'package:nudo_api/nudo_api.dart';

/// The subtasks of [task], with a checkbox each; the page's add button adds them. Only one
/// level of subtasks exists, so the detail of a subtask does not show this section. Tapping
/// a row opens that subtask. With no subtasks there is nothing to show.
class SubtasksSection extends ConsumerWidget {
  const SubtasksSection({super.key, required this.task});

  final Task task;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final t = context.t;
    final theme = Theme.of(context);
    final subtasks = ref.watch(subtasksProvider(task.id));
    final shown = subtasks.value ?? const <Task>[];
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
          for (final subtask in shown) _SubtaskRow(key: ValueKey(subtask.id.value), task: subtask),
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

class _SubtaskRow extends ConsumerWidget {
  const _SubtaskRow({super.key, required this.task});

  final Task task;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final theme = Theme.of(context);
    final busy = ref.watch(pendingWritesProvider.select((pending) => pending.contains(task.id)));
    final done = task.completedAt != null;
    final title = theme.textTheme.titleMedium;
    // The checkbox lines up with the title's first line, however many lines and labels follow.
    final lineHeight = title!.fontSize! * (title.height ?? 1.2);
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: 8),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Padding(
            padding: EdgeInsets.only(top: (lineHeight - RoundCheckbox.defaultSize) / 2),
            child: RoundCheckbox(
              checked: done,
              busy: busy,
              onChanged: (_) => toggleTask(context, ref, task),
            ),
          ),
          const SizedBox(width: 14),
          Expanded(
            child: InkWell(
              key: Key('subtask-${task.id.value}'),
              onTap: () => context.router.push(TaskDetailRoute(taskId: task.id.value)),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(task.title, style: title.copyWith(color: done ? completedColor : null)),
                  TaskLabels(task: task, dimmed: done),
                ],
              ),
            ),
          ),
        ],
      ),
    );
  }
}
