// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'app_startup_provider.dart';

// **************************************************************************
// RiverpodGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, type=warning
/// Where the app stands with its server: it starts by reading the stored pairing, and the
/// router goes to pairing or to the home page by it. The session changes in two places: the
/// pairing screen ([pair]) and any request that the server stops accepting ([lose]).

@ProviderFor(AppStartup)
final appStartupProvider = AppStartupProvider._();

/// Where the app stands with its server: it starts by reading the stored pairing, and the
/// router goes to pairing or to the home page by it. The session changes in two places: the
/// pairing screen ([pair]) and any request that the server stops accepting ([lose]).
final class AppStartupProvider extends $AsyncNotifierProvider<AppStartup, AppSession> {
  /// Where the app stands with its server: it starts by reading the stored pairing, and the
  /// router goes to pairing or to the home page by it. The session changes in two places: the
  /// pairing screen ([pair]) and any request that the server stops accepting ([lose]).
  AppStartupProvider._()
    : super(
        from: null,
        argument: null,
        retry: null,
        name: r'appStartupProvider',
        isAutoDispose: false,
        dependencies: null,
        $allTransitiveDependencies: null,
      );

  @override
  String debugGetCreateSourceHash() => _$appStartupHash();

  @$internal
  @override
  AppStartup create() => AppStartup();
}

String _$appStartupHash() => r'db8b460c976f59a519d6f82b45a050f57f17decd';

/// Where the app stands with its server: it starts by reading the stored pairing, and the
/// router goes to pairing or to the home page by it. The session changes in two places: the
/// pairing screen ([pair]) and any request that the server stops accepting ([lose]).

abstract class _$AppStartup extends $AsyncNotifier<AppSession> {
  FutureOr<AppSession> build();
  @$mustCallSuper
  @override
  WhenComplete runBuild() {
    final ref = this.ref as $Ref<AsyncValue<AppSession>, AppSession>;
    final element =
        ref.element
            as $ClassProviderElement<
              AnyNotifier<AsyncValue<AppSession>, AppSession>,
              AsyncValue<AppSession>,
              Object?,
              Object?
            >;
    return element.handleCreate(ref, build);
  }
}
