import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nudo/domain/app_settings.dart';
import 'package:nudo/domain/last_view.dart';
import 'package:nudo/domain/pairing.dart';
import 'package:nudo/domain/providers/app_restart.dart';
import 'package:nudo/domain/providers/app_startup_provider.dart';
import 'package:nudo/domain/providers/nudo_client_provider.dart';
import 'package:nudo/domain/providers/view_settings_provider.dart';
import 'package:nudo/domain/view_settings.dart';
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

    await container
        .read(appStartupProvider.notifier)
        .lose(SessionLoss.revoked, token: aPairing.token);

    expect(storage.pairing, isNull);
    final session = container.read(appStartupProvider).value!;
    expect(session.pairing, isNull);
    expect(session.loss, SessionLoss.revoked);
  });

  for (final (name, leave) in <(String, Future<void> Function(AppStartup))>[
    ('unpairing', (notifier) => notifier.unpair()),
    ('losing the session', (notifier) => notifier.lose(SessionLoss.revoked, token: aPairing.token)),
  ]) {
    test('$name unfolds every task and keeps the other view settings', () async {
      const kept = ViewSettings(completed: CompletedFilter.all, factory: true, showIds: true);
      final storage = FakeStorage(aPairing)..settings = kept.copyWith(folded: {const TaskId('a')});
      final container = containerWith(storage);
      await container.read(appStartupProvider.future);

      await leave(container.read(appStartupProvider.notifier));

      expect(container.read(viewSettingsControllerProvider).value, kept);
      expect(storage.settings, kept);
    });
  }

  test('preferences that fail do not stop the unpairing', () async {
    final storage = _ReadOnlyStorage()..settings = const ViewSettings(folded: {TaskId('a')});
    final container = containerWith(storage);
    await container.read(appStartupProvider.future);

    await container.read(appStartupProvider.notifier).unpair();

    expect(container.read(appStartupProvider).value?.pairing, isNull);
    expect(storage.pairing, isNull);
    expect(container.read(viewSettingsControllerProvider).value?.folded, isEmpty);
  });

  test('requests that fail together lose the session once', () async {
    final storage = FakeStorage(aPairing);
    final container = containerWith(storage);
    await container.read(appStartupProvider.future);
    final notifier = container.read(appStartupProvider.notifier);

    await notifier.lose(SessionLoss.revoked, token: aPairing.token);
    await notifier.lose(SessionLoss.unknown, token: aPairing.token);

    expect(storage.deletes, 1);
    expect(container.read(appStartupProvider).value?.loss, SessionLoss.revoked);
  });

  test('a late loss with the token of an old pairing leaves the new pairing alone', () async {
    final storage = FakeStorage(aPairing);
    final container = containerWith(storage);
    await container.read(appStartupProvider.future);
    final notifier = container.read(appStartupProvider.notifier);
    final newer = Pairing(server: aPairing.server, token: 'newer-secret', device: 'phone');
    await notifier.pair(newer);

    await notifier.lose(SessionLoss.revoked, token: aPairing.token);

    expect(storage.pairing, newer);
    expect(storage.deletes, 0);
    // Entered by the providers of the next run.
    expect(container.read(appRestartProvider), 1);
  });

  test('providers that are gone hold nothing and lose nothing', () async {
    final storage = FakeStorage(aPairing);
    final container = containerWith(storage);
    await container.read(appStartupProvider.future);
    final notifier = container.read(appStartupProvider.notifier);
    expect(notifier.holds(aPairing), isTrue);

    container.dispose();
    await notifier.lose(SessionLoss.revoked, token: aPairing.token);

    expect(notifier.holds(aPairing), isFalse);
    expect(storage.pairing, aPairing);
  });

  test('the session carries the last view', () async {
    final container = containerWith(FakeStorage(aPairing, const AllView()));

    final session = await container.read(appStartupProvider.future);

    expect(session.lastView, const AllView());
  });

  test('a preferences failure keeps the pairing and opens Today', () async {
    final storage = FakeStorage(aPairing, const AllView())..failViewWith = StateError('prefs');
    final container = containerWith(storage);

    final session = await container.read(appStartupProvider.future);

    expect(session.pairing, aPairing);
    expect(session.lastView, isNull);
  });

  test('pairing clears the last view', () async {
    final storage = FakeStorage(null, const AllView());
    final container = containerWith(storage);
    await container.read(appStartupProvider.future);

    await container.read(appStartupProvider.notifier).pair(aPairing);

    expect(storage.view, isNull);
    expect(container.read(appStartupProvider).value?.lastView, isNull);
  });

  test('losing the session clears the last view', () async {
    final storage = FakeStorage(aPairing, const AllView());
    final container = containerWith(storage);
    await container.read(appStartupProvider.future);

    await container
        .read(appStartupProvider.notifier)
        .lose(SessionLoss.revoked, token: aPairing.token);

    expect(storage.view, isNull);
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

  group('unpairing', () {
    Future<(ProviderContainer, AppStartup)> paired(FakeStorage storage) async {
      final container = containerWith(storage);
      await container.read(appStartupProvider.future);
      return (container, container.read(appStartupProvider.notifier));
    }

    test('forgets the pairing and the last view, and keeps the settings', () async {
      final storage = FakeStorage(aPairing, const AllView())
        ..looks = const AppSettings(theme: ThemeChoice.dark)
        ..settings = const ViewSettings(completed: CompletedFilter.all);
      final (container, startup) = await paired(storage);

      await startup.unpair(revoke: () async {});

      expect(container.read(appStartupProvider).value?.pairing, isNull);
      expect(container.read(appStartupProvider).value?.loss, isNull);
      expect(storage.pairing, isNull);
      expect(storage.view, isNull);
      expect(storage.looks.theme, ThemeChoice.dark);
      expect(storage.settings.completed, CompletedFilter.all);
    });

    test('the 401 that revoking causes is not a lost session', () async {
      final (container, startup) = await paired(FakeStorage(aPairing));

      await startup.unpair(revoke: () => startup.lose(SessionLoss.revoked, token: aPairing.token));

      expect(container.read(appStartupProvider).value?.loss, isNull);
      expect(container.read(appStartupProvider).value?.pairing, isNull);
    });

    test('keeps the pairing if revoking fails, and a later 401 counts', () async {
      final storage = FakeStorage(aPairing);
      final (container, startup) = await paired(storage);

      await expectLater(
        startup.unpair(revoke: () async => throw StateError('offline')),
        throwsStateError,
      );
      expect(storage.pairing, aPairing);
      expect(container.read(appStartupProvider).value?.pairing, aPairing);

      await startup.lose(SessionLoss.revoked, token: aPairing.token);

      expect(container.read(appStartupProvider).value?.loss, SessionLoss.revoked);
    });
  });
}

class _ReadOnlyStorage extends FakeStorage {
  _ReadOnlyStorage() : super(aPairing);

  @override
  Future<void> setViewSettings(ViewSettings settings) async => throw Exception('read only');
}
