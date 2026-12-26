import 'dart:math';

import 'package:dio/dio.dart';
import 'package:retrofit/retrofit.dart' show ParseErrorLogger;

import 'events.dart';
import 'interceptors/exception_converter_interceptor.dart';
import 'interceptors/headers_interceptor.dart';
import 'nudo_api.dart';
import 'nudo_api_exception.dart';
import 'settings.dart';
import 'wire/wire.dart';

/// How long to wait for the server to accept the connection.
const _connectTimeout = Duration(seconds: 10);

/// How long to wait for the server's answer to a request.
const _receiveTimeout = Duration(seconds: 30);

/// The Dio that talks to nudod: [NudoApiSettings.baseUrl], then [HeadersInterceptor] and
/// [ExceptionConverterInterceptor] (every failure is a [NudoApiException]). The app passes its
/// native [adapter], which also streams `/events`; without one Dio uses its own.
Dio createNudoDio(NudoApiSettings settings, {HttpClientAdapter? adapter}) {
  final dio = Dio(
    BaseOptions(
      baseUrl: settings.baseUrl,
      connectTimeout: _connectTimeout,
      receiveTimeout: _receiveTimeout,
      sendTimeout: _receiveTimeout,
      responseType: ResponseType.json,
    ),
  );
  if (adapter != null) dio.httpClientAdapter = adapter;
  dio.interceptors.addAll([HeadersInterceptor(settings), ExceptionConverterInterceptor(settings)]);
  return dio;
}

/// The client of nudod: the routes ([api]), the check of the server's API level and the
/// stream of events, over one Dio.
class NudoClient {
  NudoClient(NudoApiSettings settings, {HttpClientAdapter? adapter})
    : this.withDio(settings, createNudoDio(settings, adapter: adapter));

  /// For a Dio already built with [createNudoDio].
  NudoClient.withDio(this.settings, this.dio)
    : api = NudoApi(dio, errorLogger: const _BadResponseLogger());

  final NudoApiSettings settings;
  final Dio dio;
  final NudoApi api;

  int? _apiVersion;

  /// Of this server: it goes away with the client.
  final _eventCursor = EventCursor();

  /// `GET /health`, keeping the level it says for [requireApiVersion]: the server may have
  /// been updated since it was last asked.
  Future<Health> health() async {
    final health = await api.health();
    _apiVersion = health.apiVersion;
    return health;
  }

  /// Throws a [NudoApiExceptionKind.serverTooOld] unless the server speaks API level [needed]
  /// or later (ADR 0051). A route an older server does not have would answer a 404
  /// `not_found`, which looks like a task that does not exist, so a call that needs a newer
  /// route checks first. It asks `/health` only if the client has no level yet: [health]
  /// renews it.
  Future<void> requireApiVersion(int needed) async {
    final have = _apiVersion ??= (await health()).apiVersion;
    if (have < needed) {
      throw NudoApiException(
        requestOptions: RequestOptions(path: '/health', baseUrl: settings.baseUrl),
        kind: NudoApiExceptionKind.serverTooOld,
        have: have,
        need: needed,
        message: 'The server speaks API level $have and this needs $needed',
      );
    }
  }

  /// The live events of the server, reconnecting by itself (see [followEvents]). Cancel the
  /// subscription to close the connection; the next one resumes where this one got to.
  Stream<LiveEvent> events({EventsPolicy policy = const EventsPolicy(), Random? random}) =>
      followEvents(
        dio,
        ownSession: settings.sessionId,
        cursor: _eventCursor,
        policy: policy,
        random: random,
      );
}

/// Retrofit rethrows what it fails to decode as it is (a `TypeError` or a
/// `FormatException`); this turns it into the [NudoApiException] of a body that is not what
/// the API says it is, because Retrofit calls the logger before it rethrows and what the logger
/// throws wins.
class _BadResponseLogger implements ParseErrorLogger {
  const _BadResponseLogger();

  @override
  void logError(
    Object error,
    StackTrace stackTrace,
    RequestOptions options, {
    Response<dynamic>? response,
  }) {
    throw NudoApiException(
      requestOptions: options,
      kind: NudoApiExceptionKind.badResponse,
      error: error,
      stackTrace: stackTrace,
      message: 'The answer is not what the API says it is: $error',
    );
  }
}
