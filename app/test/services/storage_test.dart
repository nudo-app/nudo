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
    when(() => secure.read(key: any(named: 'key'))).thenAnswer((_) async => null);
  });

  test('the settings are saved, and unpairing keeps them', () async {
    SharedPreferences.setMockInitialValues({installedKey: true});
    expect(await storage().appSettings(), const AppSettings());

    await storage().setAppSettings(const AppSettings(theme: ThemeChoice.light));
    await storage().removePairing(aPairing);

    expect(await storage().appSettings(), const AppSettings(theme: ThemeChoice.light));
  });

  test('the last version whose news were seen is saved, and unpairing keeps it', () async {
    SharedPreferences.setMockInitialValues({installedKey: true});
    expect(await storage().lastNewsSeen(), isNull);

    await storage().setLastNewsSeen('1.2.0');
    await storage().removePairing(aPairing);

    expect(await storage().lastNewsSeen(), '1.2.0');
  });

  test('a saved version that is not a text is none', () async {
    SharedPreferences.setMockInitialValues({lastNewsSeenKey: 3});

    expect(await storage().lastNewsSeen(), isNull);
  });

  group('the last view', () {
    const server = 'https://nudo.example';

    test('it reads back each kind of view', () async {
      for (final view in [
        const TodayView(),
        const UpcomingView(),
        const AllView(),
        ProjectView(ProjectId('p1')),
      ]) {
        SharedPreferences.setMockInitialValues({});
        await storage().setLastView(server, view);

        expect(await storage().lastView(server), view);
      }
    });

    test('a value that is not a view is none', () async {
      for (final raw in ['', 'nope', 'project:', 'Today']) {
        SharedPreferences.setMockInitialValues({'$lastViewKey:$server': raw});

        expect(await storage().lastView(server), isNull, reason: raw);
      }
    });

    test('each server has its own, whatever the case of the host or the port', () async {
      SharedPreferences.setMockInitialValues({});
      await storage().setLastView(server, const AllView());
      await storage().setLastView('https://other.example', const UpcomingView());

      expect(await storage().lastView('https://NUDO.example:443/'), const AllView());
      expect(await storage().lastView('https://other.example'), const UpcomingView());
      expect(await storage().lastView('https://third.example'), isNull);
    });

    test('null removes the key', () async {
      SharedPreferences.setMockInitialValues({'$lastViewKey:$server': 'all'});

      await storage().setLastView(server, null);

      expect((await SharedPreferences.getInstance()).getKeys(), isEmpty);
    });

    test('it does not alter the installed flag', () async {
      SharedPreferences.setMockInitialValues({});

      await storage().setLastView(server, const AllView());
      await storage().lastView(server);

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
