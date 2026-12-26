import 'package:dio/dio.dart';

import 'wire/error_body.dart';

/// What went wrong, in the terms a screen words (the app maps each kind and the [ErrorBody]
/// `code`, `reason`, `args` and `entity` to a text).
enum NudoApiExceptionKind {
  /// Nothing answered: connection refused, DNS failure, no network or a bad certificate.
  unreachable,

  /// The server did not answer in time, or answered 408 `request_timeout`: the request did
  /// not reach it in time.
  timeout,

  /// 401 `unauthorized`: the token is missing or unknown.
  unauthorized,

  /// 401 `session_revoked`: the device's session was revoked. It does not pass; the device
  /// must pair again.
  sessionRevoked,

  /// 403 (`forbidden`, `cross_site`, `auth_disabled`).
  forbidden,

  /// 429 `too_many_attempts`: this address is blocked for failing too often;
  /// [NudoApiException.retryAfter] says for how long.
  tooManyAttempts,

  /// 404 (`not_found`, `no_project`); [ErrorBody.entity] and [ErrorBody.reference] say what
  /// was looked up.
  notFound,

  /// 409 (`ambiguous`, `nested_project`, `path_taken`, `project_exists`,
  /// `label_exists`, `dependency_cycle`).
  conflict,

  /// 400, 413 or 422: the server refused the request (`invalid`, `invalid_code`,
  /// `control_character`, ...); [ErrorBody.reason] and [ErrorBody.args] say why, when the
  /// reason has a name.
  invalid,

  /// The server's API level is lower than the one the call needs (ADR 0051);
  /// [NudoApiException.have] and [NudoApiException.need] are the levels.
  serverTooOld,

  /// The answer is not what the API says it is: a body that does not decode, or a status
  /// no route has (a proxy's page, for one).
  badResponse,

  /// 5xx: the server failed.
  server,
}

/// Every failure of the client. It is a [DioException], so the transport details stay at
/// hand, with a [kind] to switch on instead of the status.
class NudoApiException extends DioException {
  NudoApiException({
    required super.requestOptions,
    required this.kind,
    super.response,
    super.error,
    super.stackTrace,
    this.body,
    this.retryAfter,
    this.have,
    this.need,
    String? message,
  }) : super(message: message ?? kind.name);

  final NudoApiExceptionKind kind;

  /// The error body of nudod; `null` when the answer had none or was not nudod's (a
  /// proxy's page), and for failures without an answer.
  final ErrorBody? body;

  /// The `code` of [body], for programs; `null` without a body.
  String? get code => body?.code;

  /// The HTTP status, when there was an answer.
  int? get statusCode => response?.statusCode;

  /// How long to wait, for a [NudoApiExceptionKind.tooManyAttempts].
  final Duration? retryAfter;

  /// The API level the server speaks, for a [NudoApiExceptionKind.serverTooOld].
  final int? have;

  /// The API level the call needs, for a [NudoApiExceptionKind.serverTooOld].
  final int? need;

  @override
  String toString() =>
      'NudoApiException(${kind.name}${statusCode != null ? ', $statusCode' : ''}'
      '${code != null ? ', $code' : ''}${body != null ? ': ${body!.error}' : ''})';
}
