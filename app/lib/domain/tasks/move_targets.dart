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
List<MoveTarget> moveTargets(TasksData data, Task task, {Set<TaskId> below = const {}}) =>
    commonMoveTargets(data, [task], below: below);

/// Where all of [tasks] can go at once, as [moveTargets] for one: [TopLevel] if all are
/// subtasks; under another task if all are of one project, but [tasks], what is under them
/// and the parent they all have; to a project if all are first-level, but the one they are all
/// in. Some may already be there ([isAt]). None of [tasks] may hang from another.
List<MoveTarget> commonMoveTargets(
  TasksData data,
  List<Task> tasks, {
  Set<TaskId> below = const {},
}) {
  if (tasks.isEmpty) return const [];
  final moved = {for (final task in tasks) task.id};
  final projects = {for (final task in tasks) task.projectId};
  final parentIds = {for (final task in tasks) task.parentId};
  final project = projects.length == 1 ? projects.single : null;
  final parent = parentIds.length == 1 ? parentIds.single : null;

  final parents = <Under>[];
  if (project != null) {
    final inProject = [
      for (final other in data.tasks)
        if (other.projectId == project) other,
    ];
    // The tasks moved count even if the reload did not bring them, or their children would
    // look first-level.
    final ids = {...moved, for (final other in inProject) other.id};
    // Under `null`, the first level: also a task whose parent the reload did not bring.
    final children = <TaskId?, List<Task>>{};
    for (final other in inProject) {
      final under = ids.contains(other.parentId) ? other.parentId : null;
      (children[under] ??= []).add(other);
    }
    // Starts with the tasks moved and what is known to be under them, which is then never
    // walked. It also ends a cycle.
    final seen = {...moved, ...below};
    void walk(TaskId? from, List<String> path) {
      for (final child in children[from] ?? const <Task>[]) {
        if (!seen.add(child.id)) continue;
        if (child.completedAt == null && child.id != parent) {
          parents.add(Under(child, path: path.join(' › ')));
        }
        walk(child.id, [...path, child.title]);
      }
    }

    walk(null, const []);
  }
  return [
    if (!parentIds.contains(null)) const TopLevel(),
    ...parents,
    if (parentIds.length == 1 && parent == null)
      for (final other in data.projects)
        if (other.id != project) ToProject(other),
  ];
}

/// Whether [task] is already where [target] would take it.
bool isAt(Task task, MoveTarget target) => switch (target) {
  TopLevel() => task.parentId == null,
  Under(task: final parent) => task.parentId == parent.id,
  ToProject(:final project) => task.projectId == project.id && task.parentId == null,
};
