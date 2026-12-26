import 'package:nudo/domain/providers/no_retry.dart';
import 'package:nudo/domain/providers/nudo_client_provider.dart';
import 'package:nudo/domain/providers/tasks_snapshot.dart';
import 'package:nudo_api/nudo_api.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

part 'labels_provider.g.dart';

/// The labels of [project] (`GET /labels?project=`) in the order they are offered: most used
/// first and, on a tie, by name, as the TUI does. Read again whenever the snapshot reloads
/// (after every write, and when the live stream reports a change), so that a label created
/// by a write shows up.
@Riverpod(retry: noRetry)
Future<List<LabelSummary>> projectLabels(Ref ref, ProjectId project) async {
  _refreshOnReload(ref);
  final labels = await ref.watch(nudoClientProvider).api.labels(project);
  return sortLabels(labels);
}

/// Fails when the server can't rename or delete labels ([apiVersionLabelEdit]), and when its
/// level can't be read, which is asked again with the next reload.
@Riverpod(retry: noRetry)
Future<void> labelEditSupported(Ref ref) {
  _refreshOnReload(ref);
  return ref.watch(nudoClientProvider).requireApiVersion(apiVersionLabelEdit);
}

void _refreshOnReload(Ref ref) {
  ref.listen(tasksSnapshotProvider, (previous, next) {
    if (next.hasValue && !next.isLoading && !identical(previous?.value, next.value)) {
      ref.invalidateSelf();
    }
  });
}

/// [labels] most used first (`openTasks`) and, on a tie, by name without regard to case.
List<LabelSummary> sortLabels(Iterable<LabelSummary> labels) {
  return [...labels]..sort((a, b) {
    final byUse = b.openTasks.compareTo(a.openTasks);
    if (byUse != 0) return byUse;
    final byName = asciiLower(a.name).compareTo(asciiLower(b.name));
    return byName != 0 ? byName : a.name.compareTo(b.name);
  });
}

/// [text] with only the ASCII letters lowercased: how the store compares label names
/// (SQLite `NOCASE`), so `É` and `é` are different names.
String asciiLower(String text) =>
    text.replaceAllMapped(RegExp('[A-Z]'), (m) => m[0]!.toLowerCase());
