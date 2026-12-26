import 'package:flutter/foundation.dart';
import 'package:nudo/domain/providers/no_retry.dart';
import 'package:nudo/domain/providers/nudo_client_provider.dart';
import 'package:nudo/domain/providers/tasks_snapshot.dart';
import 'package:nudo/domain/providers/today_provider.dart';
import 'package:nudo/domain/task_tree.dart';
import 'package:nudo_api/nudo_api.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

part 'subtasks_provider.g.dart';

/// Everything under a task: a row per direct subtask, and how many tasks there are at any
/// depth.
@immutable
class Subtree {
  const Subtree({required this.rows, required this.total, required this.ids});

  final List<TaskRow> rows;
  final int total;

  /// Every task of the subtree, at any depth, also those that have no row.
  final Set<TaskId> ids;
}

/// The subtree of [parent], open and completed (`GET /tasks?parent_id=&descendants=true
/// &status=all`; a server before API level 24 gives the direct subtasks only). Read again
/// whenever the snapshot reloads (after every write, and when the live stream reports a
/// change), so that a subtask added or completed shows up.
@Riverpod(retry: noRetry)
Future<Subtree> subtasks(Ref ref, TaskId parent) async {
  ref.listen(tasksSnapshotProvider, (previous, next) {
    if (next.hasValue && !next.isLoading && !identical(previous?.value, next.value)) {
      ref.invalidateSelf();
    }
  });
  final today = ref.watch(todayProvider);
  final tasks = await ref
      .watch(nudoClientProvider)
      .api
      .tasks(TaskFilter(parentId: parent, descendants: true, status: StatusFilter.all));
  final children = childrenByParent(tasks);
  final ids = {
    for (final task in tasks)
      if (task.id != parent) task.id,
  };
  return Subtree(
    rows: [for (final child in children[parent] ?? const <Task>[]) taskRow(child, children, today)],
    total: ids.length,
    ids: ids,
  );
}
