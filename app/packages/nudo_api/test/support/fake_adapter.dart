import 'dart:async';
import 'dart:convert';
import 'dart:typed_data';

import 'package:dio/dio.dart';
import 'package:nudo_api/nudo_api.dart';

/// What a [FakeAdapter] answers.
class FakeResponse {
  FakeResponse(
    this.status, {
    Object? json,
    String? text,
    this.stream,
    Map<String, String> headers = const {},
  }) : body = text ?? (json == null ? '' : jsonEncode(json)),
       headers = {...headers, if (json != null) 'content-type': 'application/json'};

  /// A nudod error body.
  FakeResponse.error(
    int status,
    String code, [
    String message = 'failed',
    Map<String, String>? headers,
  ]) : this(status, json: {'error': message, 'code': code}, headers: headers ?? const {});

  final int status;
  final String body;
  final Map<String, String> headers;

  /// A body that is sent as it is produced, for `/events`.
  final Stream<List<int>>? stream;
}

/// A request that reached the fake adapter.
class Seen {
  Seen(this.options, this.body);

  final RequestOptions options;
  final String body;

  String get method => options.method;

  /// The path and query as sent, below the base URL.
  Uri get uri => options.uri;

  String header(String name) => options.headers[name]?.toString() ?? '';
}

/// An [HttpClientAdapter] that answers from a function and remembers what it was asked.
class FakeAdapter implements HttpClientAdapter {
  FakeAdapter(this.answer);

  /// Answers with `200` and [json] for every request.
  FakeAdapter.json(Object json) : this((_) => FakeResponse(200, json: json));

  final FutureOr<FakeResponse> Function(Seen request) answer;
  final seen = <Seen>[];

  /// The requests that were cancelled while their stream was open.
  final cancelled = <Seen>[];

  @override
  Future<ResponseBody> fetch(
    RequestOptions options,
    Stream<Uint8List>? requestStream,
    Future<void>? cancelFuture,
  ) async {
    final bytes = <int>[];
    if (requestStream != null) {
      await for (final chunk in requestStream) {
        bytes.addAll(chunk);
      }
    }
    final request = Seen(options, utf8.decode(bytes));
    seen.add(request);
    final response = await answer(request);
    final source = response.stream;
    final Stream<Uint8List> stream;
    if (source == null) {
      stream = Stream.value(Uint8List.fromList(utf8.encode(response.body)));
    } else {
      // Like a real adapter, cancelling the request ends the stream with an error.
      final out = StreamController<Uint8List>();
      final subscription = source.listen(
        (chunk) => out.add(Uint8List.fromList(chunk)),
        onError: out.addError,
        onDone: out.close,
      );
      unawaited(
        cancelFuture?.then((_) {
          cancelled.add(request);
          if (out.isClosed) return;
          out.addError(DioException.requestCancelled(requestOptions: options, reason: 'test'));
          unawaited(out.close());
          unawaited(subscription.cancel());
        }),
      );
      stream = out.stream;
    }
    return ResponseBody(
      stream,
      response.status,
      headers: {
        for (final e in response.headers.entries) e.key: [e.value],
      },
    );
  }

  @override
  void close({bool force = false}) {}
}

/// A client over [adapter], for a token that is [token] (none sends no `Authorization`).
NudoClient clientOver(
  FakeAdapter adapter, {
  String baseUrl = 'https://nudo.test',
  String? token = 'secret',
  SessionRevokedCallback? onSessionRevoked,
}) => NudoClient(
  NudoApiSettings(
    baseUrl: baseUrl,
    tokenProvider: () => token,
    sessionId: '00000000-0000-7000-8000-000000000001',
    clientVersion: '1.2.3',
    onSessionRevoked: onSessionRevoked,
  ),
  adapter: adapter,
);
