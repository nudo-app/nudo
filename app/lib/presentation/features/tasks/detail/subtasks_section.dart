import 'package:auto_route/auto_route.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/tasks/pending_writes_provider.dart';
import 'package:nudo/domain/tasks/subtasks_provider.dart';
import 'package:nudo/domain/tasks/task_writer.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/tasks/complete/complete_action.dart';
import 'package:nudo/presentation/l10n/error_message.dart';
import 'package:nudo/presentation/navigation/app_router.dart';
import 'package:nudo/presentation/widgets/round_checkbox.dart';
import 'package:nudo_api/nudo_api.dart';

/// The subtasks of [task], with a checkbox each, and a field that adds one. Only one level of
/// subtasks exists: in a subtask the list is that of its siblings (the parent's subtasks) and
/// the field adds another sibling, as in the TUI. Tapping a row opens that subtask.
class SubtasksSection extends ConsumerStatefulWidget {
  const SubtasksSection({super.key, required this.task});

  final Task task;

  @override
  ConsumerState<SubtasksSection> createState() => _SubtasksSectionState();
}

class _SubtasksSectionState extends ConsumerState<SubtasksSection> {
  final _text = TextEditingController();
  final _focus = FocusNode();
  var _sending = false;

  /// The task the new subtask goes under: this one, or its parent if this is a subtask.
  TaskId get _parent => widget.task.parentId ?? widget.task.id;

  @override
  void dispose() {
    _text.dispose();
    _focus.dispose();
    super.dispose();
  }

  Future<void> _submit() async {
    final title = _text.text.trim();
    if (title.isEmpty || _sending) return;
    final task = widget.task;
    final writer = ref.read(taskWriterProvider.notifier);
    final messenger = ScaffoldMessenger.of(context);
    final t = context.t;
    setState(() => _sending = true);
    _text.clear();
    _focus.requestFocus();
    try {
      await writer.add(NewTask(projectId: task.projectId, title: title, parentId: _parent));
    } on Object catch (error) {
      // Text typed meanwhile is never overwritten.
      if (mounted && _text.text.isEmpty) _text.text = title;
      messenger
        ..hideCurrentSnackBar()
        ..showSnackBar(SnackBar(content: Text(errorMessage(t, error))));
    } finally {
      if (mounted) {
        setState(() => _sending = false);
        _focus.requestFocus();
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    final t = context.t;
    final theme = Theme.of(context);
    final subtasks = ref.watch(subtasksProvider(_parent));
    final isSubtask = widget.task.parentId != null;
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
          for (final subtask in subtasks.value ?? const <Task>[])
            _SubtaskRow(
              key: ValueKey(subtask.id.value),
              task: subtask,
              current: subtask.id == widget.task.id,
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
                    onPressed: () => ref.invalidate(subtasksProvider(_parent)),
                    child: Text(t.views.retry),
                  ),
                ],
              ),
            ),
          TextField(
            key: const Key('subtask-add'),
            controller: _text,
            focusNode: _focus,
            textInputAction: TextInputAction.done,
            onEditingComplete: _submit,
            decoration: InputDecoration(
              hintText: isSubtask ? t.tasks.addSibling : t.tasks.addSubtask,
              suffixIcon: IconButton(
                key: const Key('subtask-add-send'),
                tooltip: t.tasks.add,
                icon: const Icon(Icons.add),
                onPressed: _sending ? null : _submit,
              ),
            ),
          ),
        ],
      ),
    );
  }
}

class _SubtaskRow extends ConsumerWidget {
  const _SubtaskRow({super.key, required this.task, required this.current});

  final Task task;

  /// Whether this is the task the page shows: it does not open itself again.
  final bool current;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final theme = Theme.of(context);
    final busy = ref.watch(pendingWritesProvider.select((pending) => pending.contains(task.id)));
    final done = task.completedAt != null;
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: 8),
      child: Row(
        children: [
          RoundCheckbox(
            checked: done,
            busy: busy,
            onChanged: (_) => toggleTask(context, ref, task),
          ),
          const SizedBox(width: 14),
          Expanded(
            child: InkWell(
              key: Key('subtask-${task.id.value}'),
              onTap: current
                  ? null
                  : () => context.router.push(TaskDetailRoute(taskId: task.id.value)),
              child: Text(
                task.title,
                style: theme.textTheme.titleMedium?.copyWith(
                  color: done ? theme.colorScheme.onSurfaceVariant : null,
                  decoration: done ? TextDecoration.lineThrough : null,
                  fontWeight: current ? FontWeight.w700 : null,
                ),
              ),
            ),
          ),
        ],
      ),
    );
  }
}
