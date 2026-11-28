import 'dart:math';

import 'package:material_ui/material_ui.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo/app.dart';
import 'package:nudo/domain/pairing.dart';
import 'package:nudo/domain/providers/app_startup_provider.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/infrastructure/nudo_client_factory.dart';
import 'package:nudo/presentation/features/tasks/today_page.dart';
import 'package:nudo/presentation/features/pairing/handle_scan.dart';
import 'package:nudo/presentation/features/pairing/pair_controller.dart';
import 'package:nudo/presentation/features/pairing/pair_page.dart';
import 'package:nudo/presentation/features/pairing/qr_scanner.dart';
import 'package:nudo/services/storage.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;
import 'package:patrol_finders/patrol_finders.dart';

import '../../../support/fakes.dart';

const _validQr = 'nudo://pair?server=https%3A%2F%2Fnudo.example&code=abcd-efgh';

/// Stands in for the camera: a button per thing the camera can see.
Widget _fakeCamera(
  BuildContext context, {
  required ValueChanged<String> onRead,
  required VoidCallback onUnavailable,
}) => Column(
  children: [
    TextButton(
      key: const Key('read-valid'),
      onPressed: () => onRead(_validQr),
      child: const Text('valid'),
    ),
    TextButton(
      key: const Key('read-other'),
      onPressed: () => onRead('https://example.com'),
      child: const Text('other'),
    ),
    TextButton(
      key: const Key('camera-denied'),
      onPressed: onUnavailable,
      child: const Text('denied'),
    ),
  ],
);

void main() {
  late MockNudoClient client;
  late MockNudoApi api;
  late FakeStorage storage;

  setUpAll(() async {
    registerFallbackValue(const PairRequest(code: ''));
    registerFallbackValue(const TaskFilter());
    registerFallbackValue(const ProjectsQuery());
    registerFallbackValue(const EventsPolicy());
    registerFallbackValue(Random());
    await AppLocale.en.build();
    await AppLocale.es.build();
  });

  setUp(() {
    LocaleSettings.setLocaleSync(AppLocale.en);
    client = MockNudoClient();
    api = MockNudoApi();
    storage = FakeStorage();
    when(() => client.api).thenReturn(api);
    when(() => client.requireApiVersion(any())).thenAnswer((_) async {});
    // Entering the app opens Today, which loads the tasks and follows the live stream.
    when(() => api.projects(any())).thenAnswer((_) async => []);
    when(() => api.inbox()).thenAnswer(
      (_) async => Project(
        id: const ProjectId('inbox'),
        key: 'inbox',
        name: 'Inbox',
        kind: ProjectKind.inbox,
        createdAt: DateTime.utc(2026),
        updatedAt: DateTime.utc(2026),
      ),
    );
    when(() => api.tasks(any())).thenAnswer((_) async => []);
    when(
      () => client.events(
        policy: any(named: 'policy'),
        random: any(named: 'random'),
      ),
    ).thenAnswer((_) => const Stream.empty());
    when(() => api.pair(any()))
        .thenAnswer((_) async => const Paired(token: 'secret', device: 'phone'));
  });

  ProviderContainer newContainer({bool allowHttp = true}) {
    final container = ProviderContainer(
      overrides: [
        storageServiceProvider.overrideWithValue(storage),
        allowInsecureHttpProvider.overrideWithValue(allowHttp),
        nudoClientFactoryProvider.overrideWithValue((_) => client),
        qrScannerProvider.overrideWithValue(_fakeCamera),
      ],
    );
    addTearDown(container.dispose);
    return container;
  }

  Future<void> pumpApp(PatrolTester $, ProviderContainer container) => $.pumpWidgetAndSettle(
    TranslationProvider(
      child: UncontrolledProviderScope(container: container, child: const NudoApp()),
    ),
  );

  Future<void> fillAndSubmit(PatrolTester $, {required String url, required String code}) async {
    await $(t.pairing.tabManual).tap();
    await $(const Key('server-field')).enterText(url);
    await $(const Key('code-field')).enterText(code);
    await $(const Key('pair-button')).tap();
  }

  group('the app starts', () {
    patrolWidgetTest('on the pairing page without a pairing', ($) async {
      await pumpApp($, newContainer());

      expect($(PairPage), findsOneWidget);
      expect($(TodayPage), findsNothing);
      expect($(const Key('session-loss')), findsNothing);
    });

    patrolWidgetTest('on the home page with a pairing', ($) async {
      storage.pairing = aPairing;

      await pumpApp($, newContainer());

      expect($(TodayPage), findsOneWidget);
      expect($(PairPage), findsNothing);
    });
  });

  group('by hand', () {
    patrolWidgetTest('a valid server and code pair the device and enter', ($) async {
      final container = newContainer();
      await pumpApp($, container);

      await fillAndSubmit($, url: 'https://nudo.example/', code: 'abcdefgh');
      await $.pumpAndSettle();

      expect($(TodayPage), findsOneWidget);
      expect(storage.pairing, aPairing);
      final request = verify(() => api.pair(captureAny())).captured.single as PairRequest;
      expect(request.code, 'ABCDEFGH');
    });

    patrolWidgetTest('the code is shown as ABCD-EFGH while it is typed', ($) async {
      await pumpApp($, newContainer());
      await $(t.pairing.tabManual).tap();

      await $(const Key('code-field')).enterText('abcdefghij');

      final field = $.tester.widget<TextField>(find.byKey(const Key('code-field')));
      expect(field.controller!.text, 'ABCD-EFGH');
    });

    patrolWidgetTest('a code the server refuses is explained', ($) async {
      when(() => api.pair(any())).thenThrow(
        apiFailure(
          NudoApiExceptionKind.invalid,
          body: const ErrorBody(error: 'invalid code', code: 'invalid_code'),
        ),
      );
      await pumpApp($, newContainer());

      await fillAndSubmit($, url: 'https://nudo.example', code: 'abcd-efgh');
      await $.pumpAndSettle();

      expect($(t.pairing.invalidCode), findsOneWidget);
      expect($(PairPage), findsOneWidget);
      expect(storage.pairing, isNull);
    });

    patrolWidgetTest('too many attempts say how long to wait', ($) async {
      when(() => api.pair(any())).thenThrow(
        apiFailure(NudoApiExceptionKind.tooManyAttempts, retryAfter: const Duration(minutes: 5)),
      );
      await pumpApp($, newContainer());

      await fillAndSubmit($, url: 'https://nudo.example', code: 'abcd-efgh');
      await $.pumpAndSettle();

      expect($(t.errors.tooManyAttemptsWait(minutes: 5)), findsOneWidget);
    });

    patrolWidgetTest('an unreachable server and a server too old are worded', ($) async {
      when(() => client.requireApiVersion(any()))
          .thenThrow(apiFailure(NudoApiExceptionKind.serverTooOld, have: 2, need: 3));
      await pumpApp($, newContainer());

      await fillAndSubmit($, url: 'https://nudo.example', code: 'abcd-efgh');
      await $.pumpAndSettle();

      expect($(t.errors.serverTooOld(have: '2', need: '3')), findsOneWidget);

      when(() => client.requireApiVersion(any()))
          .thenThrow(apiFailure(NudoApiExceptionKind.unreachable));
      await $(const Key('pair-button')).tap();
      await $.pumpAndSettle();

      expect($(t.errors.unreachable), findsOneWidget);
    });

    patrolWidgetTest('a server that is not nudo is worded', ($) async {
      when(() => api.pair(any())).thenThrow(apiFailure(NudoApiExceptionKind.badResponse));
      await pumpApp($, newContainer());

      await fillAndSubmit($, url: 'https://nudo.example', code: 'abcd-efgh');
      await $.pumpAndSettle();

      expect($(t.errors.badResponse), findsOneWidget);
    });

    patrolWidgetTest('http is refused where the build does not allow it', ($) async {
      await pumpApp($, newContainer(allowHttp: false));

      await fillAndSubmit($, url: 'http://nudo.example', code: 'abcd-efgh');
      await $.pumpAndSettle();

      expect($(t.pairing.insecureUrl), findsOneWidget);
      verifyNever(() => client.requireApiVersion(any()));
    });

    patrolWidgetTest('a URL that is not one is refused', ($) async {
      await pumpApp($, newContainer());

      await fillAndSubmit($, url: 'nudo.example', code: 'abcd-efgh');
      await $.pumpAndSettle();

      expect($(t.pairing.invalidUrl), findsOneWidget);
    });
  });

  group('scanning', () {
    patrolWidgetTest('a pairing QR pairs the device and enters', ($) async {
      await pumpApp($, newContainer());

      await $(const Key('read-valid')).tap();
      await $.pumpAndSettle();

      expect($(TodayPage), findsOneWidget);
      expect(storage.pairing, aPairing);
    });

    patrolWidgetTest('a QR that is not from nudo gets a notice and the camera stays', ($) async {
      await pumpApp($, newContainer());

      await $(const Key('read-other')).tap();

      expect($(t.pairing.notNudoQr), findsOneWidget);
      expect($(const Key('read-valid')), findsOneWidget);
      verifyNever(() => api.pair(any()));
    });

    patrolWidgetTest('a refused QR can be scanned again', ($) async {
      when(() => api.pair(any())).thenThrow(apiFailure(NudoApiExceptionKind.unreachable));
      await pumpApp($, newContainer());

      await $(const Key('read-valid')).tap();
      await $.pumpAndSettle();

      expect($(t.errors.unreachable), findsOneWidget);
      await $(t.pairing.scanAgain).tap();
      expect($(const Key('read-valid')), findsOneWidget);
    });

    patrolWidgetTest('without the camera the user is sent to type it by hand', ($) async {
      await pumpApp($, newContainer());

      await $(const Key('camera-denied')).tap();

      expect($(t.pairing.cameraUnavailable), findsOneWidget);
      await $(t.pairing.typeByHand).tap();
      await $.pumpAndSettle();
      expect($(const Key('server-field')), findsOneWidget);
    });
  });

  group('handleScan', () {
    test('reads a pairing link, with the whitespace a scanner may add', () {
      expect(
        handleScan(' $_validQr\n'),
        const PairLink(server: 'https://nudo.example', code: 'ABCDEFGH'),
      );
    });

    test('ignores any other text', () {
      for (final raw in ['', 'https://example.com', 'nudo://other?server=a&code=b', 'hello']) {
        expect(handleScan(raw), isNull, reason: raw);
      }
    });
  });

  group('a lost session', () {
    for (final (loss, text) in [
      (SessionLoss.revoked, () => t.pairing.lostRevoked),
      (SessionLoss.unknown, () => t.pairing.lostUnknown),
    ]) {
      patrolWidgetTest('${loss.name} goes back to pairing, says why and clears the pairing', (
        $,
      ) async {
        storage.pairing = aPairing;
        final container = newContainer();
        await pumpApp($, container);
        expect($(TodayPage), findsOneWidget);

        await container.read(appStartupProvider.notifier).lose(loss, token: aPairing.token);
        await $.pumpAndSettle();

        expect($(PairPage), findsOneWidget);
        expect($(TodayPage), findsNothing);
        expect($(text()), findsOneWidget);
        expect(storage.pairing, isNull);
      });
    }

    patrolWidgetTest('the user can pair again afterwards', ($) async {
      storage.pairing = aPairing;
      final container = newContainer();
      await pumpApp($, container);
      await container
          .read(appStartupProvider.notifier)
          .lose(SessionLoss.revoked, token: aPairing.token);
      await $.pumpAndSettle();

      await fillAndSubmit($, url: 'https://nudo.example', code: 'abcd-efgh');
      await $.pumpAndSettle();

      expect($(TodayPage), findsOneWidget);
      expect(storage.pairing, aPairing);
    });
  });
}
