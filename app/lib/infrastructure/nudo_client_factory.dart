import 'dart:math';

import 'package:native_dio_adapter/native_dio_adapter.dart';
import 'package:nudo_api/nudo_api.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

part 'nudo_client_factory.g.dart';

/// The version the app sends in `nudo-client: nudo-app/<version>`; the release build sets it
/// with `--dart-define=NUDO_APP_VERSION=<version>`.
const appVersion = String.fromEnvironment('NUDO_APP_VERSION', defaultValue: '0.0.0');

/// Builds the client of nudod for some settings. A provider, so that tests swap it for a fake.
typedef NudoClientFactory = NudoClient Function(NudoApiSettings settings);

/// The real one: the platform's own HTTP stack (`NativeAdapter`), which also streams `/events`.
@Riverpod(keepAlive: true)
NudoClientFactory nudoClientFactory(Ref ref) =>
    (settings) => NudoClient(settings, adapter: NativeAdapter());

/// The settings of a client of this run of the app: [baseUrl] and [tokenProvider] are the
/// server and the session, if any, and the rest is the same for the whole run.
NudoApiSettings nudoSettings({
  required String baseUrl,
  required String? Function() tokenProvider,
  SessionRevokedCallback? onSessionRevoked,
}) => NudoApiSettings(
  baseUrl: baseUrl,
  tokenProvider: tokenProvider,
  sessionId: _sessionId,
  clientVersion: appVersion,
  onSessionRevoked: onSessionRevoked,
);

/// A random UUID (v4) that names this run of the app (ADR 0026).
final String _sessionId = _uuidV4(Random.secure());

String _uuidV4(Random random) {
  final bytes = List<int>.generate(16, (_) => random.nextInt(256));
  bytes[6] = (bytes[6] & 0x0f) | 0x40;
  bytes[8] = (bytes[8] & 0x3f) | 0x80;
  final hex = bytes.map((b) => b.toRadixString(16).padLeft(2, '0')).join();
  return '${hex.substring(0, 8)}-${hex.substring(8, 12)}-${hex.substring(12, 16)}-'
      '${hex.substring(16, 20)}-${hex.substring(20)}';
}
