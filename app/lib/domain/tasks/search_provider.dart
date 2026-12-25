import 'package:nudo/domain/providers/no_retry.dart';
import 'package:nudo/domain/providers/nudo_client_provider.dart';
import 'package:nudo/domain/providers/tasks_snapshot.dart';
import 'package:nudo_api/nudo_api.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

part 'search_provider.g.dart';

/// What the server finds for [query] (`GET /search`), open and completed, in [project] or
/// everywhere when it is `null`. It asks again whenever the snapshot reloads, as
/// `TaskDetailController` does. Each query has its own state, so a late answer to an old one
/// never replaces that of the current one.
@Riverpod(retry: noRetry)
Future<List<SearchHit>> taskSearch(Ref ref, String query, ProjectId? project) {
  ref.listen(tasksSnapshotProvider, (previous, next) {
    if (next.hasValue && !next.isLoading && !identical(previous?.value, next.value)) {
      ref.invalidateSelf();
    }
  });
  return ref
      .watch(nudoClientProvider)
      .api
      .search(query, TaskFilter(status: StatusFilter.all, projectId: project));
}
