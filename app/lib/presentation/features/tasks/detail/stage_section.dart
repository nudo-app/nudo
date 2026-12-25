import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/providers/tasks_snapshot.dart';
import 'package:nudo/domain/tasks/pending_writes_provider.dart';
import 'package:nudo/domain/tasks/stage.dart';
import 'package:nudo/domain/tasks/task_writer.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/tasks/detail/save_failure.dart';
import 'package:nudo/presentation/l10n/stage_name.dart';
import 'package:nudo_api/nudo_api.dart';

/// The stage of [task] and the button that hands it over to the agents or takes it back. It
/// shows when the task has a stage or its project has a factory.
class StageSection extends ConsumerWidget {
  const StageSection({super.key, required this.task});

  final Task task;

  Future<void> _toggle(BuildContext context, WidgetRef ref, ProjectSummary? project) async {
    final t = context.t;
    final messenger = ScaffoldMessenger.of(context);
    void notify(String text) => messenger
      ..hideCurrentSnackBar()
      ..showSnackBar(SnackBar(content: Text(text)));

    final notices = t.tasks.handover;
    switch (handOver(task)) {
      case HandoverCompleted():
        notify(notices.completed);
      case HandoverInStage(:final stage):
        final name = stageName(t, stage, stageDefOf(project, stage));
        notify(notices.inStage(stage: name));
      case HandoverTo(:final stage, :final openIssue):
        final writer = ref.read(taskWriterProvider.notifier);
        final patch = TaskPatch(stage: stage == null ? const Patch.clear() : Patch.set(stage));
        final saved = await saveOrShow(context, () async {
          await writer.edit(task.id, patch);
          return true;
        });
        if (!saved) return;
        notify(switch (stage) {
          null => notices.takenBack,
          StageId.needsInput => notices.needsInput,
          _ when openIssue != null => notices.openWithIssue(issue: openIssue),
          _ => notices.open,
        });
    }
  }

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final project = ref.watch(
      tasksSnapshotProvider.select((snapshot) => snapshot.value?.project(task.projectId)),
    );
    final stage = task.stage;
    if (stage == null && !hasFactory(project)) return const SizedBox.shrink();
    final busy = ref.watch(pendingWritesProvider.select((pending) => pending.contains(task.id)));
    final t = context.t;
    final theme = Theme.of(context);
    final withAgents = stage == StageId.open || stage == StageId.needsInput;
    final def = stage == null ? null : stageDefOf(project, stage);
    return Padding(
      padding: const EdgeInsets.fromLTRB(20, 0, 20, 8),
      child: Wrap(
        spacing: 12,
        runSpacing: 4,
        crossAxisAlignment: WrapCrossAlignment.center,
        children: [
          // Like the marks of a list, a completed task shows no stage.
          if (stage != null && stage != StageId.unknown && task.completedAt == null)
            Text(
              stageName(t, stage, def),
              key: const Key('task-stage'),
              style: theme.textTheme.labelLarge?.copyWith(
                color: stageColor(def, theme.colorScheme),
              ),
            ),
          OutlinedButton(
            key: const Key('task-hand-over'),
            onPressed: busy ? null : () => _toggle(context, ref, project),
            child: Text(
              withAgents && task.completedAt == null ? t.tasks.takeBack : t.tasks.handOver,
            ),
          ),
        ],
      ),
    );
  }
}
