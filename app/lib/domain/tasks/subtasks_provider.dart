import 'package:nudo/domain/providers/no_retry.dart';
import 'package:nudo/domain/providers/nudo_client_provider.dart';
import 'package:nudo/domain/providers/tasks_snapshot.dart';
import 'package:nudo/domain/views.dart';
import 'package:nudo_api/nudo_api.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

part 'subtasks_provider.g.dart';

/// The subtasks of [parent], open and completed (`GET /tasks?parent_id=&status=all`), in the
/// TUI's order ([inSubtaskOrder]). Read again whenever the snapshot reloads (after every write, and when the
/// live stream reports a change), so that a subtask added or completed shows up.
@Riverpod(retry: noRetry)
Future<List<Task>> subtasks(Ref ref, TaskId parent) async {
  ref.listen(tasksSnapshotProvider, (previous, next) {
    if (next.hasValue && !next.isLoading && !identical(previous?.value, next.value)) {
      ref.invalidateSelf();
    }
  });
  final tasks = await ref
      .watch(nudoClientProvider)
      .api
      .tasks(TaskFilter(parentId: parent, status: StatusFilter.all));
  return inSubtaskOrder(tasks);
}
