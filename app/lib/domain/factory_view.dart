import 'package:nudo/domain/label_filter.dart';
import 'package:nudo/domain/task_tree.dart';
import 'package:nudo/domain/tasks/stage.dart';
import 'package:nudo/domain/tasks_data.dart';
import 'package:nudo/domain/view_settings.dart';
import 'package:nudo/domain/views.dart';
import 'package:nudo_api/nudo_api.dart';

/// A project grouped by stage, as `f` in the TUI: a section per stage with open tasks, in
/// the order of the project's stages (an id it does not have follows, alphabetically, and
/// `unknown` is last), then the tasks finished in the factory. Open tasks without a stage
/// are left out. The last section is there even when empty, unless [completed] hides it.
List<TaskSection> factoryView(
  TasksData data,
  ProjectId project,
  LocalDate today, {
  CompletedFilter completed = CompletedFilter.todayAndYesterday,
  List<Task> older = const [],
  LabelFilter labels = const LabelFilter(),
}) {
  final shown = shownTasks(
    data.tasks.where((task) => task.projectId == project),
    older,
    today,
    completed,
    labels,
  ).where((t) => t.completedAt == null ? t.stage != null : finishedInFactory(t)).toList();
  final byId = {for (final task in shown) task.id: task};
  final loaded = {for (final task in data.tasks) task.id: task};
  // A subtask goes under its parent only when both are in the same stage.
  bool nests(Task task) {
    final parent = byId[task.parentId];
    return parent != null && parent.stage == task.stage;
  }

  final children = childrenByParent(shown.where(nests));
  int size(Task task) =>
      (children[task.id] ?? const <Task>[]).fold(1, (sum, child) => sum + size(child));

  final stages = <String, List<(int, Task)>>{};
  final done = <(int, Task)>[];
  for (final (i, task) in shown.indexed) {
    if (nests(task)) continue;
    if (task.completedAt != null) {
      done.add((i, task));
    } else {
      (stages[task.stage!] ??= []).add((i, task));
    }
  }

  TaskSection section(SectionKey key, List<(int, Task)> roots, int Function(Task, Task) order) {
    // `List.sort` is not stable, so the index, which is the server order, breaks every tie.
    roots.sort((a, b) {
      final result = order(a.$2, b.$2);
      return result != 0 ? result : a.$1.compareTo(b.$1);
    });
    return TaskSection(key, [
      for (final (_, task) in roots) taskRow(task, children, today, parent: loaded[task.parentId]),
    ], total: roots.fold<int>(0, (sum, root) => sum + size(root.$2)));
  }

  final defs = data.project(project)?.stages ?? const <StageDef>[];
  int rank(String stage) {
    if (stage == StageId.unknown) return defs.length + 1;
    final index = defs.indexWhere((def) => def.id == stage);
    return index < 0 ? defs.length : index;
  }

  final ids = stages.keys.toList()
    ..sort((a, b) {
      final byRank = rank(a).compareTo(rank(b));
      return byRank != 0 ? byRank : a.compareTo(b);
    });
  return [
    for (final id in ids) section(StageSection(id), stages[id]!, _lastEnteredFirst),
    if (completed != CompletedFilter.none)
      section(const FactoryDoneSection(), done, (a, b) => b.completedAt!.compareTo(a.completedAt!)),
  ];
}

/// The last task to enter its stage first; one without the mark goes last (ADR 0117).
int _lastEnteredFirst(Task a, Task b) {
  final x = a.stageEnteredAt;
  final y = b.stageEnteredAt;
  if (x == null || y == null) return x == null ? (y == null ? 0 : 1) : -1;
  return y.compareTo(x);
}
