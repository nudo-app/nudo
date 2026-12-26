import 'package:auto_route/auto_route.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/providers/tasks_snapshot.dart';
import 'package:nudo/domain/tasks/pending_writes_provider.dart';
import 'package:nudo/domain/tasks/task_writer.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/tasks/detail/delete_action.dart';
import 'package:nudo/presentation/features/tasks/detail/dependency_sheet.dart';
import 'package:nudo/presentation/features/tasks/detail/save_failure.dart';
import 'package:nudo/presentation/l10n/error_message.dart';
import 'package:nudo/presentation/l10n/project_name.dart';
import 'package:nudo/presentation/navigation/app_router.dart';
import 'package:nudo/presentation/theme/app_theme.dart';
import 'package:nudo/presentation/widgets/round_checkbox.dart';
import 'package:nudo_api/nudo_api.dart';

/// What [task] depends on, with a button that adds one, and the tasks it blocks. Tapping an
/// entry opens that task, loaded or not; its ✕ removes the dependency, with an Undo.
class DependenciesSection extends ConsumerWidget {
  const DependenciesSection({super.key, required this.task});

  final Task task;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final t = context.t;
    final busy = ref.watch(pendingWritesProvider.select((pending) => pending.contains(task.id)));
    return Padding(
      padding: const EdgeInsets.fromLTRB(20, 8, 20, 8),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          _Heading(task.blocked ? t.tasks.waitingFor : t.tasks.dependsOn),
          for (final other in task.dependsOn)
            _Entry(
              key: ValueKey('depends-on-${other.id.value}'), // i18n-ignore: a widget key
              task: task,
              other: other,
              waiting: task.id,
              dependsOn: other.id,
            ),
          TextButton.icon(
            key: const Key('dependency-add'),
            onPressed: busy ? null : () => _add(context, ref),
            icon: const Icon(Icons.add),
            label: Text(t.tasks.addDependency),
          ),
          if (task.blocks.isNotEmpty) ...[
            _Heading(t.tasks.blocks),
            for (final other in task.blocks)
              _Entry(
                key: ValueKey('blocks-${other.id.value}'), // i18n-ignore: a widget key
                task: task,
                other: other,
                waiting: other.id,
                dependsOn: task.id,
              ),
          ],
        ],
      ),
    );
  }

  Future<void> _add(BuildContext context, WidgetRef ref) async {
    // Read before the sheet: its keyboard can scroll this section out of the list.
    final writer = ref.read(taskWriterProvider.notifier);
    final messenger = ScaffoldMessenger.of(context);
    final t = context.t;
    final picked = await showDependencySheet(context, task: task);
    if (picked == null) return;
    try {
      await writer.addDependency(task.id, picked.id);
    } on Object catch (error) {
      showUndoNotice(messenger, errorMessage(t, error));
    }
  }
}

class _Heading extends StatelessWidget {
  const _Heading(this.text);

  final String text;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: 8),
      child: Text(
        text,
        style: theme.textTheme.titleSmall?.copyWith(
          color: theme.colorScheme.onSurfaceVariant,
          fontWeight: FontWeight.w700,
        ),
      ),
    );
  }
}

/// One dependency of the open [task]: [waiting] depends on [dependsOn], and [other] is the
/// one of the two that is not the open task.
class _Entry extends ConsumerWidget {
  const _Entry({
    super.key,
    required this.task,
    required this.other,
    required this.waiting,
    required this.dependsOn,
  });

  final Task task;
  final TaskRef other;
  final TaskId waiting;
  final TaskId dependsOn;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final t = context.t;
    final theme = Theme.of(context);
    final done = other.completedAt != null;
    final busy = ref.watch(pendingWritesProvider.select((pending) => pending.contains(waiting)));
    final project = other.projectId == task.projectId
        ? null
        : ref.watch(
            tasksSnapshotProvider.select((snapshot) => snapshot.value?.project(other.projectId)),
          );
    return Row(
      children: [
        RoundCheckbox(checked: done),
        const SizedBox(width: 14),
        Expanded(
          child: InkWell(
            key: Key('dependency-${other.id.value}'),
            onTap: () => context.router.push(TaskDetailRoute(taskId: other.id.value)),
            child: Padding(
              padding: const EdgeInsets.symmetric(vertical: 8),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    other.title,
                    style: theme.textTheme.bodyMedium?.copyWith(
                      color: done ? NudoColors.of(context).completed : null,
                    ),
                  ),
                  if (project != null)
                    Text(
                      projectName(
                        t,
                        isInbox: project.kind == ProjectKind.inbox,
                        name: project.name,
                      ),
                      style: theme.textTheme.bodySmall?.copyWith(
                        color: done
                            ? NudoColors.of(context).completed
                            : theme.colorScheme.onSurfaceVariant,
                      ),
                    ),
                ],
              ),
            ),
          ),
        ),
        IconButton(
          key: Key('dependency-remove-${other.id.value}'),
          icon: const Icon(Icons.close, size: 18),
          tooltip: t.tasks.removeDependency,
          onPressed: busy ? null : () => _remove(context, ref),
        ),
      ],
    );
  }

  /// Removes the dependency and offers to put it back. The messenger and the writer outlive
  /// this entry, which is gone by the time of the Undo.
  Future<void> _remove(BuildContext context, WidgetRef ref) async {
    final writer = ref.read(taskWriterProvider.notifier);
    final messenger = ScaffoldMessenger.of(context);
    final t = context.t;

    Future<void> undo() async {
      try {
        await writer.addDependency(waiting, dependsOn);
      } on Object catch (error) {
        showUndoNotice(messenger, errorMessage(t, error));
      }
    }

    final removed = await saveOrShow(context, () async {
      await writer.removeDependency(waiting, dependsOn);
      return true;
    });
    if (removed) {
      showUndoNotice(messenger, t.tasks.dependencyRemoved, undoLabel: t.tasks.undo, onUndo: undo);
    }
  }
}
