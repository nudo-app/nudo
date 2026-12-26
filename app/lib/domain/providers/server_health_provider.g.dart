// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'server_health_provider.dart';

// **************************************************************************
// RiverpodGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, type=warning
/// What the server says of itself (`GET /health`), or `null` while unpaired. It is asked at
/// startup and each time the live stream connects, as updating the server cuts it; nothing
/// waits for it. An error means that the server could not be asked.

@ProviderFor(serverHealth)
final serverHealthProvider = ServerHealthProvider._();

/// What the server says of itself (`GET /health`), or `null` while unpaired. It is asked at
/// startup and each time the live stream connects, as updating the server cuts it; nothing
/// waits for it. An error means that the server could not be asked.

final class ServerHealthProvider
    extends $FunctionalProvider<AsyncValue<Health?>, Health?, FutureOr<Health?>>
    with $FutureModifier<Health?>, $FutureProvider<Health?> {
  /// What the server says of itself (`GET /health`), or `null` while unpaired. It is asked at
  /// startup and each time the live stream connects, as updating the server cuts it; nothing
  /// waits for it. An error means that the server could not be asked.
  ServerHealthProvider._()
    : super(
        from: null,
        argument: null,
        retry: noRetry,
        name: r'serverHealthProvider',
        isAutoDispose: false,
        dependencies: null,
        $allTransitiveDependencies: null,
      );

  @override
  String debugGetCreateSourceHash() => _$serverHealthHash();

  @$internal
  @override
  $FutureProviderElement<Health?> $createElement($ProviderPointer pointer) =>
      $FutureProviderElement(pointer);

  @override
  FutureOr<Health?> create(Ref ref) {
    return serverHealth(ref);
  }
}

String _$serverHealthHash() => r'f5bbf091e8bcf87aad2f0306cae7374ae63242a7';
