import 'dart:convert';

import 'package:flutter_secure_storage/flutter_secure_storage.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo/domain/app_settings.dart';
import 'package:nudo/domain/last_view.dart';
import 'package:nudo/domain/view_settings.dart';
import 'package:nudo/services/storage.dart';
import 'package:nudo_api/nudo_api.dart' show ProjectId, TaskId;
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

  test('the settings are saved, and unpairing keeps them', () async {
    SharedPreferences.setMockInitialValues({installedKey: true});
    expect(await storage().appSettings(), const AppSettings());

    await storage().setAppSettings(const AppSettings(theme: ThemeChoice.light));
    await storage().deletePairing();

    expect(await storage().appSettings(), const AppSettings(theme: ThemeChoice.light));
  });

  test('the last version whose news were seen is saved, and unpairing keeps it', () async {
    SharedPreferences.setMockInitialValues({installedKey: true});
    expect(await storage().lastNewsSeen(), isNull);

    await storage().setLastNewsSeen('1.2.0');
    await storage().deletePairing();

    expect(await storage().lastNewsSeen(), '1.2.0');
  });

  test('a saved version that is not a text is none', () async {
    SharedPreferences.setMockInitialValues({lastNewsSeenKey: 3});

    expect(await storage().lastNewsSeen(), isNull);
  });

  test('the pairing is one JSON value under one key, written once', () async {
    SharedPreferences.setMockInitialValues({installedKey: true});

    await storage().writePairing(aPairing);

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

    expect(await storage().readPairing(), aPairing);
  });

  test('nothing stored is no pairing', () async {
    SharedPreferences.setMockInitialValues({installedKey: true});
    when(() => secure.read(key: 'pairing')).thenAnswer((_) async => null);

    expect(await storage().readPairing(), isNull);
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

      expect(await storage().readPairing(), isNull, reason: raw);
    }
  });

  test('a pairing left in the Keychain by a previous install is deleted', () async {
    SharedPreferences.setMockInitialValues({});
    when(() => secure.read(key: 'pairing'))
        .thenAnswer((_) async => '{"server":"https://old.example","token":"old","device":"phone"}');

    expect(await storage().readPairing(), isNull);

    verify(() => secure.delete(key: 'pairing')).called(1);
    expect((await SharedPreferences.getInstance()).getBool(installedKey), isTrue);
    // The next start trusts what the Keychain has.
    expect(await storage().readPairing(), isNotNull);
  });

  test('a Keychain error is tried again', () async {
    SharedPreferences.setMockInitialValues({installedKey: true});
    var calls = 0;
    when(() => secure.read(key: 'pairing')).thenAnswer((_) async {
      if (++calls < 3) throw Exception('keychain is locked');
      return null;
    });

    expect(await storage().readPairing(), isNull);
    expect(calls, 3);
  });

  test('a Keychain that keeps failing is an error', () async {
    SharedPreferences.setMockInitialValues({installedKey: true});
    when(() => secure.read(key: 'pairing')).thenThrow(Exception('keychain is locked'));

    await expectLater(storage().readPairing(), throwsException);
    verify(() => secure.read(key: 'pairing')).called(3);
  });

  test('delete removes the key', () async {
    await storage().deletePairing();

    verify(() => secure.delete(key: 'pairing')).called(1);
  });

  group('the last view', () {
    test('it reads back each kind of view', () async {
      for (final view in [
        const TodayView(),
        const UpcomingView(),
        const AllView(),
        ProjectView(ProjectId('p1')),
      ]) {
        SharedPreferences.setMockInitialValues({});
        await storage().setLastView(view);

        expect(await storage().lastView(), view);
      }
    });

    test('a value that is not a view is none', () async {
      for (final raw in ['', 'nope', 'project:', 'Today']) {
        SharedPreferences.setMockInitialValues({lastViewKey: raw});

        expect(await storage().lastView(), isNull, reason: raw);
      }
    });

    test('null removes the key', () async {
      SharedPreferences.setMockInitialValues({lastViewKey: 'all'});

      await storage().setLastView(null);

      expect((await SharedPreferences.getInstance()).containsKey(lastViewKey), isFalse);
    });

    test('it does not alter the installed flag', () async {
      SharedPreferences.setMockInitialValues({});

      await storage().setLastView(const AllView());
      await storage().lastView();

      expect((await SharedPreferences.getInstance()).getBool(installedKey), isNull);
    });
  });

  group('the view settings', () {
    test('keep the folded tasks and the ids', () async {
      SharedPreferences.setMockInitialValues({});
      const settings = ViewSettings(folded: {TaskId('b'), TaskId('a')}, showIds: true);

      await storage().setViewSettings(settings);

      expect(await storage().viewSettings(), settings);
    });

    test('each filter reads back', () async {
      for (final completed in CompletedFilter.values) {
        SharedPreferences.setMockInitialValues({});
        await storage().setViewSettings(ViewSettings(completed: completed));

        expect(await storage().viewSettings(), ViewSettings(completed: completed));
      }
    });

    test('nothing stored, or what is not known, is the default', () async {
      for (final raw in [null, '', 'nope', '[]', '{}', '{"completed":"week"}', '{"completed":1}']) {
        SharedPreferences.setMockInitialValues({viewSettingsKey: ?raw});

        expect(await storage().viewSettings(), const ViewSettings(), reason: '$raw');
      }
    });
  });
}
