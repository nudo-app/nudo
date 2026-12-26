import 'package:auto_route/auto_route.dart';
import 'package:flutter/foundation.dart' show listEquals;
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/task_tree.dart';
import 'package:nudo/domain/tasks/pending_writes_provider.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/tasks/complete/complete_action.dart';
import 'package:nudo/presentation/features/tasks/labels/label_chip.dart';
import 'package:nudo/presentation/navigation/app_router.dart';
import 'package:nudo/presentation/theme/app_theme.dart';
import 'package:nudo/presentation/widgets/reorderable_task_rows.dart';
import 'package:nudo/presentation/widgets/round_checkbox.dart';
import 'package:nudo/presentation/widgets/task_marks.dart';
import 'package:nudo_api/nudo_api.dart';

/// A task with its subtasks drawn under it as a tree, each with its own checkbox and
/// opening its own detail.
class TaskTree extends ConsumerWidget {
  const TaskTree({
    super.key,
    required this.row,
    this.keyPrefix = 'task', // i18n-ignore: part of a widget key
    this.meta,
    this.metaColor,
    this.dragHandle,
  });

  final TaskRow row;

  /// What the key of each tappable title starts with, before `-<task id>`.
  final String keyPrefix;

  /// A line under the task's title, such as its date and project, and its colour.
  final String? meta;
  final Color? metaColor;

  /// Wraps the task, without its subtasks, when a long press on it drags the whole tree.
  final DragHandle? dragHandle;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final theme = Theme.of(context);
    final task = row.task;
    final busy = ref.watch(pendingWritesProvider.select((pending) => pending.contains(task.id)));
    final done = task.completedAt != null;
    final head = IntrinsicHeight(
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Column(
            children: [
              SizedBox(height: _checkboxTop(theme)),
              RoundCheckbox(
                checked: done,
                busy: busy,
                onChanged: (_) => toggleTask(context, ref, task),
              ),
              // The trunk of the subtasks' tree starts under the checkbox.
              if (row.subtasks.isNotEmpty) const _Trunk(width: RoundCheckbox.defaultSize),
            ],
          ),
          const SizedBox(width: _titleGap),
          Expanded(
            child: InkWell(
              key: Key('$keyPrefix-${task.id.value}'),
              onTap: () => _open(context, task),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    task.title,
                    style: theme.textTheme.titleMedium?.copyWith(
                      color: done ? NudoColors.of(context).completed : null,
                    ),
                  ),
                  if (meta case final meta?)
                    Text(meta, style: theme.textTheme.bodySmall?.copyWith(color: metaColor)),
                  TaskMarks(task: task),
                  TaskLabels(task: task, dimmed: done),
                  // Room between the task and its first subtask, more under labels.
                  if (row.subtasks.isNotEmpty) SizedBox(height: task.labels.isNotEmpty ? 12 : 6),
                ],
              ),
            ),
          ),
        ],
      ),
    );
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        dragHandle?.call(head) ?? head,
        for (final (i, line) in row.subtasks.indexed)
          _SubtaskLine(
            key: ValueKey(line.task.id.value),
            line: line,
            hasSubtasks: i + 1 < row.subtasks.length && row.subtasks[i + 1].depth > line.depth,
            keyPrefix: keyPrefix,
          ),
      ],
    );
  }
}

void _open(BuildContext context, Task task) =>
    context.router.push(TaskDetailRoute(taskId: task.id.value));

/// How far down a task's checkbox goes to sit centred on the first line of its title.
double _checkboxTop(ThemeData theme) {
  final title = theme.textTheme.titleMedium!;
  return (title.fontSize! * (title.height ?? 1.2) - RoundCheckbox.defaultSize) / 2;
}

/// The space between a task's checkbox and its title, where the subtasks' tree is drawn.
const double _titleGap = 14;

/// How far each level of the tree sits from the one above: the length of a branch.
const double _subtaskIndent = 26;

/// The space above and below each subtask's text.
const double _subtaskPadding = 7;

/// The diameter of a subtask's checkbox.
const double _subtaskCheckbox = 15;

/// The height of a branch: that of the middle of a subtask's first line of text.
const double _branchY = _subtaskPadding + 10;

/// Where the trunk of [level] is drawn: under the centre of the checkbox it starts from.
double _trunkX(int level) =>
    level == 0 ? RoundCheckbox.defaultSize / 2 : level * _subtaskIndent + _subtaskCheckbox / 2;

/// A subtask under its task: a branch of the tree, a smaller checkbox, and its title,
/// smaller and a little darker than the task's. A tap on the title opens the subtask.
class _SubtaskLine extends ConsumerWidget {
  const _SubtaskLine({
    super.key,
    required this.line,
    required this.hasSubtasks,
    required this.keyPrefix,
  });

  final SubtaskRow line;

  /// Whether the next lines hang from this one, so its trunk starts here.
  final bool hasSubtasks;

  final String keyPrefix;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final theme = Theme.of(context);
    final task = line.task;
    final busy = ref.watch(pendingWritesProvider.select((pending) => pending.contains(task.id)));
    final done = task.completedAt != null;
    final colors = NudoColors.of(context);
    final title = Text(
      task.title,
      style: theme.textTheme.bodyMedium?.copyWith(color: done ? colors.completed : colors.subtask),
    );
    return IntrinsicHeight(
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          SizedBox(
            width: line.depth * _subtaskIndent,
            child: CustomPaint(
              painter: _BranchPainter(color: theme.colorScheme.outline, rails: line.rails),
            ),
          ),
          Column(
            children: [
              const SizedBox(height: _branchY - _subtaskCheckbox / 2),
              RoundCheckbox(
                checked: done,
                busy: busy,
                size: _subtaskCheckbox,
                onChanged: (_) => toggleTask(context, ref, task),
              ),
              if (hasSubtasks) const _Trunk(width: _subtaskCheckbox),
            ],
          ),
          const SizedBox(width: 10),
          Expanded(
            child: InkWell(
              key: Key('$keyPrefix-${task.id.value}'),
              onTap: () => _open(context, task),
              child: Padding(
                padding: const EdgeInsets.symmetric(vertical: _subtaskPadding),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    if (line.below case final below?)
                      Row(
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: [
                          Expanded(child: title),
                          const SizedBox(width: 8),
                          _HiddenMarker(below: below),
                        ],
                      )
                    else
                      title,
                    TaskMarks(task: task),
                    TaskLabels(task: task, dimmed: done),
                  ],
                ),
              ),
            ),
          ),
        ],
      ),
    );
  }
}

/// `+n` at the end of a title: the open tasks under it that have no row. Red when one is
/// overdue, else amber when one waits for an answer.
class _HiddenMarker extends StatelessWidget {
  const _HiddenMarker({required this.below});

  final HiddenBelow below;

  @override
  Widget build(BuildContext context) {
    final t = context.t.tasks;
    final theme = Theme.of(context);
    final color = below.overdue
        ? NudoColors.of(context).overdue
        : below.waiting
        ? NudoColors.of(context).warning
        : theme.colorScheme.onSurfaceVariant;
    return Semantics(
      label: [
        t.hiddenBelow(n: below.open),
        if (below.overdue) t.hiddenOverdue,
        if (below.waiting) t.hiddenWaiting,
      ].join(', '),
      child: ExcludeSemantics(
        child: Row(
          mainAxisSize: MainAxisSize.min,
          children: [
            Text('+${below.open}', style: theme.textTheme.bodyMedium?.copyWith(color: color)),
            if (below.waiting) ...[
              const SizedBox(width: 2),
              Icon(Icons.help_outline, size: 14, color: color),
            ],
          ],
        ),
      ),
    );
  }
}

/// The start of a trunk: from under a checkbox down to the end of its task's text.
class _Trunk extends StatelessWidget {
  const _Trunk({required this.width});

  final double width;

  @override
  Widget build(BuildContext context) => Expanded(
    child: CustomPaint(
      size: Size(width, 0),
      painter: _TrunkPainter(color: Theme.of(context).colorScheme.outline),
    ),
  );
}

Paint _treePaint(Color color) => Paint()
  ..color = color
  ..strokeWidth = 1.5;

class _TrunkPainter extends CustomPainter {
  const _TrunkPainter({required this.color});

  final Color color;

  @override
  void paint(Canvas canvas, Size size) {
    final x = size.width / 2;
    canvas.drawLine(Offset(x, 0), Offset(x, size.height), _treePaint(color));
  }

  @override
  bool shouldRepaint(_TrunkPainter old) => old.color != color;
}

/// The part of the tree left of a subtask: the trunks of the levels above that go on, and
/// its branch, a line to it at the height of its first line of text.
class _BranchPainter extends CustomPainter {
  const _BranchPainter({required this.color, required this.rails});

  final Color color;
  final List<bool> rails;

  @override
  void paint(Canvas canvas, Size size) {
    final paint = _treePaint(color);
    for (var level = 0; level < rails.length - 1; level++) {
      if (!rails[level]) continue;
      final x = _trunkX(level);
      canvas.drawLine(Offset(x, 0), Offset(x, size.height), paint);
    }
    final x = _trunkX(rails.length - 1);
    if (!rails.last) {
      // The trunk ends turning into the last branch with a rounded corner.
      const radius = 8.0;
      final path = Path()
        ..moveTo(x, 0)
        ..lineTo(x, _branchY - radius)
        ..arcToPoint(
          Offset(x + radius, _branchY),
          radius: const Radius.circular(radius),
          clockwise: false,
        )
        ..lineTo(size.width, _branchY);
      canvas.drawPath(path, paint..style = PaintingStyle.stroke);
      return;
    }
    canvas
      ..drawLine(Offset(x, 0), Offset(x, size.height), paint)
      ..drawLine(Offset(x, _branchY), Offset(size.width, _branchY), paint);
  }

  @override
  bool shouldRepaint(_BranchPainter old) => old.color != color || !listEquals(old.rails, rails);
}
