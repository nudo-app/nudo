import 'package:flutter/foundation.dart';
import 'package:nudo/domain/providers/no_retry.dart';
import 'package:nudo/domain/providers/nudo_client_provider.dart';
import 'package:nudo/domain/providers/tasks_snapshot.dart';
import 'package:nudo/domain/providers/today_provider.dart';
import 'package:nudo_api/nudo_api.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

part 'older_completed_provider.g.dart';

/// How many older completed tasks each "Load more" adds.
const olderPageSize = 100;

/// The tasks completed before what the snapshot brings: the most recent ones up to the limit,
/// and how many there are.
@immutable
class OlderCompleted {
  const OlderCompleted({required this.tasks, required this.total});

  final List<Task> tasks;
  final int total;

  /// How many are still on the server.
  int get left => total > tasks.length ? total - tasks.length : 0;
}

/// How many older completed tasks of [project] (`null` for every project) are asked for.
@riverpod
class OlderCompletedLimit extends _$OlderCompletedLimit {
  @override
  int build(ProjectId? project) => olderPageSize;

  void loadMore() => state += olderPageSize;
}

/// The older completed tasks of [project], or of every project with `null`. Only the lists
/// that show all the completed ones watch it. Read again whenever the snapshot reloads, so
/// that a task completed, undone or deleted moves.
@Riverpod(retry: noRetry)
Future<OlderCompleted> olderCompleted(Ref ref, ProjectId? project) async {
  ref.listen(tasksSnapshotProvider, (previous, next) {
    if (next.hasValue && !next.isLoading && !identical(previous?.value, next.value)) {
      ref.invalidateSelf();
    }
  });
  ref.watch(todayProvider);
  final api = ref.watch(nudoClientProvider).api;
  final limit = ref.watch(olderCompletedLimitProvider(project));
  final filter = TaskFilter(
    status: StatusFilter.completed,
    completedBefore: completedCut(ref.read(clockProvider)()),
    projectId: project,
  );
  final tasks = await api.tasks(filter.copyWith(limit: limit));
  final count = await api.countTasks(filter);
  return OlderCompleted(tasks: tasks, total: count.total);
}
