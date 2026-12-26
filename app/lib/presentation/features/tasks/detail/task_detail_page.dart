import 'dart:async';

import 'package:auto_route/auto_route.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/tasks/subtasks_provider.dart';
import 'package:nudo/domain/tasks/pending_writes_provider.dart';
import 'package:nudo/domain/tasks/task_writer.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/tasks/quick_add/quick_add_field.dart';
import 'package:nudo/presentation/widgets/add_button.dart';
import 'package:nudo/presentation/features/tasks/detail/comments_section.dart';
import 'package:nudo/presentation/features/tasks/detail/delete_action.dart';
import 'package:nudo/presentation/features/tasks/detail/dependencies_section.dart';
import 'package:nudo/presentation/features/tasks/detail/labels_section.dart';
import 'package:nudo/presentation/features/tasks/detail/links_section.dart';
import 'package:nudo/presentation/features/tasks/detail/notes_drafts.dart';
import 'package:nudo/presentation/features/tasks/detail/notes_section.dart';
import 'package:nudo/presentation/features/tasks/detail/parent_line.dart';
import 'package:nudo/presentation/features/tasks/detail/stage_section.dart';
import 'package:nudo/presentation/features/tasks/detail/subtasks_section.dart';
import 'package:nudo/presentation/features/tasks/detail/task_detail_controller.dart';
import 'package:nudo/presentation/features/tasks/detail/title_drafts.dart';
import 'package:nudo/presentation/features/tasks/detail/title_field.dart';
import 'package:nudo/presentation/features/tasks/due/due_section.dart';
import 'package:nudo/presentation/features/tasks/move/move_action.dart';
import 'package:nudo/presentation/l10n/error_message.dart';
import 'package:nudo/presentation/widgets/undo_notice.dart';
import 'package:nudo_api/nudo_api.dart';

/// One task, in full. Each section is a widget of its own that takes the task and saves
/// what it edits through [TaskDetailController]; a new section is one more entry in the list
/// below. If the task disappears (another session deleted it) the page closes with a notice.
@RoutePage()
class TaskDetailPage extends ConsumerStatefulWidget {
  const TaskDetailPage({super.key, @PathParam('taskId') required this.taskId});

  final String taskId;

  @override
  ConsumerState<TaskDetailPage> createState() => _TaskDetailPageState();
}

class _TaskDetailPageState extends ConsumerState<TaskDetailPage> {
  /// A delete is on its way. The reload that follows it makes the task disappear, which is
  /// not "another session deleted it": the page closes with the deleted notice instead.
  var _deleting = false;

  /// Takes this page off the stack, never another one. When it is in sight, the sheets and
  /// dialogs opened over it go first, and it returns true. When the detail of another task
  /// covers it, it leaves from below and returns false.
  bool _close() {
    final route = ModalRoute.of(context)!;
    // Already on its way out.
    if (!route.isActive) return false;
    final router = context.router;
    // Sheets and dialogs are not pages of the router: under them this is still the last one.
    if (router.stack.last != route.settings) {
      router.removeRoute(context.routeData);
      return false;
    }
    route.navigator!.popUntil((top) => top == route);
    unawaited(context.maybePop());
    return true;
  }

  /// Closes the page of a task that is gone, with a notice unless it was covered.
  void _closeAsGone() {
    final messenger = ScaffoldMessenger.of(context);
    final text = context.t.tasks.gone;
    if (!_close()) return;
    messenger
      ..hideCurrentSnackBar()
      ..showSnackBar(SnackBar(content: Text(text)));
  }

  /// Deletes the task and closes the page, leaving the notice with its Undo on the page that
  /// remains (the messenger belongs to the app, not to this route).
  Future<void> _delete(Task task) async {
    if (_deleting) return;
    final writer = ref.read(taskWriterProvider.notifier);
    final messenger = ScaffoldMessenger.of(context);
    final t = context.t;
    // Read before the delete, which leaves nothing to count.
    final subtasks = ref.read(subtasksProvider(task.id)).value?.total ?? 0;
    final controller = ref.read(taskDetailControllerProvider(TaskId(widget.taskId)).notifier);
    final drafts = ref.read(notesDraftsProvider.notifier);
    final titles = ref.read(titleDraftsProvider.notifier);
    setState(() => _deleting = true);
    controller.deleting = true;
    try {
      await writer.delete(task.id);
      drafts.drop(task.id);
      titles.drop(task.id);
    } on Object catch (error) {
      controller.deleting = false;
      if (!mounted) return;
      setState(() => _deleting = false);
      if (isTaskGone(error)) {
        _closeAsGone();
      } else {
        showUndoNotice(messenger, t, errorMessage(t, error));
      }
      return;
    }
    if (mounted) _close();
    showDeletedNotice(messenger, t, writer, task, subtasks: subtasks);
  }

  @override
  Widget build(BuildContext context) {
    final id = TaskId(widget.taskId);
    final provider = taskDetailControllerProvider(id);
    final task = ref.watch(provider);
    final busy = _deleting || ref.watch(pendingWritesProvider).contains(id);

    // Kept while the page is open, also with its section scrolled out, for the delete.
    ref.listen(subtasksProvider(id), (_, _) {});
    ref.listen(provider, (previous, next) {
      if (!_deleting && next.hasError && !next.isLoading && isTaskGone(next.error!)) {
        _closeAsGone();
      }
    });

    final Widget body;
    final value = task.value;
    if (value != null) {
      // Slivers, so that dragging a subtask near an edge scrolls the whole page.
      body = CustomScrollView(
        // Dragging the list keeps the keyboard: a finger that moves a little while placing the
        // cursor must not end the edit. The field is saved with its done button or on leaving.
        keyboardDismissBehavior: ScrollViewKeyboardDismissBehavior.manual,
        slivers: [
          SliverList.list(
            children: [
              ParentLine(task: value),
              TitleField(task: value, deleting: _deleting),
              LabelsSection(task: value),
              StageSection(task: value),
              DueSection(task: value),
              NotesSection(task: value, deleting: _deleting),
            ],
          ),
          SubtasksSection(task: value),
          SliverList.list(
            children: [
              // A sliver list always builds its first child: an empty one lets the sections
              // below it be dropped while they are far out of sight.
              const SizedBox.shrink(),
              DependenciesSection(task: value),
              LinksSection(task: value),
              CommentsSection(task: value),
              _ShortId(value.shortId),
            ],
          ),
          // Room for the add button, so that it never covers the last comment.
          const SliverToBoxAdapter(child: SizedBox(height: 96)),
        ],
      );
    } else if (task.hasError && !isTaskGone(task.error!)) {
      body = _Failure(
        message: errorMessage(context.t, task.error!),
        onRetry: () => ref.invalidate(provider),
      );
    } else {
      body = const Center(child: CircularProgressIndicator());
    }

    return PopScope(
      // Leaving the page saves the field being edited: dropping the focus does it. Not after a
      // delete: the edit belongs to a task that is gone, and saving it would fail.
      onPopInvokedWithResult: (didPop, result) {
        if (!_deleting) FocusManager.instance.primaryFocus?.unfocus();
      },
      child: Scaffold(
        appBar: AppBar(
          actions: [
            if (value != null)
              IconButton(
                key: const Key('task-move'),
                icon: const Icon(Icons.drive_file_move_outlined),
                tooltip: context.t.tasks.move,
                onPressed: busy ? null : () => moveTask(context, ref, value),
              ),
            if (value != null)
              // Without focus of its own, so that tapping it leaves the focus (and the edit in
              // progress) in the field: the delete drops that edit instead of saving it.
              ExcludeFocus(
                child: IconButton(
                  key: const Key('task-delete'),
                  icon: const Icon(Icons.delete_outline),
                  tooltip: context.t.tasks.delete,
                  onPressed: busy ? null : () => _delete(value),
                ),
              ),
          ],
        ),
        body: SafeArea(child: body),
        floatingActionButtonLocation: FloatingActionButtonLocation.centerFloat,
        floatingActionButton: value == null
            ? null
            : AddButton(
                adder: QuickAddField(project: value.projectId, parent: value.id),
              ),
      ),
    );
  }
}

/// The short id at the end of the detail; a tap copies it.
class _ShortId extends StatelessWidget {
  const _ShortId(this.shortId);

  final String shortId;

  Future<void> _copy(BuildContext context) async {
    final messenger = ScaffoldMessenger.of(context);
    final t = context.t;
    await Clipboard.setData(ClipboardData(text: shortId));
    showUndoNotice(messenger, t, t.tasks.idCopied);
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return Align(
      alignment: AlignmentDirectional.centerStart,
      child: TextButton(
        key: const Key('copy-id'),
        onPressed: () => unawaited(_copy(context)),
        style: TextButton.styleFrom(
          minimumSize: const Size(48, 48),
          padding: const EdgeInsets.symmetric(horizontal: 20),
          foregroundColor: theme.colorScheme.onSurfaceVariant,
          textStyle: theme.textTheme.bodySmall?.copyWith(
            fontFeatures: const [FontFeature.tabularFigures()],
          ),
        ),
        child: Text(context.t.tasks.shortId(id: shortId)),
      ),
    );
  }
}

class _Failure extends StatelessWidget {
  const _Failure({required this.message, required this.onRetry});

  final String message;
  final VoidCallback onRetry;

  @override
  Widget build(BuildContext context) {
    return Center(
      child: Padding(
        padding: const EdgeInsets.all(24),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            Text(message, textAlign: TextAlign.center),
            const SizedBox(height: 16),
            FilledButton(onPressed: onRetry, child: Text(context.t.views.retry)),
          ],
        ),
      ),
    );
  }
}
