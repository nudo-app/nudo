import 'package:flutter/foundation.dart';
import 'package:nudo/domain/tasks_data.dart';
import 'package:nudo_api/nudo_api.dart';

/// Somewhere a task can be moved to, with what takes it there.
@immutable
sealed class MoveTarget {
  const MoveTarget();

  /// The write that moves the task. A patch never carries both a project and a parent: the
  /// server refuses them together.
  TaskPatch get patch;
}

/// Out from under its parent, to the first level of its project.
final class TopLevel extends MoveTarget {
  const TopLevel();

  @override
  TaskPatch get patch => const TaskPatch(parentId: Patch.clear());
}

/// Under another task of the same project.
final class Under extends MoveTarget {
  const Under(this.task, {this.path = ''});

  final Task task;

  /// The titles of the ancestors of [task], from the first level down (`A › B`); empty on a
  /// first-level task.
  final String path;

  @override
  TaskPatch get patch => TaskPatch(parentId: Patch.set(task.id));
}

/// To another project.
final class ToProject extends MoveTarget {
  const ToProject(this.project);

  final ProjectSummary project;

  @override
  TaskPatch get patch => TaskPatch(projectId: project.id);
}

/// Where [task] can go, like `m` in the TUI: [TopLevel] for a subtask; then the open tasks
/// of its project in tree order, but itself, its parent and what is under it; then, for a
/// first-level task only (a subtask does not change project), the other projects in the order
/// of the server. It takes along everything under it wherever it goes.
///
/// [below] are the tasks known to hang from [task], which the reload alone may not show: it
/// does not bring the tasks completed before yesterday, so what is under one of them looks
/// like first-level.
List<MoveTarget> moveTargets(TasksData data, Task task, {Set<TaskId> below = const {}}) {
  final inProject = [
    for (final other in data.tasks)
      if (other.projectId == task.projectId) other,
  ];
  // The task counts even if the reload did not bring it, or its children would look first-level.
  final ids = {task.id, for (final other in inProject) other.id};
  // Under `null`, the first level: also a task whose parent the reload did not bring.
  final children = <TaskId?, List<Task>>{};
  for (final other in inProject) {
    final parent = ids.contains(other.parentId) ? other.parentId : null;
    (children[parent] ??= []).add(other);
  }

  // Starts with the task and what is known to be under it, which is then never walked. It
  // also ends a cycle.
  final seen = {task.id, ...below};
  final parents = <Under>[];
  void walk(TaskId? parent, List<String> path) {
    for (final child in children[parent] ?? const <Task>[]) {
      if (!seen.add(child.id)) continue;
      if (child.completedAt == null && child.id != task.parentId) {
        parents.add(Under(child, path: path.join(' › ')));
      }
      walk(child.id, [...path, child.title]);
    }
  }

  walk(null, const []);
  return [
    if (task.parentId != null) const TopLevel(),
    ...parents,
    if (task.parentId == null)
      for (final project in data.projects)
        if (project.id != task.projectId) ToProject(project),
  ];
}
