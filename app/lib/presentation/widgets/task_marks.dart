import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/providers/tasks_snapshot.dart';
import 'package:nudo/domain/tasks/stage.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/l10n/stage_name.dart';
import 'package:nudo/presentation/theme/app_theme.dart';
import 'package:nudo_api/nudo_api.dart';

/// The marks of a task under its title in a list. Their order is fixed: stage, questions,
/// waiting, links.
class TaskMarks extends ConsumerWidget {
  const TaskMarks({super.key, required this.task});

  final Task task;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final project = ref.watch(
      tasksSnapshotProvider.select((snapshot) => snapshot.value?.project(task.projectId)),
    );
    final marks = <Widget>[
      ?_stage(context, project),
      ?_questions(context),
      ?_waiting(context),
      ?_links(context),
    ];
    if (marks.isEmpty) return const SizedBox.shrink();
    return Padding(
      padding: const EdgeInsets.only(top: 4),
      child: Wrap(spacing: 8, runSpacing: 4, children: marks),
    );
  }

  Widget? _stage(BuildContext context, ProjectSummary? project) {
    final stage = task.stage;
    if (stage == null || stage == StageId.unknown || task.completedAt != null) return null;
    final def = stageDefOf(project, stage);
    return TaskMark(
      text: stageName(context.t, stage, def),
      color: stageColor(def, Theme.of(context).colorScheme),
    );
  }

  Widget? _questions(BuildContext context) {
    if (task.completedAt != null || openQuestions(task).isEmpty) return null;
    return TaskMark(
      icon: Icons.help_outline,
      color: NudoColors.of(context).warning,
      semanticLabel: context.t.tasks.openQuestions,
    );
  }

  /// An open task with an open dependency. A completed one waits for nothing, as in the TUI.
  Widget? _waiting(BuildContext context) {
    if (!task.blocked || task.completedAt != null) return null;
    return TaskMark(
      icon: Icons.pause,
      color: Theme.of(context).colorScheme.onSurfaceVariant,
      semanticLabel: context.t.tasks.waitingMark,
    );
  }

  Widget? _links(BuildContext context) {
    if (task.links.isEmpty) return null;
    return TaskMark(
      icon: Icons.link,
      color: Theme.of(context).colorScheme.onSurfaceVariant,
      semanticLabel: context.t.tasks.linksMark,
    );
  }
}

/// One mark: coloured text and/or an icon, without a box.
class TaskMark extends StatelessWidget {
  const TaskMark({super.key, this.icon, this.text, this.semanticLabel, required this.color});

  /// What a mark with no text means, for a screen reader.
  final String? semanticLabel;

  final IconData? icon;
  final String? text;
  final Color color;

  @override
  Widget build(BuildContext context) {
    return Row(
      mainAxisSize: MainAxisSize.min,
      children: [
        if (icon case final icon?) Icon(icon, size: 14, color: color, semanticLabel: semanticLabel),
        if (icon != null && text != null) const SizedBox(width: 4),
        if (text case final text?)
          Flexible(
            child: Text(
              text,
              style: Theme.of(context).textTheme.labelMedium?.copyWith(color: color),
            ),
          ),
      ],
    );
  }
}
