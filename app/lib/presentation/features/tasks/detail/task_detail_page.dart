import 'package:auto_route/auto_route.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/tasks/detail/labels_section.dart';
import 'package:nudo/presentation/features/tasks/detail/notes_section.dart';
import 'package:nudo/presentation/features/tasks/detail/subtasks_section.dart';
import 'package:nudo/presentation/features/tasks/detail/task_detail_controller.dart';
import 'package:nudo/presentation/features/tasks/detail/title_field.dart';
import 'package:nudo/presentation/features/tasks/due/due_section.dart';
import 'package:nudo/presentation/l10n/error_message.dart';
import 'package:nudo_api/nudo_api.dart';

/// One task, in full. Each section is a widget of its own that takes the task and saves
/// what it edits through [TaskDetailController]; a new section is one more entry in the list
/// below. If the task disappears (another session deleted it) the page closes with a notice.
@RoutePage()
class TaskDetailPage extends ConsumerWidget {
  const TaskDetailPage({super.key, @PathParam('taskId') required this.taskId});

  final String taskId;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final id = TaskId(taskId);
    final provider = taskDetailControllerProvider(id);
    final task = ref.watch(provider);

    ref.listen(provider, (previous, next) {
      if (next.hasError && !next.isLoading && isTaskGone(next.error!)) {
        final messenger = ScaffoldMessenger.of(context);
        final text = context.t.tasks.gone;
        context.maybePop();
        messenger
          ..hideCurrentSnackBar()
          ..showSnackBar(SnackBar(content: Text(text)));
      }
    });

    final Widget body;
    final value = task.value;
    if (value != null) {
      body = ListView(
        padding: const EdgeInsets.only(bottom: 32),
        // Dragging the list drops the keyboard, which saves the field that had the focus.
        keyboardDismissBehavior: ScrollViewKeyboardDismissBehavior.onDrag,
        children: [
          TitleField(task: value),
          DueSection(task: value),
          NotesSection(task: value),
          LabelsSection(task: value),
          SubtasksSection(task: value),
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
      // Leaving the page saves the field being edited: dropping the focus does it.
      onPopInvokedWithResult: (didPop, result) => FocusManager.instance.primaryFocus?.unfocus(),
      child: Scaffold(
        appBar: AppBar(),
        body: SafeArea(child: body),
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
