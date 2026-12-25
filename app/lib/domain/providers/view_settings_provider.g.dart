// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'view_settings_provider.dart';

// **************************************************************************
// RiverpodGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, type=warning
/// The [ViewSettings] of this device, read once at startup (so that a list does not change
/// right after it opens) and saved on every change.

@ProviderFor(ViewSettingsController)
final viewSettingsControllerProvider = ViewSettingsControllerProvider._();

/// The [ViewSettings] of this device, read once at startup (so that a list does not change
/// right after it opens) and saved on every change.
final class ViewSettingsControllerProvider
    extends $AsyncNotifierProvider<ViewSettingsController, ViewSettings> {
  /// The [ViewSettings] of this device, read once at startup (so that a list does not change
  /// right after it opens) and saved on every change.
  ViewSettingsControllerProvider._()
    : super(
        from: null,
        argument: null,
        retry: null,
        name: r'viewSettingsControllerProvider',
        isAutoDispose: false,
        dependencies: null,
        $allTransitiveDependencies: null,
      );

  @override
  String debugGetCreateSourceHash() => _$viewSettingsControllerHash();

  @$internal
  @override
  ViewSettingsController create() => ViewSettingsController();
}

String _$viewSettingsControllerHash() => r'f81240a1d8b096b176b146f9459d8a8654ac8c34';

/// The [ViewSettings] of this device, read once at startup (so that a list does not change
/// right after it opens) and saved on every change.

abstract class _$ViewSettingsController extends $AsyncNotifier<ViewSettings> {
  FutureOr<ViewSettings> build();
  @$mustCallSuper
  @override
  WhenComplete runBuild() {
    final ref = this.ref as $Ref<AsyncValue<ViewSettings>, ViewSettings>;
    final element =
        ref.element
            as $ClassProviderElement<
              AnyNotifier<AsyncValue<ViewSettings>, ViewSettings>,
              AsyncValue<ViewSettings>,
              Object?,
              Object?
            >;
    return element.handleCreate(ref, build);
  }
}
