// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'nudo_client_factory.dart';

// **************************************************************************
// RiverpodGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, type=warning
/// The real one: the platform's own HTTP stack (`NativeAdapter`), which also streams `/events`.

@ProviderFor(nudoClientFactory)
final nudoClientFactoryProvider = NudoClientFactoryProvider._();

/// The real one: the platform's own HTTP stack (`NativeAdapter`), which also streams `/events`.

final class NudoClientFactoryProvider
    extends $FunctionalProvider<NudoClientFactory, NudoClientFactory, NudoClientFactory>
    with $Provider<NudoClientFactory> {
  /// The real one: the platform's own HTTP stack (`NativeAdapter`), which also streams `/events`.
  NudoClientFactoryProvider._()
    : super(
        from: null,
        argument: null,
        retry: null,
        name: r'nudoClientFactoryProvider',
        isAutoDispose: false,
        dependencies: null,
        $allTransitiveDependencies: null,
      );

  @override
  String debugGetCreateSourceHash() => _$nudoClientFactoryHash();

  @$internal
  @override
  $ProviderElement<NudoClientFactory> $createElement($ProviderPointer pointer) =>
      $ProviderElement(pointer);

  @override
  NudoClientFactory create(Ref ref) {
    return nudoClientFactory(ref);
  }

  /// {@macro riverpod.override_with_value}
  Override overrideWithValue(NudoClientFactory value) {
    return $ProviderOverride(
      origin: this,
      providerOverride: $SyncValueProvider<NudoClientFactory>(value),
    );
  }
}

String _$nudoClientFactoryHash() => r'f775f2d736880e4cf5ae47ebaf8a057590e7c5e2';
