import 'package:flutter/foundation.dart';
import 'package:nudo/domain/tasks_data.dart';
import 'package:nudo_api/nudo_api.dart';

/// The sections a list of tasks is split into, in the order they are shown.
enum SectionKind {
  overdue,
  today,
  upcoming,
  noDate,
  completedToday,
  completedYesterday;

  /// Whether the section holds completed tasks.
  bool get completed => this == completedToday || this == completedYesterday;
}

/// A task as a row of a list: only top-level tasks are rows, each with its subtasks, which
/// the list shows under it in the TUI's order: the open ones in the server order, then the
/// completed ones, the most recent first.
@immutable
class TaskRow {
  const TaskRow(this.task, [this.subtasks = const []]);

  final Task task;
  final List<Task> subtasks;
}

@immutable
class TaskSection {
  const TaskSection(this.kind, this.rows);

  final SectionKind kind;
  final List<TaskRow> rows;
}

/// Today: the open tasks due today or before, as Overdue and Today, then what was completed
/// today and yesterday. [today] is the device's, never the server's.
List<TaskSection> todayView(TasksData data, LocalDate today) => _sections(
  data.tasks,
  today,
  (task) => task.dueDate != null && task.dueDate!.compareTo(today) <= 0,
);

/// A project: its open tasks by date (Overdue, Today, Upcoming, No date), then what was
/// completed today and yesterday.
List<TaskSection> projectView(TasksData data, ProjectId project, LocalDate today) =>
    _sections(data.tasks.where((task) => task.projectId == project), today, (_) => true);

/// Every task of every project, split like a project.
List<TaskSection> allView(TasksData data, LocalDate today) =>
    _sections(data.tasks, today, (_) => true);

/// The counters of Today: every open task due today or before, subtasks included (like the
/// TUI and the server counters of the projects), and how many of them are overdue.
({int open, int overdue}) todayCounts(TasksData data, LocalDate today) {
  var open = 0;
  var overdue = 0;
  for (final task in data.tasks) {
    final due = task.dueDate;
    if (task.completedAt != null || due == null) continue;
    final order = due.compareTo(today);
    if (order > 0) continue;
    open++;
    if (order < 0) overdue++;
  }
  return (open: open, overdue: overdue);
}

List<TaskSection> _sections(
  Iterable<Task> tasks,
  LocalDate today,
  bool Function(Task open) includeOpen,
) {
  final all = tasks.toList();
  final subtasks = <TaskId, List<(int, Task)>>{};
  for (var i = 0; i < all.length; i++) {
    final parent = all[i].parentId;
    if (parent != null) (subtasks[parent] ??= []).add((i, all[i]));
  }
  List<Task> subtasksOf(TaskId id) => [
    for (final (_, task) in (subtasks[id] ?? <(int, Task)>[])..sort(_subtaskOrder)) task,
  ];

  final yesterday = LocalDate.fromDateTime(DateTime(today.year, today.month, today.day - 1));
  final buckets = {for (final kind in SectionKind.values) kind: <(int, Task)>[]};
  for (var i = 0; i < all.length; i++) {
    final task = all[i];
    if (task.parentId != null) continue;
    final kind = task.completedAt == null
        ? (includeOpen(task) ? _openKind(task, today) : null)
        : _completedKind(task, today, yesterday);
    if (kind != null) buckets[kind]!.add((i, task));
  }

  return [
    for (final MapEntry(:key, :value) in buckets.entries)
      if (value.isNotEmpty)
        TaskSection(key, [
          for (final (_, task) in value..sort(_orderOf(key))) TaskRow(task, subtasksOf(task.id)),
        ]),
  ];
}

SectionKind _openKind(Task task, LocalDate today) {
  final due = task.dueDate;
  if (due == null) return SectionKind.noDate;
  final order = due.compareTo(today);
  if (order < 0) return SectionKind.overdue;
  return order == 0 ? SectionKind.today : SectionKind.upcoming;
}

/// A completed task counts by the day it was completed on the device's clock. Older ones
/// are not requested, so there is nothing else to show.
SectionKind? _completedKind(Task task, LocalDate today, LocalDate yesterday) {
  final day = LocalDate.fromDateTime(task.completedAt!.toLocal());
  if (day == today) return SectionKind.completedToday;
  if (day == yesterday) return SectionKind.completedYesterday;
  return null;
}

/// [subtasks] (in the server order) in the TUI's order: the open ones in the server order,
/// then the completed ones, the most recent first.
List<Task> inSubtaskOrder(List<Task> subtasks) => [
  for (final (_, task) in subtasks.indexed.toList()..sort(_subtaskOrder)) task,
];

/// The open subtasks in the server order, then the completed ones, the most recent first.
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

/// The order of the tasks of a section, as the TUI has it. Open tasks keep the server order
/// (the index in the reload, which the reorders set), except that Overdue and Upcoming go by
/// due date, the earliest first, and No date reverses it: the newest task, which the server
/// puts last, comes first. Completed tasks go the most recent first. `List.sort` is not
/// stable, so the index breaks every tie.
int Function((int, Task), (int, Task)) _orderOf(SectionKind kind) => switch (kind) {
  SectionKind.overdue || SectionKind.upcoming => (a, b) {
    final byDate = a.$2.dueDate!.compareTo(b.$2.dueDate!);
    return byDate != 0 ? byDate : a.$1.compareTo(b.$1);
  },
  SectionKind.today => (a, b) => a.$1.compareTo(b.$1),
  SectionKind.noDate => (a, b) => b.$1.compareTo(a.$1),
  SectionKind.completedToday || SectionKind.completedYesterday => (a, b) {
    final byCompletion = b.$2.completedAt!.compareTo(a.$2.completedAt!);
    return byCompletion != 0 ? byCompletion : a.$1.compareTo(b.$1);
  },
};
