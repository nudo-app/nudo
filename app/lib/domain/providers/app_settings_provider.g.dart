// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'app_settings_provider.dart';

// **************************************************************************
// RiverpodGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, type=warning
/// The [AppSettings] of this device, read once at startup (so that the app does not open with
/// another theme or language) and saved on every change.

@ProviderFor(AppSettingsController)
final appSettingsControllerProvider = AppSettingsControllerProvider._();

/// The [AppSettings] of this device, read once at startup (so that the app does not open with
/// another theme or language) and saved on every change.
final class AppSettingsControllerProvider
    extends $AsyncNotifierProvider<AppSettingsController, AppSettings> {
  /// The [AppSettings] of this device, read once at startup (so that the app does not open with
  /// another theme or language) and saved on every change.
  AppSettingsControllerProvider._()
    : super(
        from: null,
        argument: null,
        retry: null,
        name: r'appSettingsControllerProvider',
        isAutoDispose: false,
        dependencies: null,
        $allTransitiveDependencies: null,
      );

  @override
  String debugGetCreateSourceHash() => _$appSettingsControllerHash();

  @$internal
  @override
  AppSettingsController create() => AppSettingsController();
}

String _$appSettingsControllerHash() => r'503d4547f54d55896a7cc6abe0dc2908ab90c99e';

/// The [AppSettings] of this device, read once at startup (so that the app does not open with
/// another theme or language) and saved on every change.

abstract class _$AppSettingsController extends $AsyncNotifier<AppSettings> {
  FutureOr<AppSettings> build();
  @$mustCallSuper
  @override
  WhenComplete runBuild() {
    final ref = this.ref as $Ref<AsyncValue<AppSettings>, AppSettings>;
    final element =
        ref.element
            as $ClassProviderElement<
              AnyNotifier<AsyncValue<AppSettings>, AppSettings>,
              AsyncValue<AppSettings>,
              Object?,
              Object?
            >;
    return element.handleCreate(ref, build);
  }
}
