// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'app_restart.dart';

// **************************************************************************
// RiverpodGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, type=warning
/// Counts the times the app has been asked to start again from new providers, which
/// `AppRoot` does: nothing of what these hold survives.

@ProviderFor(AppRestart)
final appRestartProvider = AppRestartProvider._();

/// Counts the times the app has been asked to start again from new providers, which
/// `AppRoot` does: nothing of what these hold survives.
final class AppRestartProvider extends $NotifierProvider<AppRestart, int> {
  /// Counts the times the app has been asked to start again from new providers, which
  /// `AppRoot` does: nothing of what these hold survives.
  AppRestartProvider._()
    : super(
        from: null,
        argument: null,
        retry: null,
        name: r'appRestartProvider',
        isAutoDispose: false,
        dependencies: null,
        $allTransitiveDependencies: null,
      );

  @override
  String debugGetCreateSourceHash() => _$appRestartHash();

  @$internal
  @override
  AppRestart create() => AppRestart();

  /// {@macro riverpod.override_with_value}
  Override overrideWithValue(int value) {
    return $ProviderOverride(origin: this, providerOverride: $SyncValueProvider<int>(value));
  }
}

String _$appRestartHash() => r'86f64fa20d1a9367df7cc5ace9f1bfc90ad1376e';

/// Counts the times the app has been asked to start again from new providers, which
/// `AppRoot` does: nothing of what these hold survives.

abstract class _$AppRestart extends $Notifier<int> {
  int build();
  @$mustCallSuper
  @override
  WhenComplete runBuild() {
    final ref = this.ref as $Ref<int, int>;
    final element =
        ref.element as $ClassProviderElement<AnyNotifier<int, int>, int, Object?, Object?>;
    return element.handleCreate(ref, build);
  }
}
