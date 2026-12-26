import 'package:auto_route/auto_route.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/providers/tasks_snapshot.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/navigation/app_router.dart';
import 'package:nudo_api/nudo_api.dart';

/// "Subtask of …" above the title of a subtask, which opens its parent. Nothing while the
/// parent is not loaded, as in the TUI.
class ParentLine extends ConsumerWidget {
  const ParentLine({super.key, required this.task});

  final Task task;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final id = task.parentId;
    if (id == null) return const SizedBox.shrink();
    final title = ref.watch(
      tasksSnapshotProvider.select(
        (snapshot) => snapshot.value?.tasks.where((other) => other.id == id).firstOrNull?.title,
      ),
    );
    if (title == null) return const SizedBox.shrink();
    final theme = Theme.of(context);
    return Semantics(
      link: true,
      child: InkWell(
        key: const Key('task-parent'),
        onTap: () => context.router.push(TaskDetailRoute(taskId: id.value)),
        child: Padding(
          padding: const EdgeInsets.fromLTRB(20, 8, 20, 8),
          child: Text(
            context.t.tasks.subtaskOf(title: title),
            maxLines: 2,
            overflow: TextOverflow.ellipsis,
            style: theme.textTheme.bodySmall?.copyWith(color: theme.colorScheme.onSurfaceVariant),
          ),
        ),
      ),
    );
  }
}
