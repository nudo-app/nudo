import 'package:dio/dio.dart';
import 'package:nudo_api/nudo_api.dart';
import 'package:test/test.dart';

import 'support/fake_adapter.dart';

Future<NudoApiException> failure(
  FakeAdapter adapter, {
  String? token = 'secret',
  SessionRevokedCallback? onSessionRevoked,
}) async {
  final client = clientOver(adapter, token: token, onSessionRevoked: onSessionRevoked);
  try {
    await client.api.inbox();
  } on NudoApiException catch (error) {
    return error;
  }
  throw StateError('the call did not fail');
}

/// What the native adapters throw for a failed connection: a `ClientException` of
/// package:http, which is not a `SocketException`.
class FakeClientException implements Exception {
  @override
  String toString() => 'ClientException: Connection failed';
}

void main() {
  group('the kind of an answer', () {
    // The status and code of every error of nudod (`crates/nudod/src/error.rs`).
    final cases = <(int, String, NudoApiExceptionKind)>[
      (401, 'unauthorized', NudoApiExceptionKind.unauthorized),
      (401, 'session_revoked', NudoApiExceptionKind.sessionRevoked),
      (403, 'forbidden', NudoApiExceptionKind.forbidden),
      (403, 'auth_disabled', NudoApiExceptionKind.forbidden),
      (403, 'cross_site', NudoApiExceptionKind.forbidden),
      (400, 'invalid_code', NudoApiExceptionKind.invalid),
      (400, 'invalid', NudoApiExceptionKind.invalid),
      (400, 'control_character', NudoApiExceptionKind.invalid),
      (413, 'payload_too_large', NudoApiExceptionKind.invalid),
      (404, 'not_found', NudoApiExceptionKind.notFound),
      (404, 'no_project', NudoApiExceptionKind.notFound),
      (408, 'request_timeout', NudoApiExceptionKind.timeout),
      (409, 'ambiguous', NudoApiExceptionKind.conflict),
      (409, 'nested_project', NudoApiExceptionKind.conflict),
      (409, 'path_taken', NudoApiExceptionKind.conflict),
      (409, 'project_exists', NudoApiExceptionKind.conflict),
      (409, 'dependency_cycle', NudoApiExceptionKind.conflict),
      (429, 'too_many_attempts', NudoApiExceptionKind.tooManyAttempts),
      (405, 'method_not_allowed', NudoApiExceptionKind.badResponse),
      (500, 'internal', NudoApiExceptionKind.server),
      (500, 'backup_failed', NudoApiExceptionKind.server),
    ];
    for (final (status, code, kind) in cases) {
      test('$status $code is ${kind.name}', () async {
        final error = await failure(FakeAdapter((_) => FakeResponse.error(status, code)));
        expect(error.kind, kind);
        expect(error.statusCode, status);
        expect(error.code, code);
      });
    }
  });

  test('the error body keeps its fields', () async {
    final adapter = FakeAdapter((_) {
      return FakeResponse(
        404,
        json: {
          'error': 'no task matches abc',
          'code': 'not_found',
          'entity': 'task',
          'reference': 'abc',
        },
      );
    });
    final error = await failure(adapter);
    expect(error.body!.entity, 'task');
    expect(error.body!.reference, 'abc');
    expect(error.message, 'no task matches abc');

    final invalid = await failure(
      FakeAdapter((_) {
        return FakeResponse(
          400,
          json: {
            'error': 'too short',
            'code': 'invalid',
            'reason': 'id_too_short',
            'args': {'min': '4'},
          },
        );
      }),
    );
    expect(invalid.body!.reason, 'id_too_short');
    expect(invalid.body!.args, {'min': '4'});
  });

  test('a rate limit says how long to wait', () async {
    final error = await failure(
      FakeAdapter(
        (_) => FakeResponse.error(429, 'too_many_attempts', 'slow down', {'retry-after': '17'}),
      ),
    );
    expect(error.retryAfter, const Duration(seconds: 17));
  });

  test('an answer that is not nudod\'s falls back to the status', () async {
    final html = await failure(
      FakeAdapter((_) => FakeResponse(502, text: '<html>Bad gateway</html>')),
    );
    expect((html.kind, html.statusCode, html.body), (NudoApiExceptionKind.server, 502, null));
    final empty = await failure(FakeAdapter((_) => FakeResponse(404)));
    expect((empty.kind, empty.body), (NudoApiExceptionKind.notFound, null));
    final json = await failure(FakeAdapter((_) => FakeResponse(400, json: [1, 2])));
    expect((json.kind, json.body), (NudoApiExceptionKind.invalid, null));
  });

  group('without an answer', () {
    Future<NudoApiException> failingWith(DioExceptionType type) => failure(
      FakeAdapter(
        (request) => throw DioException(requestOptions: request.options, type: type, error: 'x'),
      ),
    );

    test('a timeout of any kind is a timeout', () async {
      for (final type in [
        DioExceptionType.connectionTimeout,
        DioExceptionType.sendTimeout,
        DioExceptionType.receiveTimeout,
      ]) {
        expect((await failingWith(type)).kind, NudoApiExceptionKind.timeout, reason: '$type');
      }
    });

    test('any exception of the adapter is an unreachable server', () async {
      final error = await failure(FakeAdapter((_) => throw FakeClientException()));
      expect(error.kind, NudoApiExceptionKind.unreachable);
      expect(error.error, isA<FakeClientException>());
    });

    test('a connection that failed is unreachable', () async {
      for (final type in [DioExceptionType.connectionError, DioExceptionType.badCertificate]) {
        expect((await failingWith(type)).kind, NudoApiExceptionKind.unreachable, reason: '$type');
      }
    });
  });

  group('onSessionRevoked', () {
    test('is told a revoked session', () async {
      final kinds = <NudoApiExceptionKind>[];
      await failure(
        FakeAdapter((_) => FakeResponse.error(401, 'session_revoked')),
        onSessionRevoked: kinds.add,
      );
      expect(kinds, [NudoApiExceptionKind.sessionRevoked]);
    });

    test('is told an unauthorized request that carried a token', () async {
      final kinds = <NudoApiExceptionKind>[];
      await failure(
        FakeAdapter((_) => FakeResponse.error(401, 'unauthorized')),
        onSessionRevoked: kinds.add,
      );
      expect(kinds, [NudoApiExceptionKind.unauthorized]);
    });

    test('is not told an unauthorized request without a token, nor other errors', () async {
      final kinds = <NudoApiExceptionKind>[];
      await failure(
        FakeAdapter((_) => FakeResponse.error(401, 'unauthorized')),
        token: null,
        onSessionRevoked: kinds.add,
      );
      await failure(
        FakeAdapter((_) => FakeResponse.error(403, 'forbidden')),
        onSessionRevoked: kinds.add,
      );
      await failure(
        FakeAdapter((_) => FakeResponse.error(500, 'internal')),
        onSessionRevoked: kinds.add,
      );
      expect(kinds, isEmpty);
    });
  });
}
