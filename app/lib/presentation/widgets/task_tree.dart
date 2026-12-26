import 'dart:async';
import 'dart:math' as math;

import 'package:auto_route/auto_route.dart';
import 'package:flutter/foundation.dart' show listEquals;
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/providers/view_settings_provider.dart';
import 'package:nudo/domain/task_tree.dart';
import 'package:nudo/domain/tasks/pending_writes_provider.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/tasks/complete/complete_action.dart';
import 'package:nudo/presentation/features/tasks/labels/label_chip.dart';
import 'package:nudo/presentation/navigation/app_router.dart';
import 'package:nudo/presentation/theme/app_theme.dart';
import 'package:nudo/presentation/widgets/details_with_parent.dart';
import 'package:nudo/presentation/widgets/highlight.dart';
import 'package:nudo/presentation/widgets/reorderable_task_rows.dart';
import 'package:nudo/presentation/widgets/round_checkbox.dart';
import 'package:nudo/presentation/widgets/selection_scope.dart';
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
    this.folds = false,
    this.highlights = true,
    this.headInset,
  });

  final TaskRow row;

  /// What the key of each tappable title starts with, before `-<task id>`.
  final String keyPrefix;

  /// A line under the task's title, such as its date and project, and its colour.
  final String? meta;
  final Color? metaColor;

  /// Wraps the task, without its subtasks, when a long press on it drags the whole tree.
  final DragHandle? dragHandle;

  /// Whether the subtasks can be folded: in the lists, not in the detail of a task.
  final bool folds;

  /// Whether what changed elsewhere stands out: in the lists, not in the detail of a task.
  final bool highlights;

  /// Room above and below the task, without its subtasks, which opens it too: with it, the
  /// task is at least as high as [NudoDensity.minTapHeight]. A task alone is centred in it;
  /// one with subtasks under it fills it, so that the tree's trunk reaches them.
  final EdgeInsets? headInset;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final theme = Theme.of(context);
    final task = row.task;
    final busy = ref.watch(pendingWritesProvider.select((pending) => pending.contains(task.id)));
    final done = task.completedAt != null;
    final (folded, showIds) = ref.watch(
      viewSettingsControllerProvider.select(
        (settings) => (settings.value?.folded, settings.value?.showIds ?? false),
      ),
    );
    final hidden = folds ? folded ?? const <TaskId>{} : const <TaskId>{};
    final lines = visibleSubtasks(row, hidden);
    final selection = SelectionScope.maybeOf(context);
    final marked = selection?.marked;
    final titleStyle = theme.textTheme.titleMedium!;
    // One for the title and the room around the row.
    void tap() => marked == null ? _open(context, task) : selection!.onToggle(task.id);
    Widget head = IntrinsicHeight(
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Column(
            children: [
              SizedBox(height: _checkboxTop(theme)),
              if (marked == null)
                RoundCheckbox(
                  checked: done,
                  busy: busy,
                  onChanged: (_) => toggleTask(context, ref, task),
                )
              else
                SelectionMark(
                  selected: marked.contains(task.id),
                  size: RoundCheckbox.defaultSize,
                  onTap: () => selection!.onToggle(task.id),
                ),
              // The trunk of the subtasks' tree starts under the checkbox.
              if (lines.isNotEmpty) const _Trunk(width: RoundCheckbox.defaultSize),
            ],
          ),
          const SizedBox(width: _titleGap),
          Expanded(
            child: _Openable(
              tapKey: Key('$keyPrefix-${task.id.value}'),
              onTap: tap,
              selected: marked?.contains(task.id),
              fold: folds && row.subtasks.isNotEmpty
                  ? _FoldButton(
                      task: task,
                      folded: hidden.contains(task.id),
                      lineCentre: titleStyle.fontSize! * (titleStyle.height ?? 1.2) / 2,
                    )
                  : null,
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  _Title(
                    task: task,
                    showId: showIds,
                    style: titleStyle.copyWith(
                      color: done ? NudoColors.of(context).completed : null,
                    ),
                  ),
                  if (row.parent case final parent?)
                    _parentDetails(context, parent)
                  else if (meta case final meta?)
                    Text(meta, style: theme.textTheme.bodySmall?.copyWith(color: metaColor)),
                  TaskMarks(task: task),
                  TaskLabels(task: task, dimmed: done),
                  // Room between the task and its first subtask, more under labels.
                  if (lines.isNotEmpty) SizedBox(height: task.labels.isNotEmpty ? 12 : 6),
                ],
              ),
            ),
          ),
        ],
      ),
    );
    if (headInset case final inset?) {
      head = GestureDetector(
        key: Key('$keyPrefix-area-${task.id.value}'),
        behavior: HitTestBehavior.opaque,
        // The title is what a screen reader taps.
        excludeFromSemantics: true,
        onTap: tap,
        child: ConstrainedBox(
          constraints: BoxConstraints(minHeight: NudoDensity.of(context).minTapHeight),
          child: lines.isNotEmpty
              ? Padding(padding: inset, child: head)
              : Align(
                  alignment: AlignmentDirectional.centerStart,
                  heightFactor: 1,
                  child: Padding(padding: inset, child: head),
                ),
        ),
      );
    }
    head = Highlight(
      id: highlights ? task.id : null,
      // With an inset, the task has its own room above and below.
      bleed: headInset == null ? 4 : 0,
      // The first subtask line starts right under it: the two backgrounds must not overlap.
      bleedBelow: lines.isEmpty ? null : 0,
      child: head,
    );
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        dragHandle?.call(head) ?? head,
        for (final (i, line) in lines.indexed)
          _SubtaskLine(
            key: ValueKey(line.task.id.value),
            line: line,
            hasSubtasks: i + 1 < lines.length && lines[i + 1].depth > line.depth,
            keyPrefix: keyPrefix,
            showId: showIds,
            highlights: highlights,
            // Folded or not, as long as the row has lines under this one.
            fold: folds && _hasChildren(row, line) ? hidden.contains(line.task.id) : null,
          ),
      ],
    );
  }

  /// The details of a row that names [parent], which is never red like a late date.
  Widget _parentDetails(BuildContext context, Task parent) {
    final theme = Theme.of(context);
    final style = theme.textTheme.bodySmall;
    final name = Text(
      context.t.tasks.subtaskOf(title: parent.title),
      maxLines: 1,
      overflow: TextOverflow.ellipsis,
      style: style?.copyWith(color: theme.colorScheme.onSurfaceVariant),
    );
    final details = meta;
    if (details == null) return name;
    return DetailsWithParent(
      key: Key('$keyPrefix-details-${row.task.id.value}'),
      details: Text(details, style: style?.copyWith(color: metaColor)),
      separator: Text('·', style: style?.copyWith(color: metaColor)),
      parent: name,
    );
  }
}

/// Whether [line] has lines of [row] under it, shown or not.
bool _hasChildren(TaskRow row, SubtaskRow line) {
  final next = row.subtasks.indexOf(line) + 1;
  return next < row.subtasks.length && row.subtasks[next].depth > line.depth;
}

/// A title, after the short id of the task when [showId].
class _Title extends StatelessWidget {
  const _Title({required this.task, required this.showId, required this.style});

  final Task task;
  final bool showId;
  final TextStyle? style;

  @override
  Widget build(BuildContext context) {
    if (!showId) return Text(task.title, style: style);
    return Text.rich(
      TextSpan(
        children: [
          TextSpan(
            text: '${task.shortId} ',
            style: TextStyle(
              color: Theme.of(context).colorScheme.onSurfaceVariant,
              fontFeatures: const [FontFeature.tabularFigures()],
            ),
          ),
          TextSpan(text: task.title),
        ],
      ),
      style: style,
    );
  }
}

/// [child], which opens a task when tapped, with [fold] over its end at the first line. The
/// button takes only its own box: below it, a tap still opens the task.
class _Openable extends StatelessWidget {
  const _Openable({
    required this.tapKey,
    required this.onTap,
    required this.selected,
    required this.fold,
    required this.child,
  });

  final Key tapKey;
  final VoidCallback onTap;

  /// Whether the task is marked, to tell a screen reader; `null` outside the selection mode.
  final bool? selected;
  final Widget? fold;
  final Widget child;

  @override
  Widget build(BuildContext context) {
    final button = fold;
    final open = Semantics(
      selected: selected,
      child: InkWell(
        key: tapKey,
        onTap: onTap,
        child: button == null
            ? child
            : Padding(
                padding: const EdgeInsets.only(right: _FoldButton.size),
                child: child,
              ),
      ),
    );
    if (button == null) return open;
    // Neither is positioned, so the row is never lower than the button.
    return Stack(
      fit: StackFit.passthrough,
      children: [
        open,
        Align(alignment: Alignment.topRight, child: button),
      ],
    );
  }
}

/// Folds or unfolds the subtasks of [task], at the end of its first line. It has no tooltip,
/// whose long press would take the one that drags the row.
class _FoldButton extends ConsumerWidget {
  const _FoldButton({required this.task, required this.folded, required this.lineCentre});

  final Task task;
  final bool folded;

  /// How far down the middle of the first line is.
  final double lineCentre;

  /// Its width; its height is [NudoDensity.foldHeight].
  static const double size = 48;
  static const double _icon = 20;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final t = context.t.tasks;
    return Semantics(
      container: true,
      button: true,
      label: folded ? t.unfoldSubtasks : t.foldSubtasks,
      child: InkResponse(
        key: Key('fold-${task.id.value}'),
        radius: size / 2,
        onTap: () =>
            unawaited(ref.read(viewSettingsControllerProvider.notifier).toggleFolded(task.id)),
        child: SizedBox(
          width: size,
          height: NudoDensity.of(context).foldHeight,
          child: Align(
            alignment: Alignment.topRight,
            child: Padding(
              padding: EdgeInsets.only(top: math.max(0, lineCentre - _icon / 2)),
              child: Icon(
                folded ? Icons.expand_more : Icons.expand_less,
                size: _icon,
                color: Theme.of(context).colorScheme.onSurfaceVariant,
              ),
            ),
          ),
        ),
      ),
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
    required this.showId,
    required this.highlights,
    this.fold,
  });

  final SubtaskRow line;

  /// Whether the next lines hang from this one, so its trunk starts here.
  final bool hasSubtasks;

  final String keyPrefix;

  final bool showId;

  final bool highlights;

  /// Whether this line is folded; `null` when it cannot be.
  final bool? fold;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final theme = Theme.of(context);
    final task = line.task;
    final busy = ref.watch(pendingWritesProvider.select((pending) => pending.contains(task.id)));
    final done = task.completedAt != null;
    final colors = NudoColors.of(context);
    final selection = SelectionScope.maybeOf(context);
    final marked = selection?.marked;
    final titleStyle = theme.textTheme.bodyMedium!;
    final title = _Title(
      task: task,
      showId: showId,
      style: titleStyle.copyWith(color: done ? colors.completed : colors.subtask),
    );
    final content = IntrinsicHeight(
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
              if (marked == null)
                RoundCheckbox(
                  checked: done,
                  busy: busy,
                  size: _subtaskCheckbox,
                  onChanged: (_) => toggleTask(context, ref, task),
                )
              else
                SelectionMark(
                  selected: marked.contains(task.id),
                  size: _subtaskCheckbox,
                  onTap: () => selection!.onToggle(task.id),
                ),
              if (hasSubtasks) const _Trunk(width: _subtaskCheckbox),
            ],
          ),
          const SizedBox(width: 10),
          Expanded(
            child: _Openable(
              tapKey: Key('$keyPrefix-${task.id.value}'),
              onTap: () => marked == null ? _open(context, task) : selection!.onToggle(task.id),
              selected: marked?.contains(task.id),
              fold: switch (fold) {
                final folded? => _FoldButton(
                  task: task,
                  folded: folded,
                  lineCentre:
                      _subtaskPadding + titleStyle.fontSize! * (titleStyle.height ?? 1.2) / 2,
                ),
                null => null,
              },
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
    return Highlight(id: highlights ? task.id : null, child: content);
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
