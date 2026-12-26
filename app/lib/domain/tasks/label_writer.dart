import 'package:nudo/domain/providers/label_filter_provider.dart';
import 'package:nudo/domain/providers/nudo_client_provider.dart';
import 'package:nudo/domain/providers/run_answer.dart';
import 'package:nudo/domain/providers/tasks_snapshot.dart';
import 'package:nudo_api/nudo_api.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

part 'label_writer.g.dart';

/// The writes on a label. Once the server accepts one, the filter of the lists follows it, as
/// in the TUI, and the snapshot is reloaded. A failure is thrown for the sheet to word.
@Riverpod(keepAlive: true)
class LabelWriter extends _$LabelWriter {
  @override
  void build() {}

  /// Writes [patch] on the label [id], which is called [name] now.
  Future<void> update(LabelId id, String name, UpdateLabel patch) =>
      answerWhileMounted(ref, () async {
        final label = await ref
            .read(tasksSnapshotProvider.notifier)
            .noteIfUnknown(() => ref.read(nudoClientProvider).api.updateLabel(id, patch));
        ref.read(labelFilterControllerProvider.notifier).edited(name, (
          name: label.name,
          color: label.color,
        ));
        await _reload();
      });

  /// Deletes the label [id], called [name], taking it off its tasks.
  Future<void> delete(LabelId id, String name) => answerWhileMounted(ref, () async {
    await ref
        .read(tasksSnapshotProvider.notifier)
        .noteIfUnknown(() => ref.read(nudoClientProvider).api.deleteLabel(id));
    ref.read(labelFilterControllerProvider.notifier).remove(name);
    await _reload();
  });

  /// The server announces the change, but waiting for it would show the old data meanwhile.
  Future<void> _reload() => ref.read(tasksSnapshotProvider.notifier).reloadTasks();
}
