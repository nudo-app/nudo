import 'dart:async';

import 'package:fake_async/fake_async.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo/domain/providers/app_startup_provider.dart';
import 'package:nudo/domain/providers/live_sync.dart';
import 'package:nudo/domain/providers/tasks_snapshot.dart';
import 'package:nudo/domain/providers/today_provider.dart';
import 'package:nudo/domain/reload_debouncer.dart';
import 'package:nudo/infrastructure/nudo_client_factory.dart';
import 'package:nudo/services/storage.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;

import '../support/fakes.dart';

void main() {
  group('ReloadDebouncer', () {
    test('fires once, 300 ms after the last poke', () {
      fakeAsync((async) {
        var fired = 0;
        final debouncer = ReloadDebouncer(() => fired++);

        debouncer.poke();
        async.elapse(const Duration(milliseconds: 200));
        debouncer.poke();
        async.elapse(const Duration(milliseconds: 299));
        expect(fired, 0);
        async.elapse(const Duration(milliseconds: 1));
        expect(fired, 1);
        async.elapse(const Duration(seconds: 5));
        expect(fired, 1);
      });
    });

    test('a constant flow fires 1 s after the first poke', () {
      fakeAsync((async) {
        var fired = 0;
        final debouncer = ReloadDebouncer(() => fired++);

        // A poke every 100 ms never lets the 300 ms of quiet pass.
        for (var i = 0; i < 9; i++) {
          debouncer.poke();
          async.elapse(const Duration(milliseconds: 100));
        }
        expect(fired, 0);
        debouncer.poke();
        async.elapse(const Duration(milliseconds: 100));
        expect(fired, 1);
      });
    });

    test('a new burst after firing starts its own window', () {
      fakeAsync((async) {
        var fired = 0;
        final debouncer = ReloadDebouncer(() => fired++);

        debouncer.poke();
        async.elapse(const Duration(milliseconds: 300));
        debouncer.poke();
        async.elapse(const Duration(milliseconds: 300));

        expect(fired, 2);
      });
    });

    test('dispose drops what is pending', () {
      fakeAsync((async) {
        var fired = 0;
        ReloadDebouncer(() => fired++)
          ..poke()
          ..dispose();

        async.elapse(const Duration(seconds: 2));

        expect(fired, 0);
      });
    });
  });

  group('the live stream', () {
    late MockNudoApi api;
    late StreamController<LiveEvent> events;
    late FakeClient client;
    late ProviderContainer container;

    setUp(() {
      registerFallbackValue(const TaskFilter());
      registerFallbackValue(const ProjectsQuery());
      api = MockNudoApi();
      when(() => api.projects(any()))
          .thenAnswer((_) async => [aProject('inbox', kind: ProjectKind.inbox)]);
      when(() => api.tasks(any())).thenAnswer((_) async => []);
      events = StreamController<LiveEvent>.broadcast();
      client = FakeClient(api, stream: () => events.stream);
      container = ProviderContainer(
        overrides: [
          storageServiceProvider.overrideWithValue(FakeStorage(aPairing)),
          nudoClientFactoryProvider.overrideWithValue((_) => client),
          clockProvider.overrideWithValue(() => DateTime(2026, 11, 28, 10)),
        ],
      );
      addTearDown(container.dispose);
    });

    Future<void> startUp() async {
      await container.read(appStartupProvider.future);
      // The pages that show the snapshot keep it alive.
      container.listen(tasksSnapshotProvider, (_, _) {});
      await container.read(tasksSnapshotProvider.future);
      container.listen(connectionStateProvider, (_, _) {});
      await pumpEventQueue();
    }

    test('connected is online and disconnected is offline', () async {
      await startUp();
      expect(container.read(connectionStateProvider), ServerLink.unknown);

      events.add(const LiveConnected());
      await pumpEventQueue();
      expect(container.read(connectionStateProvider), ServerLink.online);

      events.add(const LiveDisconnected(OfflineReason.dropped));
      await pumpEventQueue();
      expect(container.read(connectionStateProvider), ServerLink.offline);
    });

    test('a change reloads the snapshot once after the debounce', () async {
      await startUp();
      clearInteractions(api);

      events
        ..add(const LiveChanged())
        ..add(
          const LiveTaskChanged(
            id: TaskId('t'),
            projectId: ProjectId('p'),
            kind: ChangeKind.updated,
          ),
        );
      await pumpEventQueue();
      verifyNever(() => api.tasks(any()));

      await Future<void>.delayed(const Duration(milliseconds: 350));
      verify(() => api.tasks(any())).called(1);
    });

    test('a change equal to the last one reloads too', () async {
      await startUp();
      clearInteractions(api);

      for (var change = 0; change < 2; change++) {
        events.add(const LiveChanged());
        await Future<void>.delayed(const Duration(milliseconds: 350));
      }

      verify(() => api.tasks(any())).called(2);
    });

    test('not being active closes the stream and opening it again opens a new one', () async {
      await startUp();
      expect(client.opened, 1);
      expect(events.hasListener, isTrue);

      container.read(liveActiveProvider.notifier).set(false);
      await pumpEventQueue();
      expect(events.hasListener, isFalse);
      expect(container.read(connectionStateProvider), ServerLink.unknown);

      container.read(liveActiveProvider.notifier).set(true);
      await pumpEventQueue();
      expect(events.hasListener, isTrue);
      expect(client.opened, 2);
    });
  });
}
