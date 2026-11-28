import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nudo/domain/pairing.dart';
import 'package:nudo/domain/providers/app_startup_provider.dart';
import 'package:nudo/domain/providers/nudo_client_provider.dart';
import 'package:nudo/infrastructure/nudo_client_factory.dart';
import 'package:nudo/services/storage.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;

import '../support/fakes.dart';

void main() {
  ProviderContainer containerWith(FakeStorage storage, {NudoClientFactory? factory}) {
    final container = ProviderContainer(
      overrides: [
        storageServiceProvider.overrideWithValue(storage),
        if (factory != null) nudoClientFactoryProvider.overrideWithValue(factory),
      ],
    );
    addTearDown(container.dispose);
    return container;
  }

  test('without a stored pairing the app starts unpaired', () async {
    final container = containerWith(FakeStorage());

    final session = await container.read(appStartupProvider.future);

    expect(session.pairing, isNull);
    expect(session.loss, isNull);
  });

  test('with a stored pairing the app starts paired', () async {
    final container = containerWith(FakeStorage(aPairing));

    final session = await container.read(appStartupProvider.future);

    expect(session.pairing, aPairing);
  });

  test('a storage that cannot be read is a device that pairs again', () async {
    final storage = FakeStorage(aPairing)..failWith = StateError('keychain');
    final container = containerWith(storage);

    final session = await container.read(appStartupProvider.future);

    expect(session.pairing, isNull);
  });

  test('pairing stores the pairing and enters', () async {
    final storage = FakeStorage();
    final container = containerWith(storage);
    await container.read(appStartupProvider.future);

    await container.read(appStartupProvider.notifier).pair(aPairing);

    expect(storage.pairing, aPairing);
    expect(container.read(appStartupProvider).value?.pairing, aPairing);
  });

  test('losing the session deletes the pairing and says why', () async {
    final storage = FakeStorage(aPairing);
    final container = containerWith(storage);
    await container.read(appStartupProvider.future);

    await container.read(appStartupProvider.notifier).lose(SessionLoss.revoked);

    expect(storage.pairing, isNull);
    final session = container.read(appStartupProvider).value!;
    expect(session.pairing, isNull);
    expect(session.loss, SessionLoss.revoked);
  });

  test('requests that fail together lose the session once', () async {
    final storage = FakeStorage(aPairing);
    final container = containerWith(storage);
    await container.read(appStartupProvider.future);
    final notifier = container.read(appStartupProvider.notifier);

    await notifier.lose(SessionLoss.revoked);
    await notifier.lose(SessionLoss.unknown);

    expect(storage.deletes, 1);
    expect(container.read(appStartupProvider).value?.loss, SessionLoss.revoked);
  });

  group('the client of a paired device', () {
    late List<NudoApiSettings> settings;

    ProviderContainer paired() {
      settings = [];
      return containerWith(
        FakeStorage(aPairing),
        factory: (s) {
          settings.add(s);
          return MockNudoClient();
        },
      );
    }

    test('sends the token of the pairing to its server', () async {
      final container = paired();
      await container.read(appStartupProvider.future);

      container.read(nudoClientProvider);

      expect(settings.single.baseUrl, 'https://nudo.example');
      expect(await settings.single.tokenProvider(), 'secret');
    });

    test('a revoked session sends the device back to pairing', () async {
      final container = paired();
      await container.read(appStartupProvider.future);
      container.read(nudoClientProvider);

      settings.single.onSessionRevoked!(NudoApiExceptionKind.sessionRevoked);
      await Future<void>.delayed(Duration.zero);

      final session = container.read(appStartupProvider).value!;
      expect(session.pairing, isNull);
      expect(session.loss, SessionLoss.revoked);
    });

    test('a token the server does not know sends it back too', () async {
      final container = paired();
      await container.read(appStartupProvider.future);
      container.read(nudoClientProvider);

      settings.single.onSessionRevoked!(NudoApiExceptionKind.unauthorized);
      await Future<void>.delayed(Duration.zero);

      expect(container.read(appStartupProvider).value?.loss, SessionLoss.unknown);
    });
  });
}
