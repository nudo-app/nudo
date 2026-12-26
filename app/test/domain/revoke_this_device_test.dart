import 'package:flutter_test/flutter_test.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo/domain/revoke_this_device.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;

import '../support/fakes.dart';

void main() {
  late MockNudoApi api;

  setUp(() {
    api = MockNudoApi();
    when(() => api.revokeDevice(any())).thenAnswer((_) async {});
  });

  void devices(List<Device> devices) => when(() => api.devices()).thenAnswer((_) async => devices);

  test('revokes the current device and no other', () async {
    devices([aDevice('other'), aDevice('mine', current: true), aDevice('third')]);

    await revokeThisDevice(api);

    verify(() => api.revokeDevice('mine')).called(1);
    verifyNever(() => api.revokeDevice(any(that: isNot('mine'))));
  });

  for (final (name, list) in [
    ('no device is current', [aDevice('other')]),
    ('two are current', [aDevice('a', current: true), aDevice('b', current: true)]),
    ('the current one has no id', [aDevice('', current: true)]),
  ]) {
    test('revokes nothing when $name', () async {
      devices(list);

      await expectLater(revokeThisDevice(api), throwsA(isA<NoCurrentDevice>()));

      verifyNever(() => api.revokeDevice(any()));
    });
  }

  for (final kind in [NudoApiExceptionKind.sessionRevoked, NudoApiExceptionKind.unauthorized]) {
    test('a 401 halfway (${kind.name}) means there is no session left', () async {
      devices([aDevice('mine', current: true)]);
      when(() => api.revokeDevice(any())).thenThrow(apiFailure(kind));

      await revokeThisDevice(api);
    });
  }

  test('any other failure is thrown', () async {
    when(() => api.devices()).thenThrow(apiFailure(NudoApiExceptionKind.unreachable));

    await expectLater(revokeThisDevice(api), throwsA(isA<NudoApiException>()));
  });
}
