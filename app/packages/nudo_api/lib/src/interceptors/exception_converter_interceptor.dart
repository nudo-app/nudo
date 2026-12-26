import 'dart:async';
import 'dart:convert';

import 'package:dio/dio.dart';

import '../nudo_api_exception.dart';
import '../settings.dart';
import '../wire/error_body.dart';

/// How much of an error body is read: nudod's are a few lines.
const _maxErrorBody = 4096;

/// Turns every failed request into a [NudoApiException], and tells the app when the server
/// stops accepting its token.
class ExceptionConverterInterceptor extends Interceptor {
  ExceptionConverterInterceptor(this._settings);

  final NudoApiSettings _settings;

  @override
  Future<void> onError(DioException err, ErrorInterceptorHandler handler) async {
    if (err is NudoApiException || err.type == DioExceptionType.cancel) {
      return handler.next(err);
    }
    final converted = await convertError(err);
    if (converted.kind == NudoApiExceptionKind.sessionRevoked ||
        (converted.kind == NudoApiExceptionKind.unauthorized &&
            converted.requestOptions.headers.containsKey('Authorization'))) {
      _settings.onSessionRevoked?.call(converted.kind);
    }
    handler.next(converted);
  }
}

/// The [NudoApiException] that [err] means.
Future<NudoApiException> convertError(DioException err) async {
  final response = err.response;
  if (response == null) {
    return NudoApiException(
      requestOptions: err.requestOptions,
      kind: _withoutAnswer(err),
      error: err.error,
      stackTrace: err.stackTrace,
      message: err.message,
    );
  }
  final status = response.statusCode ?? 0;
  final body = await _errorBody(response);
  final kind = _byStatus(status, body?.code);
  return NudoApiException(
    requestOptions: err.requestOptions,
    kind: kind,
    response: response,
    error: err.error,
    stackTrace: err.stackTrace,
    body: body,
    retryAfter: kind == NudoApiExceptionKind.tooManyAttempts ? _retryAfter(response) : null,
    message: body?.error ?? err.message,
  );
}

NudoApiExceptionKind _withoutAnswer(DioException err) => switch (err.type) {
  DioExceptionType.connectionTimeout ||
  DioExceptionType.sendTimeout ||
  DioExceptionType.receiveTimeout => NudoApiExceptionKind.timeout,
  DioExceptionType.connectionError ||
  DioExceptionType.badCertificate => NudoApiExceptionKind.unreachable,
  // Whatever the adapter throws for a connection that failed is wrapped as `unknown`:
  // a `SocketException`, or the `ClientException` of package:http that the native adapters
  // rethrow (NSErrorClientException on iOS, CronetException on Android). A body that does
  // not decode never gets here: it is a `badResponse` through the `ParseErrorLogger`.
  DioExceptionType.unknown => NudoApiExceptionKind.unreachable,
  _ => NudoApiExceptionKind.badResponse,
};

NudoApiExceptionKind _byStatus(int status, String? code) {
  if (status == 401) {
    return code == 'session_revoked'
        ? NudoApiExceptionKind.sessionRevoked
        : NudoApiExceptionKind.unauthorized;
  }
  return switch (status) {
    403 => NudoApiExceptionKind.forbidden,
    404 => NudoApiExceptionKind.notFound,
    408 => NudoApiExceptionKind.timeout,
    409 => NudoApiExceptionKind.conflict,
    400 || 413 || 422 => NudoApiExceptionKind.invalid,
    429 => NudoApiExceptionKind.tooManyAttempts,
    >= 500 => NudoApiExceptionKind.server,
    _ => NudoApiExceptionKind.badResponse,
  };
}

Duration? _retryAfter(Response<dynamic> response) {
  final seconds = int.tryParse(response.headers.value('retry-after') ?? '');
  return seconds == null ? null : Duration(seconds: seconds);
}

/// The nudod error body of [response], whatever type its data was read as; `null` for
/// anything else (a proxy's page, an empty body).
Future<ErrorBody?> _errorBody(Response<dynamic> response) async {
  try {
    var data = response.data;
    if (data is ResponseBody) {
      final bytes = <int>[];
      await for (final chunk in data.stream) {
        bytes.addAll(chunk);
        if (bytes.length > _maxErrorBody) break;
      }
      data = utf8.decode(bytes, allowMalformed: true);
    }
    if (data is String) data = jsonDecode(data);
    return data is Map<String, dynamic> ? ErrorBody.fromJson(data) : null;
  } on Object {
    return null;
  }
}
