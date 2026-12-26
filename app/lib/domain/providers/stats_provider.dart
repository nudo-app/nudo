import 'package:nudo/domain/providers/no_retry.dart';
import 'package:nudo/domain/providers/nudo_client_provider.dart';
import 'package:nudo/domain/providers/tasks_snapshot.dart';
import 'package:nudo/domain/providers/today_provider.dart';
import 'package:nudo/domain/stats.dart';
import 'package:nudo_api/nudo_api.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

part 'stats_provider.g.dart';

/// The statistics of [project], or of every project without one. Read again whenever the
/// snapshot brings new data, keeping what is shown meanwhile. It is dropped with the page
/// that shows it, so nothing of a server stays after unpairing.
///
/// Every project needs [apiVersionAllCompletions]; one project needs a level that every
/// server the app pairs with has.
@Riverpod(retry: noRetry)
Future<Stats> stats(Ref ref, ProjectId? project) async {
  ref.listen(tasksSnapshotProvider, (previous, next) {
    if (next.hasValue && !next.isLoading && !identical(previous?.value, next.value)) {
      ref.invalidateSelf();
    }
  });
  final client = ref.watch(nudoClientProvider);
  final start = statsWindowStart(ref.watch(todayProvider));
  // The local midnight of the first day.
  final since = DateTime(start.year, start.month, start.day).toUtc();
  if (project != null) {
    return Stats.fromHistory(await client.api.completions(project, since: since));
  }
  await client.requireApiVersion(apiVersionAllCompletions);
  return Stats.fromHistory(await client.api.allCompletions(since: since));
}
