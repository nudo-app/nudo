// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'me_provider.dart';

// **************************************************************************
// RiverpodGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, type=warning
/// Who this device's session belongs to (`GET /me`), or `null` when the server is older than
/// [apiVersionUsers] and has no users. Whatever else fails is an error, which the callers that
/// only gate an action on it read as "not known".

@ProviderFor(me)
final meProvider = MeProvider._();

/// Who this device's session belongs to (`GET /me`), or `null` when the server is older than
/// [apiVersionUsers] and has no users. Whatever else fails is an error, which the callers that
/// only gate an action on it read as "not known".

final class MeProvider extends $FunctionalProvider<AsyncValue<User?>, User?, FutureOr<User?>>
    with $FutureModifier<User?>, $FutureProvider<User?> {
  /// Who this device's session belongs to (`GET /me`), or `null` when the server is older than
  /// [apiVersionUsers] and has no users. Whatever else fails is an error, which the callers that
  /// only gate an action on it read as "not known".
  MeProvider._()
    : super(
        from: null,
        argument: null,
        retry: null,
        name: r'meProvider',
        isAutoDispose: true,
        dependencies: null,
        $allTransitiveDependencies: null,
      );

  @override
  String debugGetCreateSourceHash() => _$meHash();

  @$internal
  @override
  $FutureProviderElement<User?> $createElement($ProviderPointer pointer) =>
      $FutureProviderElement(pointer);

  @override
  FutureOr<User?> create(Ref ref) {
    return me(ref);
  }
}

String _$meHash() => r'e27894fd1d059c2c15f84d632719743ac416006e';
