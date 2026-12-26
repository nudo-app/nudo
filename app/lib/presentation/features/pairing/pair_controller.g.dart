// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'pair_controller.dart';

// **************************************************************************
// RiverpodGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, type=warning
/// Plain `http://` is for a local `nudod` in a debug build; a release build speaks only
/// `https://` (ADR 0049: the proxy, such as Tailscale Serve, brings the TLS).

@ProviderFor(allowInsecureHttp)
final allowInsecureHttpProvider = AllowInsecureHttpProvider._();

/// Plain `http://` is for a local `nudod` in a debug build; a release build speaks only
/// `https://` (ADR 0049: the proxy, such as Tailscale Serve, brings the TLS).

final class AllowInsecureHttpProvider extends $FunctionalProvider<bool, bool, bool>
    with $Provider<bool> {
  /// Plain `http://` is for a local `nudod` in a debug build; a release build speaks only
  /// `https://` (ADR 0049: the proxy, such as Tailscale Serve, brings the TLS).
  AllowInsecureHttpProvider._()
    : super(
        from: null,
        argument: null,
        retry: null,
        name: r'allowInsecureHttpProvider',
        isAutoDispose: false,
        dependencies: null,
        $allTransitiveDependencies: null,
      );

  @override
  String debugGetCreateSourceHash() => _$allowInsecureHttpHash();

  @$internal
  @override
  $ProviderElement<bool> $createElement($ProviderPointer pointer) => $ProviderElement(pointer);

  @override
  bool create(Ref ref) {
    return allowInsecureHttp(ref);
  }

  /// {@macro riverpod.override_with_value}
  Override overrideWithValue(bool value) {
    return $ProviderOverride(origin: this, providerOverride: $SyncValueProvider<bool>(value));
  }
}

String _$allowInsecureHttpHash() => r'7447529320103d4bcfc594a2c73023d120b4347f';

@ProviderFor(PairController)
final pairControllerProvider = PairControllerProvider._();

final class PairControllerProvider extends $NotifierProvider<PairController, PairState> {
  PairControllerProvider._()
    : super(
        from: null,
        argument: null,
        retry: null,
        name: r'pairControllerProvider',
        isAutoDispose: true,
        dependencies: null,
        $allTransitiveDependencies: null,
      );

  @override
  String debugGetCreateSourceHash() => _$pairControllerHash();

  @$internal
  @override
  PairController create() => PairController();

  /// {@macro riverpod.override_with_value}
  Override overrideWithValue(PairState value) {
    return $ProviderOverride(origin: this, providerOverride: $SyncValueProvider<PairState>(value));
  }
}

String _$pairControllerHash() => r'c39221e747d672b27cb96316094a09ddffb86df7';

abstract class _$PairController extends $Notifier<PairState> {
  PairState build();
  @$mustCallSuper
  @override
  WhenComplete runBuild() {
    final ref = this.ref as $Ref<PairState, PairState>;
    final element =
        ref.element
            as $ClassProviderElement<
              AnyNotifier<PairState, PairState>,
              PairState,
              Object?,
              Object?
            >;
    return element.handleCreate(ref, build);
  }
}
