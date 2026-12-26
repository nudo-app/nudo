// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'app_startup_provider.dart';

// **************************************************************************
// RiverpodGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, type=warning
/// Where the app stands with its servers: it starts by reading the stored pairings, and the
/// router goes to pairing or to the home page by the active one. The session changes in four
/// places: the pairing screen ([pair]), another server chosen ([switchTo]), any request that
/// the server stops accepting ([lose]) and the settings ([unpair]).
///
/// The providers hold what one server said, so one run of them is of one server: once they
/// have had one, going to another starts the app again (see [AppRestart]).

@ProviderFor(AppStartup)
final appStartupProvider = AppStartupProvider._();

/// Where the app stands with its servers: it starts by reading the stored pairings, and the
/// router goes to pairing or to the home page by the active one. The session changes in four
/// places: the pairing screen ([pair]), another server chosen ([switchTo]), any request that
/// the server stops accepting ([lose]) and the settings ([unpair]).
///
/// The providers hold what one server said, so one run of them is of one server: once they
/// have had one, going to another starts the app again (see [AppRestart]).
final class AppStartupProvider extends $AsyncNotifierProvider<AppStartup, AppSession> {
  /// Where the app stands with its servers: it starts by reading the stored pairings, and the
  /// router goes to pairing or to the home page by the active one. The session changes in four
  /// places: the pairing screen ([pair]), another server chosen ([switchTo]), any request that
  /// the server stops accepting ([lose]) and the settings ([unpair]).
  ///
  /// The providers hold what one server said, so one run of them is of one server: once they
  /// have had one, going to another starts the app again (see [AppRestart]).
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

String _$appStartupHash() => r'7fcddaa91504d60e532ed5a405b67f48dde6e985';

/// Where the app stands with its servers: it starts by reading the stored pairings, and the
/// router goes to pairing or to the home page by the active one. The session changes in four
/// places: the pairing screen ([pair]), another server chosen ([switchTo]), any request that
/// the server stops accepting ([lose]) and the settings ([unpair]).
///
/// The providers hold what one server said, so one run of them is of one server: once they
/// have had one, going to another starts the app again (see [AppRestart]).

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
