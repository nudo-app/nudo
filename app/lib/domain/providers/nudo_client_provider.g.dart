// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'nudo_client_provider.dart';

// **************************************************************************
// RiverpodGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, type=warning
/// The client of the server this device is paired with. Only read while paired: it goes
/// away with the pairing, and a 401 that says the session is gone sends the app back to
/// pairing.

@ProviderFor(nudoClient)
final nudoClientProvider = NudoClientProvider._();

/// The client of the server this device is paired with. Only read while paired: it goes
/// away with the pairing, and a 401 that says the session is gone sends the app back to
/// pairing.

final class NudoClientProvider extends $FunctionalProvider<NudoClient, NudoClient, NudoClient>
    with $Provider<NudoClient> {
  /// The client of the server this device is paired with. Only read while paired: it goes
  /// away with the pairing, and a 401 that says the session is gone sends the app back to
  /// pairing.
  NudoClientProvider._()
    : super(
        from: null,
        argument: null,
        retry: null,
        name: r'nudoClientProvider',
        isAutoDispose: true,
        dependencies: null,
        $allTransitiveDependencies: null,
      );

  @override
  String debugGetCreateSourceHash() => _$nudoClientHash();

  @$internal
  @override
  $ProviderElement<NudoClient> $createElement($ProviderPointer pointer) =>
      $ProviderElement(pointer);

  @override
  NudoClient create(Ref ref) {
    return nudoClient(ref);
  }

  /// {@macro riverpod.override_with_value}
  Override overrideWithValue(NudoClient value) {
    return $ProviderOverride(origin: this, providerOverride: $SyncValueProvider<NudoClient>(value));
  }
}

String _$nudoClientHash() => r'92499b736357ef9b94ee68ff4d8c15ca1847a1be';
