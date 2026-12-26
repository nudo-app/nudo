import 'package:nudo_api/nudo_api.dart';

/// The tasks of [tasks] that are marked in [ids], in the order of [tasks], each once.
List<Task> markedTasks(Iterable<Task> tasks, Set<TaskId> ids) => {
  for (final task in tasks)
    if (ids.contains(task.id)) task.id: task,
}.values.toList();

/// The marked tasks with no marked task above them: what deleting and moving write, as their
/// subtasks go with them.
List<Task> selectionRoots(Iterable<Task> tasks, Set<TaskId> ids) {
  final parents = _parents(tasks);
  return [
    for (final task in markedTasks(tasks, ids))
      if (!_isUnder(task.parentId, ids, parents)) task,
  ];
}

/// The marked tasks of [ids] that are in [roots] or under one of them: what a write of
/// [roots] has taken with it.
Set<TaskId> markedWith(Iterable<Task> tasks, Set<TaskId> ids, Set<TaskId> roots) {
  final parents = _parents(tasks);
  return {
    for (final id in ids)
      if (_isUnder(id, roots, parents)) id,
  };
}

Map<TaskId, TaskId?> _parents(Iterable<Task> tasks) => {
  for (final task in tasks) task.id: task.parentId,
};

/// Whether [id], or a task above it, is one of [ids].
bool _isUnder(TaskId? id, Set<TaskId> ids, Map<TaskId, TaskId?> parents) {
  for (var at = id; at != null; at = parents[at]) {
    if (ids.contains(at)) return true;
  }
  return false;
}
