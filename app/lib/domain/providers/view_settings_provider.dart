import 'package:nudo/domain/view_settings.dart';
import 'package:nudo/services/storage.dart';
import 'package:nudo_api/nudo_api.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

part 'view_settings_provider.g.dart';

/// The [ViewSettings] of this device, read once at startup (so that a list does not change
/// right after it opens) and saved on every change.
@Riverpod(keepAlive: true)
class ViewSettingsController extends _$ViewSettingsController {
  @override
  Future<ViewSettings> build() async {
    // Preferences that cannot be read give the default ones.
    return ref
        .watch(storageServiceProvider)
        .viewSettings()
        .then<ViewSettings>((v) => v, onError: (Object _) => const ViewSettings());
  }

  /// Shows [completed] and remembers it.
  Future<void> showCompleted(CompletedFilter completed) =>
      _save((settings) => settings.copyWith(completed: completed));

  /// Shows the factory view or the usual list, and remembers it.
  Future<void> showFactory(bool factory) =>
      _save((settings) => settings.copyWith(factory: factory));

  /// Folds the subtasks of [task], or unfolds them, and remembers it.
  Future<void> toggleFolded(TaskId task) => _save((settings) {
    final folded = {...settings.folded};
    if (!folded.remove(task)) folded.add(task);
    return settings.copyWith(folded: folded);
  });

  /// Shows the subtasks of [task] if they were folded.
  Future<void> unfold(TaskId task) async {
    if (!(state.value?.folded.contains(task) ?? false)) return;
    await _save((settings) => settings.copyWith(folded: {...settings.folded}..remove(task)));
  }

  /// Forgets what is folded: the ids are those of the tasks of a server.
  Future<void> unfoldAll() async {
    if (state.value?.folded.isEmpty ?? true) return;
    await _save((settings) => settings.copyWith(folded: const {}));
  }

  /// Shows the short ids in the lists or hides them, and remembers it.
  Future<void> showIds(bool showIds) => _save((settings) => settings.copyWith(showIds: showIds));

  /// Applies [change] and stores it. A failure to save keeps it until the app closes.
  Future<void> _save(ViewSettings Function(ViewSettings settings) change) async {
    final next = change(state.value ?? const ViewSettings());
    state = AsyncData(next);
    await ref
        .read(storageServiceProvider)
        .setViewSettings(next)
        .then<void>((_) {}, onError: (Object _) {});
  }
}
