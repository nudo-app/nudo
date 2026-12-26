import 'package:flutter/foundation.dart';
import 'package:nudo_api/nudo_api.dart';

/// How many levels of subtasks are drawn under a row of a list, and under each direct
/// subtask in the detail. What is deeper is only counted, on the rows of the last level.
const _subtaskLevels = 2;

/// The stage of a task that waits for an answer.
const _needsInputStage = 'needs-input';

/// The open tasks under a row of the last level, which have no row of their own.
@immutable
class HiddenBelow {
  const HiddenBelow({required this.open, required this.overdue, required this.waiting});

  final int open;

  /// Whether one of them is overdue.
  final bool overdue;

  /// Whether one of them waits for an answer.
  final bool waiting;

  @override
  bool operator ==(Object other) =>
      other is HiddenBelow &&
      other.open == open &&
      other.overdue == overdue &&
      other.waiting == waiting;

  @override
  int get hashCode => Object.hash(open, overdue, waiting);

  @override
  String toString() => 'HiddenBelow(open: $open, overdue: $overdue, waiting: $waiting)';
}

/// A subtask drawn under a task, as a line of its tree.
@immutable
class SubtaskRow {
  const SubtaskRow(this.task, {required this.rails, this.below});

  final Task task;

  /// One flag per level, from the task's trunk down to this subtask's branch: whether the
  /// trunk of that level goes on below this line. The last one is false on a last child.
  final List<bool> rails;

  /// Only on a line of the last level with open tasks under it.
  final HiddenBelow? below;

  /// 1 for a direct subtask.
  int get depth => rails.length;
}

/// A task with the subtasks drawn under it, in tree order.
@immutable
class TaskRow {
  const TaskRow(this.task, [this.subtasks = const [], this.parent]);

  final Task task;
  final List<SubtaskRow> subtasks;

  /// The direct parent of [task], to be named on its row: only a row of a list whose task
  /// hangs from a loaded one, which is therefore not drawn over it.
  final Task? parent;
}

/// The subtasks of each parent among [tasks] (in the server order), in the TUI's order
/// ([inSubtaskOrder]).
Map<TaskId, List<Task>> childrenByParent(Iterable<Task> tasks) {
  final children = <TaskId, List<Task>>{};
  for (final task in tasks) {
    final parent = task.parentId;
    if (parent != null) (children[parent] ??= []).add(task);
  }
  return children.map((parent, tasks) => MapEntry(parent, inSubtaskOrder(tasks)));
}

/// [subtasks] (in the server order) in the TUI's order: the open ones in the server order,
/// then the completed ones, the most recent first. `List.sort` is not stable, so the index
/// breaks every tie.
List<Task> inSubtaskOrder(List<Task> subtasks) => [
  for (final (_, task) in subtasks.indexed.toList()..sort(_subtaskOrder)) task,
];

int _subtaskOrder((int, Task) a, (int, Task) b) {
  final x = a.$2.completedAt;
  final y = b.$2.completedAt;
  final byCompletion = switch ((x, y)) {
    (null, null) => 0,
    (null, _) => -1,
    (_, null) => 1,
    (final p?, final q?) => q.compareTo(p),
  };
  return byCompletion != 0 ? byCompletion : a.$1.compareTo(b.$1);
}

/// The row of [task], with what [children] has under it. [today] decides what of the hidden
/// tasks is overdue. [parent] is [TaskRow.parent].
TaskRow taskRow(Task task, Map<TaskId, List<Task>> children, LocalDate today, {Task? parent}) {
  final seen = {task.id};
  final lines = <SubtaskRow>[];

  /// The children of [parent] that are not already in the tree, so that a cycle ends.
  List<Task> childrenOf(Task parent) => [
    for (final child in children[parent.id] ?? const <Task>[])
      if (seen.add(child.id)) child,
  ];

  HiddenBelow? below(Task parent) {
    var open = 0;
    var overdue = false;
    var waiting = false;
    final pending = childrenOf(parent);
    while (pending.isNotEmpty) {
      final hidden = pending.removeLast();
      pending.addAll(childrenOf(hidden));
      if (hidden.completedAt != null) continue;
      open++;
      final due = hidden.dueDate;
      overdue = overdue || (due != null && due.compareTo(today) < 0);
      waiting = waiting || hidden.stage == _needsInputStage;
    }
    return open == 0 ? null : HiddenBelow(open: open, overdue: overdue, waiting: waiting);
  }

  void add(Task parent, List<bool> rails) {
    final subtasks = childrenOf(parent);
    for (final (i, subtask) in subtasks.indexed) {
      final own = [...rails, i < subtasks.length - 1];
      final last = own.length == _subtaskLevels;
      lines.add(SubtaskRow(subtask, rails: own, below: last ? below(subtask) : null));
      if (!last) add(subtask, own);
    }
  }

  add(task, const []);
  return TaskRow(task, lines, parent);
}

/// The subtasks of [row] that are drawn with [folded] tasks: not what hangs from a folded one.
List<SubtaskRow> visibleSubtasks(TaskRow row, Set<TaskId> folded) {
  if (folded.contains(row.task.id)) return const [];
  final lines = <SubtaskRow>[];
  // The depth of the folded line whose subtree is being skipped.
  int? skip;
  for (final line in row.subtasks) {
    if (skip != null && line.depth > skip) continue;
    skip = folded.contains(line.task.id) ? line.depth : null;
    lines.add(line);
  }
  return lines;
}
