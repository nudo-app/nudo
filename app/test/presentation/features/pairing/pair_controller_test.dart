import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo/domain/providers/app_startup_provider.dart';
import 'package:nudo/infrastructure/nudo_client_factory.dart';
import 'package:nudo/presentation/features/pairing/pair_controller.dart';
import 'package:nudo/services/storage.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;

import '../../../support/fakes.dart';

void main() {
  late MockNudoClient client;
  late MockNudoApi api;
  late FakeStorage storage;
  late List<NudoApiSettings> settings;

  setUpAll(() => registerFallbackValue(const PairRequest(code: '')));

  setUp(() {
    client = MockNudoClient();
    api = MockNudoApi();
    storage = FakeStorage();
    settings = [];
    when(() => client.api).thenReturn(api);
    when(() => client.requireApiVersion(any())).thenAnswer((_) async {});
    when(() => api.pair(any()))
        .thenAnswer((_) async => const Paired(token: 'secret', device: 'phone'));
  });

  ProviderContainer containerFor({bool allowHttp = true}) {
    final container = ProviderContainer(
      overrides: [
        storageServiceProvider.overrideWithValue(storage),
        allowInsecureHttpProvider.overrideWithValue(allowHttp),
        nudoClientFactoryProvider.overrideWithValue((s) {
          settings.add(s);
          return client;
        }),
      ],
    );
    addTearDown(container.dispose);
    // The controller is auto-disposed: keep it alive for the length of the test.
    container.listen(pairControllerProvider, (_, _) {});
    return container;
  }

  Future<PairState> pair(
    ProviderContainer container, {
    String url = 'https://nudo.example/',
    String code = 'abcd-efgh',
  }) async {
    await container.read(appStartupProvider.future);
    await container.read(pairControllerProvider.notifier).pair(serverUrl: url, code: code);
    return container.read(pairControllerProvider);
  }

  test(
    'pairing checks the API level, redeems the normalized code and stores the pairing',
    () async {
      final container = containerFor();

      final state = await pair(container);

      expect(state, isA<PairIdle>());
      verify(() => client.requireApiVersion(14)).called(1);
      final request = verify(() => api.pair(captureAny())).captured.single as PairRequest;
      expect(request.code, 'ABCDEFGH');
      expect(settings.single.baseUrl, 'https://nudo.example');
      expect(await settings.single.tokenProvider(), isNull);
      expect(storage.pairing, aPairing);
      expect(storage.writes, 1);
      expect(container.read(appStartupProvider).value?.pairing, aPairing);
    },
  );

  test('the API level is checked before the code is redeemed', () async {
    when(() => client.requireApiVersion(any()))
        .thenThrow(apiFailure(NudoApiExceptionKind.serverTooOld, have: 2, need: 3));
    final container = containerFor();

    final state = await pair(container);

    expect(
      state,
      isA<PairFailed>().having(
        (f) => (f.error as NudoApiException).kind,
        'kind',
        NudoApiExceptionKind.serverTooOld,
      ),
    );
    verifyNever(() => api.pair(any()));
    expect(storage.writes, 0);
  });

  group('a failure of the server is left in the state and stores nothing', () {
    final failures = {
      'invalid_code': apiFailure(
        NudoApiExceptionKind.invalid,
        body: const ErrorBody(error: 'invalid code', code: 'invalid_code'),
      ),
      'too_many_attempts': apiFailure(
        NudoApiExceptionKind.tooManyAttempts,
        retryAfter: const Duration(minutes: 5),
      ),
      'unreachable': apiFailure(NudoApiExceptionKind.unreachable),
      'timeout': apiFailure(NudoApiExceptionKind.timeout),
      'bad response': apiFailure(NudoApiExceptionKind.badResponse),
    };
    for (final MapEntry(:key, :value) in failures.entries) {
      test(key, () async {
        when(() => api.pair(any())).thenThrow(value);
        final container = containerFor();

        final state = await pair(container);

        expect(state, isA<PairFailed>().having((f) => f.error, 'error', same(value)));
        expect(storage.writes, 0);
        expect(container.read(appStartupProvider).value?.pairing, isNull);
      });
    }
  });

  group('what cannot be sent is refused before any request', () {
    final inputs = {
      'a URL that is not http or https': ('nudo.example', 'abcd-efgh', PairInputError.invalidUrl),
      'a URL with a query': ('https://nudo.example/?a=1', 'abcd-efgh', PairInputError.invalidUrl),
      'http in a release build': ('http://nudo.example', 'abcd-efgh', PairInputError.insecureUrl),
      'an empty code': ('https://nudo.example', ' - ', PairInputError.emptyCode),
    };
    for (final MapEntry(:key, value: (url, code, expected)) in inputs.entries) {
      test(key, () async {
        final container = containerFor(allowHttp: false);

        final state = await pair(container, url: url, code: code);

        expect(state, isA<PairFailed>().having((f) => f.error, 'error', expected));
        verifyNever(() => client.requireApiVersion(any()));
      });
    }
  });

  test('http is accepted where the build allows it', () async {
    final container = containerFor();

    final state = await pair(container, url: 'http://127.0.0.1:7878');

    expect(state, isA<PairIdle>());
    expect(settings.single.baseUrl, 'http://127.0.0.1:7878');
  });

  test('a storage that fails to write leaves the user on the pairing page', () async {
    final container = containerFor();
    await container.read(appStartupProvider.future);
    storage.failWith = StateError('keychain');

    await container
        .read(pairControllerProvider.notifier)
        .pair(serverUrl: 'https://nudo.example', code: 'abcd-efgh');

    expect(container.read(pairControllerProvider), isA<PairFailed>());
    expect(container.read(appStartupProvider).value?.pairing, isNull);
  });

  test('reset clears an error', () async {
    final container = containerFor();
    await pair(container, url: 'nope');
    expect(container.read(pairControllerProvider), isA<PairFailed>());

    container.read(pairControllerProvider.notifier).reset();

    expect(container.read(pairControllerProvider), isA<PairIdle>());
  });
}
