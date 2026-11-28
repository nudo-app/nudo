import 'package:dio/dio.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo/domain/pairing.dart';
import 'package:nudo/services/storage.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;

class MockNudoClient extends Mock implements NudoClient {}

class MockNudoApi extends Mock implements NudoApi {}

/// A [StorageService] that keeps the pairing in memory.
class FakeStorage extends Fake implements StorageService {
  FakeStorage([this.pairing]);

  Pairing? pairing;
  int writes = 0;
  int deletes = 0;
  Object? failWith;

  @override
  Future<Pairing?> read() async {
    if (failWith != null) throw failWith!;
    return pairing;
  }

  @override
  Future<void> write(Pairing pairing) async {
    if (failWith != null) throw failWith!;
    writes++;
    this.pairing = pairing;
  }

  @override
  Future<void> delete() async {
    deletes++;
    pairing = null;
  }
}

const aPairing = Pairing(server: 'https://nudo.example', token: 'secret', device: 'phone');

NudoApiException apiFailure(
  NudoApiExceptionKind kind, {
  ErrorBody? body,
  Duration? retryAfter,
  int? have,
  int? need,
}) => NudoApiException(
  requestOptions: RequestOptions(path: '/'),
  kind: kind,
  body: body,
  retryAfter: retryAfter,
  have: have,
  need: need,
);
