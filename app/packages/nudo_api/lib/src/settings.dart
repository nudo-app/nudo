import 'dart:async';

import 'nudo_api_exception.dart';
import 'server_url.dart';

/// Called when the server stops accepting the session's token, with the reason
/// ([NudoApiExceptionKind.sessionRevoked] or [NudoApiExceptionKind.unauthorized]), so that
/// the app can go back to pairing and say why.
typedef SessionRevokedCallback = void Function(NudoApiExceptionKind kind);

/// What the client needs from the app. The package knows nothing of Flutter: the app
/// injects the HTTP adapter and these values.
class NudoApiSettings {
  /// [baseUrl] is normalized with [normalizeServerUrl], which throws a [FormatException]
  /// for a URL that cannot go before a route.
  NudoApiSettings({
    required String baseUrl,
    required this.tokenProvider,
    required this.sessionId,
    required this.clientVersion,
    this.onSessionRevoked,
  }) : baseUrl = normalizeServerUrl(baseUrl);

  /// The server, without trailing slashes; may have a path.
  final String baseUrl;

  /// The bearer token of this device, read before every request; `null` sends none (before
  /// pairing).
  final FutureOr<String?> Function() tokenProvider;

  /// A UUID that names this run of the app (ADR 0026): the server echoes it in the events
  /// that this session's writes cause, so that the stream can drop them.
  final String sessionId;

  /// The version of the app, sent as `nudo-client: nudo-app/<version>`.
  final String clientVersion;

  /// Called on a 401 `session_revoked`, and on a 401 `unauthorized` of a request that
  /// carried a token (an unknown token is as useless as a revoked one).
  final SessionRevokedCallback? onSessionRevoked;
}
