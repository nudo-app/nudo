import 'package:flutter/foundation.dart';
import 'package:nudo/domain/label_filter.dart';
import 'package:nudo/domain/task_tree.dart';
import 'package:nudo/domain/tasks_data.dart';
import 'package:nudo/domain/view_settings.dart';
import 'package:nudo_api/nudo_api.dart';

/// The sections by state and date, in the order they are shown.
enum SectionKind {
  overdue,
  today,
  upcoming,
  noDate,
  completedToday,
  completedYesterday,

  /// What was completed before yesterday, only with [CompletedFilter.all].
  completedOlder;

  /// Whether the section holds completed tasks.
  bool get completed =>
      this == completedToday || this == completedYesterday || this == completedOlder;
}

/// What a section of a list holds: what tells it apart from the others of its view.
@immutable
sealed class SectionKey {
  const SectionKey();

  /// A stable name, unique among the sections of a view.
  String get name;

  /// Whether the section holds completed tasks.
  bool get completed => false;
}

/// The section of a [SectionKind].
final class KindSection extends SectionKey {
  const KindSection(this.kind);

  final SectionKind kind;

  @override
  String get name => kind.name;

  @override
  bool get completed => kind.completed;

  @override
  bool operator ==(Object other) => other is KindSection && other.kind == kind;

  @override
  int get hashCode => Object.hash(KindSection, kind);

  @override
  String toString() => 'KindSection($name)';
}

/// The open tasks due on [day].
final class DaySection extends SectionKey {
  const DaySection(this.day);

  final LocalDate day;

  @override
  String get name => 'day-$day';

  @override
  bool operator ==(Object other) => other is DaySection && other.day == day;

  @override
  int get hashCode => Object.hash(DaySection, day);

  @override
  String toString() => 'DaySection($day)';
}

/// The open tasks of one stage, in the factory view.
final class StageSection extends SectionKey {
  const StageSection(this.stage);

  /// The id of the stage.
  final String stage;

  @override
  String get name => 'stage-$stage';

  @override
  bool operator ==(Object other) => other is StageSection && other.stage == stage;

  @override
  int get hashCode => Object.hash(StageSection, stage);

  @override
  String toString() => 'StageSection($stage)';
}

/// The tasks finished in the factory, the last section of the factory view.
final class FactoryDoneSection extends SectionKey {
  const FactoryDoneSection();

  @override
  String get name => 'factory-done';

  @override
  bool get completed => true;

  @override
  bool operator ==(Object other) => other is FactoryDoneSection;

  @override
  int get hashCode => (FactoryDoneSection).hashCode;

  @override
  String toString() => 'FactoryDoneSection()';
}

@immutable
class TaskSection {
  const TaskSection(this.key, this.rows, {this._total});

  final SectionKey key;
  final List<TaskRow> rows;
  final int? _total;

  /// The number in the header: the rows, unless the view counts something else.
  int get count => _total ?? rows.length;
}

// Every view takes first what [labels] lets through, then the completed tasks it shows, and
// forms the rows with what is left.

/// Today: the open tasks due today or before, as Overdue and Today, then the completed
/// ones that [completed] shows. [older] are the ones completed before what [data] brings.
/// [today] is the device's, never the server's.
List<TaskSection> todayView(
  TasksData data,
  LocalDate today, {
  CompletedFilter completed = CompletedFilter.todayAndYesterday,
  List<Task> older = const [],
  LabelFilter labels = const LabelFilter(),
}) => _kindSections(
  data.tasks,
  older,
  today,
  completed,
  labels,
  (task) => task.dueDate != null && task.dueDate!.compareTo(today) <= 0,
  loaded: data.tasks,
);

/// A project: its open tasks by date (Overdue, Today, Upcoming, No date), then the completed
/// ones, as in [todayView]; [older] are those of the project.
List<TaskSection> projectView(
  TasksData data,
  ProjectId project,
  LocalDate today, {
  CompletedFilter completed = CompletedFilter.todayAndYesterday,
  List<Task> older = const [],
  LabelFilter labels = const LabelFilter(),
}) => _kindSections(
  data.tasks.where((task) => task.projectId == project),
  older,
  today,
  completed,
  labels,
  (_) => true,
  loaded: data.tasks,
);

/// Every task of every project, split like a project.
List<TaskSection> allView(
  TasksData data,
  LocalDate today, {
  CompletedFilter completed = CompletedFilter.todayAndYesterday,
  List<Task> older = const [],
  LabelFilter labels = const LabelFilter(),
}) => _kindSections(data.tasks, older, today, completed, labels, (_) => true, loaded: data.tasks);

/// Upcoming: the open tasks of every project due after today, one section per day. It has no
/// completed sections; [completed] says which of them are drawn under a row.
List<TaskSection> upcomingView(
  TasksData data,
  LocalDate today, {
  CompletedFilter completed = CompletedFilter.todayAndYesterday,
  LabelFilter labels = const LabelFilter(),
}) => _sections(
  data.tasks
      .where(labels.passing(data.tasks))
      .where((task) => task.completedAt == null || _completedKind(task, today, completed) != null),
  today,
  (task) {
    final due = task.dueDate;
    if (task.completedAt != null || due == null || due.compareTo(today) <= 0) return null;
    return DaySection(due);
  },
  (keys) => keys.whereType<DaySection>().toList()..sort((a, b) => a.day.compareTo(b.day)),
  loaded: data.tasks,
);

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

/// The counter of Upcoming: every open task due after today, subtasks included.
int upcomingCount(TasksData data, LocalDate today) => data.tasks.where((task) {
  final due = task.dueDate;
  return task.completedAt == null && due != null && due.compareTo(today) > 0;
}).length;

/// The sections by kind: the open tasks that [includeOpen] takes, by date, and the
/// completed ones that [completed] shows. The hidden ones leave before the rows are formed, so
/// that an open task under one of them gets a row if it fits. A task that is in both [tasks]
/// and [older] is the one of [tasks].
List<TaskSection> _kindSections(
  Iterable<Task> tasks,
  List<Task> older,
  LocalDate today,
  CompletedFilter completed,
  LabelFilter labels,
  bool Function(Task open) includeOpen, {
  required List<Task> loaded,
}) {
  final shown = shownTasks(tasks, older, today, completed, labels);
  return _sections(
    shown,
    today,
    (task) {
      final kind = task.completedAt == null
          ? (includeOpen(task) ? _openKind(task, today) : null)
          : _completedKind(task, today, completed);
      return kind == null ? null : KindSection(kind);
    },
    (_) => SectionKind.values.map(KindSection.new),
    loaded: loaded,
  );
}

/// What a view with completed tasks works with: [tasks] and [older], what [labels] lets
/// through, without the completed ones that [completed] hides. A task that is in both is
/// the one of [tasks].
List<Task> shownTasks(
  Iterable<Task> tasks,
  List<Task> older,
  LocalDate today,
  CompletedFilter completed,
  LabelFilter labels,
) {
  final loaded = {for (final task in tasks) task.id};
  final all = [...tasks, ...older.where((task) => !loaded.contains(task.id))];
  return all
      .where(labels.passing(all))
      .where((task) => task.completedAt == null || _completedKind(task, today, completed) != null)
      .toList();
}

/// A task has a row of its own when it fits the view and none of its loaded ancestors does.
/// Under a row goes its whole loaded subtree, whether its tasks fit or not.
/// [keyOf] says the section a task fits in, if any, and [inOrder] the order of the sections,
/// given those that have rows. A row names its parent if it is in [loaded], every task of
/// [TasksData], shown here or not.
List<TaskSection> _sections(
  Iterable<Task> tasks,
  LocalDate today,
  SectionKey? Function(Task task) keyOf,
  Iterable<SectionKey> Function(Iterable<SectionKey> present) inOrder, {
  required List<Task> loaded,
}) {
  final parents = {for (final task in loaded) task.id: task};
  final all = tasks.toList();
  final byId = {for (final task in all) task.id: task};
  final children = childrenByParent(all);

  bool underOneThatFits(Task task) {
    final seen = {task.id};
    var parent = byId[task.parentId];
    while (parent != null && seen.add(parent.id)) {
      if (keyOf(parent) != null) return true;
      parent = byId[parent.parentId];
    }
    return false;
  }

  final buckets = <SectionKey, List<(int, Task)>>{};
  for (var i = 0; i < all.length; i++) {
    final task = all[i];
    final key = keyOf(task);
    if (key != null && !underOneThatFits(task)) (buckets[key] ??= []).add((i, task));
  }

  return [
    for (final key in inOrder(buckets.keys))
      if (buckets[key] case final bucket?)
        TaskSection(key, [
          for (final (_, task) in bucket..sort(_orderOf(key)))
            taskRow(task, children, today, parent: parents[task.parentId]),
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

/// The section of a completed task, or `null` when [filter] hides it. It counts by the day
/// it was completed on the device's clock.
SectionKind? _completedKind(Task task, LocalDate today, CompletedFilter filter) {
  if (filter == CompletedFilter.none) return null;
  final day = LocalDate.fromDateTime(task.completedAt!.toLocal());
  if (day.compareTo(today) >= 0) return SectionKind.completedToday;
  if (filter == CompletedFilter.today) return null;
  final yesterday = LocalDate.fromDateTime(DateTime(today.year, today.month, today.day - 1));
  if (day == yesterday) return SectionKind.completedYesterday;
  return filter == CompletedFilter.all ? SectionKind.completedOlder : null;
}

/// The order of the tasks of a section, as the TUI has it. Open tasks keep the server order
/// (the index in the reload, which the reorders set), except that Overdue and Upcoming go by
/// due date, the earliest first, and No date reverses it: the newest task, which the server
/// puts last, comes first. Completed tasks go the most recent first, and a day keeps the
/// server order. `List.sort` is not stable, so the index breaks every tie.
int Function((int, Task), (int, Task)) _orderOf(SectionKey key) => switch (key) {
  KindSection(kind: SectionKind.overdue || SectionKind.upcoming) => (a, b) {
    final byDate = a.$2.dueDate!.compareTo(b.$2.dueDate!);
    return byDate != 0 ? byDate : a.$1.compareTo(b.$1);
  },
  // The factory view sorts its own sections.
  KindSection(kind: SectionKind.today) ||
  DaySection() ||
  StageSection() ||
  FactoryDoneSection() => (a, b) => a.$1.compareTo(b.$1),
  KindSection(kind: SectionKind.noDate) => (a, b) => b.$1.compareTo(a.$1),
  KindSection(
    kind: SectionKind.completedToday ||
        SectionKind.completedYesterday ||
        SectionKind.completedOlder,
  ) =>
    (a, b) {
      final byCompletion = b.$2.completedAt!.compareTo(a.$2.completedAt!);
      return byCompletion != 0 ? byCompletion : a.$1.compareTo(b.$1);
    },
};
