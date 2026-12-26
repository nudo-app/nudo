import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/task_tree.dart';
import 'package:nudo/domain/tasks/subtasks_provider.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/l10n/error_message.dart';
import 'package:nudo/presentation/widgets/reorderable_task_rows.dart';
import 'package:nudo/presentation/widgets/task_tree.dart';
import 'package:nudo_api/nudo_api.dart';

/// The subtree of [task] as a tree per direct subtask, with a checkbox each; the page's add
/// button adds them. Tapping a row opens that task, and a long press on an open direct
/// subtask drags it to another place among its siblings. With no subtasks there is nothing to
/// show. It is a sliver.
class SubtasksSection extends ConsumerStatefulWidget {
  const SubtasksSection({super.key, required this.task});

  final Task task;

  @override
  ConsumerState<SubtasksSection> createState() => _SubtasksSectionState();
}

class _SubtasksSectionState extends ConsumerState<SubtasksSection> {
  /// A reorder is being saved. Not disposed: the save may end after the page is gone.
  final _saving = ValueNotifier(false);

  @override
  Widget build(BuildContext context) {
    final t = context.t;
    final theme = Theme.of(context);
    final provider = subtasksProvider(widget.task.id);
    final subtasks = ref.watch(provider);
    final shown = subtasks.value?.rows ?? const <TaskRow>[];
    if (shown.isEmpty && !subtasks.hasError) return const SliverToBoxAdapter();
    Widget item(TaskRow row, [DragHandle? dragHandle]) => Padding(
      key: ValueKey(row.task.id.value),
      padding: const EdgeInsets.symmetric(vertical: 8),
      child: TaskTree(
        row: row,
        keyPrefix: 'subtask', // i18n-ignore: part of a widget key
        dragHandle: dragHandle,
        highlights: false,
      ),
    );
    return SliverPadding(
      padding: const EdgeInsets.fromLTRB(20, 8, 20, 8),
      // A reload keeps the list shown until the new one arrives.
      sliver: SliverMainAxisGroup(
        slivers: [
          SliverToBoxAdapter(
            child: Padding(
              padding: const EdgeInsets.symmetric(vertical: 8),
              child: Text(
                t.tasks.subtasks,
                style: theme.textTheme.titleSmall?.copyWith(
                  color: theme.colorScheme.onSurfaceVariant,
                  fontWeight: FontWeight.w700,
                ),
              ),
            ),
          ),
          // The open ones come first and have an order; the completed ones go by completion.
          ReorderableTaskRows(
            rows: [
              for (final row in shown)
                if (row.task.completedAt == null) row,
            ],
            saving: _saving,
            reload: () => ref.refresh(provider.future),
            itemBuilder: item,
          ),
          SliverList.list(
            children: [
              for (final row in shown)
                if (row.task.completedAt != null) item(row),
            ],
          ),
          if (subtasks.hasError && !subtasks.hasValue)
            SliverToBoxAdapter(
              child: Padding(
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
                      onPressed: () => ref.invalidate(provider),
                      child: Text(t.views.retry),
                    ),
                  ],
                ),
              ),
            ),
        ],
      ),
    );
  }
}
