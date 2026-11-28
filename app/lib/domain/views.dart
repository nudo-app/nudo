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

/// A task as a row of a list: only top-level tasks are rows, and a task with subtasks says
/// how many of them are still open.
@immutable
class TaskRow {
  const TaskRow(this.task, this.openSubtasks);

  final Task task;
  final int openSubtasks;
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
  final openSubtasks = <TaskId, int>{};
  for (final task in all) {
    final parent = task.parentId;
    if (parent != null && task.completedAt == null) {
      openSubtasks.update(parent, (n) => n + 1, ifAbsent: () => 1);
    }
  }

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
          for (final (_, task) in value..sort(_byDue)) TaskRow(task, openSubtasks[task.id] ?? 0),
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

/// The date, then the time (a task with no time first), then the server order (the index in
/// the reload), as `List.sort` is not stable.
int _byDue((int, Task) a, (int, Task) b) {
  final x = a.$2;
  final y = b.$2;
  final byDate = switch ((x.dueDate, y.dueDate)) {
    (null, null) => 0,
    (null, _) => 1,
    (_, null) => -1,
    (final p?, final q?) => p.compareTo(q),
  };
  if (byDate != 0) return byDate;
  final byTime = switch ((x.dueTime, y.dueTime)) {
    (null, null) => 0,
    (null, _) => -1,
    (_, null) => 1,
    (final p?, final q?) => p.compareTo(q),
  };
  return byTime != 0 ? byTime : a.$1.compareTo(b.$1);
}
