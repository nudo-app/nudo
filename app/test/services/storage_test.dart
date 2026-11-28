import 'dart:convert';

import 'package:flutter_secure_storage/flutter_secure_storage.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo/services/storage.dart';
import 'package:shared_preferences/shared_preferences.dart';

import '../support/fakes.dart';

class MockSecure extends Mock implements FlutterSecureStorage {}

void main() {
  late MockSecure secure;

  StorageService storage() => StorageService(
    secure: secure,
    retryDelay: Duration.zero,
    preferences: SharedPreferences.getInstance,
  );

  setUp(() {
    secure = MockSecure();
    when(
      () => secure.write(
        key: any(named: 'key'),
        value: any(named: 'value'),
      ),
    ).thenAnswer((_) async {});
    when(() => secure.delete(key: any(named: 'key'))).thenAnswer((_) async {});
  });

  test('the pairing is one JSON value under one key, written once', () async {
    SharedPreferences.setMockInitialValues({installedKey: true});

    await storage().write(aPairing);

    final json =
        verify(
              () => secure.write(
                key: 'pairing',
                value: captureAny(named: 'value'),
              ),
            ).captured.single
            as String;
    expect(jsonDecode(json), {
      'server': 'https://nudo.example',
      'token': 'secret',
      'device': 'phone',
    });
    verifyNoMoreInteractions(secure);
  });

  test('it reads back what it wrote', () async {
    SharedPreferences.setMockInitialValues({installedKey: true});
    when(() => secure.read(key: 'pairing')).thenAnswer(
      (_) async => '{"server":"https://nudo.example","token":"secret","device":"phone"}',
    );

    expect(await storage().read(), aPairing);
  });

  test('nothing stored is no pairing', () async {
    SharedPreferences.setMockInitialValues({installedKey: true});
    when(() => secure.read(key: 'pairing')).thenAnswer((_) async => null);

    expect(await storage().read(), isNull);
  });

  test('a value that does not parse is no pairing', () async {
    SharedPreferences.setMockInitialValues({installedKey: true});
    for (final raw in [
      '',
      'nope',
      '[]',
      '{"server":"s"}',
      '{"server":1,"token":"t","device":"d"}',
    ]) {
      when(() => secure.read(key: 'pairing')).thenAnswer((_) async => raw);

      expect(await storage().read(), isNull, reason: raw);
    }
  });

  test('a pairing left in the Keychain by a previous install is deleted', () async {
    SharedPreferences.setMockInitialValues({});
    when(() => secure.read(key: 'pairing'))
        .thenAnswer((_) async => '{"server":"https://old.example","token":"old","device":"phone"}');

    expect(await storage().read(), isNull);

    verify(() => secure.delete(key: 'pairing')).called(1);
    expect((await SharedPreferences.getInstance()).getBool(installedKey), isTrue);
    // The next start trusts what the Keychain has.
    expect(await storage().read(), isNotNull);
  });

  test('a Keychain error is tried again', () async {
    SharedPreferences.setMockInitialValues({installedKey: true});
    var calls = 0;
    when(() => secure.read(key: 'pairing')).thenAnswer((_) async {
      if (++calls < 3) throw Exception('keychain is locked');
      return null;
    });

    expect(await storage().read(), isNull);
    expect(calls, 3);
  });

  test('a Keychain that keeps failing is an error', () async {
    SharedPreferences.setMockInitialValues({installedKey: true});
    when(() => secure.read(key: 'pairing')).thenThrow(Exception('keychain is locked'));

    await expectLater(storage().read(), throwsException);
    verify(() => secure.read(key: 'pairing')).called(3);
  });

  test('delete removes the key', () async {
    await storage().delete();

    verify(() => secure.delete(key: 'pairing')).called(1);
  });
}
