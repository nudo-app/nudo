import 'package:nudo/domain/app_settings.dart';
import 'package:nudo/services/storage.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

part 'app_settings_provider.g.dart';

/// The [AppSettings] of this device, read once at startup (so that the app does not open with
/// another theme or language) and saved on every change.
@Riverpod(keepAlive: true)
class AppSettingsController extends _$AppSettingsController {
  @override
  Future<AppSettings> build() async {
    // Preferences that cannot be read give the default ones.
    return ref
        .watch(storageServiceProvider)
        .appSettings()
        .then<AppSettings>((v) => v, onError: (Object _) => const AppSettings());
  }

  Future<void> setTheme(ThemeChoice theme) => _take((settings) => settings.copyWith(theme: theme));

  Future<void> setLanguage(AppLanguage language) =>
      _take((settings) => settings.copyWith(language: language));

  Future<void> setDensity(AppDensity density) =>
      _take((settings) => settings.copyWith(density: density));

  Future<void> setCommentName(String name) =>
      _take((settings) => settings.copyWith(commentName: cleanCommentName(name)));

  /// Takes what [change] gives and remembers it. A failure to save keeps it until the app
  /// closes.
  Future<void> _take(AppSettings Function(AppSettings) change) async {
    final next = change(state.value ?? const AppSettings());
    state = AsyncData(next);
    await ref
        .read(storageServiceProvider)
        .setAppSettings(next)
        .then<void>((_) {}, onError: (Object _) {});
  }
}
