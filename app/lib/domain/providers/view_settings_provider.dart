import 'package:nudo/domain/view_settings.dart';
import 'package:nudo/services/storage.dart';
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

  /// Shows [completed] and remembers it. A failure to save keeps it until the app closes.
  Future<void> showCompleted(CompletedFilter completed) async {
    final next = (state.value ?? const ViewSettings()).copyWith(completed: completed);
    state = AsyncData(next);
    await ref
        .read(storageServiceProvider)
        .setViewSettings(next)
        .then<void>((_) {}, onError: (Object _) {});
  }
}
