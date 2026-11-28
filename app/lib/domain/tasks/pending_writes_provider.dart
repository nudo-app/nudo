import 'package:nudo_api/nudo_api.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

part 'pending_writes_provider.g.dart';

/// The tasks with a write on its way to the server. `TaskWriter` is the only one that
/// changes it; the views read it to disable what would write the same task again.
@Riverpod(keepAlive: true)
class PendingWrites extends _$PendingWrites {
  @override
  Set<TaskId> build() => const {};

  void begin(TaskId id) => state = {...state, id};

  void end(TaskId id) => state = {...state}..remove(id);
}
