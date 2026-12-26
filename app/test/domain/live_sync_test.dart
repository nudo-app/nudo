import 'dart:async';

import 'package:fake_async/fake_async.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo/domain/providers/app_startup_provider.dart';
import 'package:nudo/domain/providers/highlights_provider.dart';
import 'package:nudo/domain/providers/live_sync.dart';
import 'package:nudo/domain/providers/nudo_client_provider.dart';
import 'package:nudo/domain/providers/tasks_snapshot.dart';
import 'package:nudo/domain/providers/today_provider.dart';
import 'package:nudo/domain/reload_debouncer.dart';
import 'package:nudo/domain/tasks/task_writer.dart';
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

    test('a later limit holds for its burst and no longer', () {
      fakeAsync((async) {
        var fired = 0;
        final debouncer = ReloadDebouncer(() => fired++)
          ..poke()
          ..poke(cap: const Duration(seconds: 10));

        // A poke every 200 ms never lets the 300 ms of quiet pass.
        for (var i = 0; i < 49; i++) {
          async.elapse(const Duration(milliseconds: 200));
          debouncer.poke();
        }
        expect(fired, 0);
        async.elapse(const Duration(milliseconds: 200));
        expect(fired, 1);

        for (var i = 0; i < 10; i++) {
          debouncer.poke();
          async.elapse(const Duration(milliseconds: 100));
        }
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
      registerFallbackValue(const Completion());
      registerFallbackValue(const TaskId('t1'));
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

    const task = TaskId('t1');
    const changed = LiveTaskChanged(
      id: task,
      projectId: ProjectId('p1'),
      kind: ChangeKind.updated,
      replayed: true,
    );

    /// Runs [body] over a connected app whose tasks are loaded, on a fake clock.
    void connected(void Function(FakeAsync async, void Function(LiveEvent) announce) body) {
      fakeAsync((async) {
        unawaited(container.read(appStartupProvider.future));
        async.flushMicrotasks();
        container
          ..listen(tasksSnapshotProvider, (_, _) {})
          ..listen(highlightsProvider, (_, _) {})
          ..listen(connectionStateProvider, (_, _) {});
        async.flushMicrotasks();
        void announce(LiveEvent event) {
          events.add(event);
          async.flushMicrotasks();
        }

        announce(const LiveConnected());
        announce(const LiveChanged());
        async.elapse(const Duration(seconds: 1));
        clearInteractions(api);

        body(async, announce);

        container.dispose();
      });
    }

    void background(FakeAsync async) {
      container.read(liveActiveProvider.notifier).set(false);
      async.elapse(Duration.zero);
    }

    void foreground(FakeAsync async) {
      container.read(liveActiveProvider.notifier).set(true);
      async.elapse(Duration.zero);
    }

    int reloads() => verify(() => api.tasks(any())).callCount;

    void expectNoReload() => verifyNever(() => api.tasks(any()));

    test('coming back with nothing changed does not reload', () {
      connected((async, announce) {
        background(async);
        foreground(async);
        announce(const LiveConnected(resumed: true));
        async.elapse(const Duration(seconds: 11));

        expect(container.read(connectionStateProvider), ServerLink.online);
        expectNoReload();
      });
    });

    test('a change whose reload the background dropped is loaded on coming back', () {
      connected((async, announce) {
        announce(changed);
        background(async);
        async.elapse(const Duration(seconds: 11));
        expectNoReload();

        foreground(async);
        announce(const LiveConnected(resumed: true));
        async.elapse(const Duration(seconds: 1));

        expect(reloads(), 1);
        expect(container.read(highlightsProvider), {task});
      });
    });

    test('a reload that failed is tried again on coming back', () {
      connected((async, announce) {
        when(() => api.tasks(any())).thenAnswer((_) async => throw Exception('no network'));
        announce(const LiveChanged());
        async.elapse(const Duration(seconds: 1));
        expect(reloads(), 1);
        when(() => api.tasks(any())).thenAnswer((_) async => []);

        background(async);
        foreground(async);
        announce(const LiveConnected(resumed: true));
        async.elapse(const Duration(seconds: 1));

        expect(reloads(), 1);
      });
    });

    test('a reload under way when the app comes back is done again', () {
      connected((async, announce) {
        final answer = Completer<List<Task>>();
        when(() => api.tasks(any())).thenAnswer((_) => answer.future);
        announce(const LiveChanged());
        async.elapse(const Duration(seconds: 1));
        background(async);
        foreground(async);
        announce(const LiveConnected(resumed: true));
        async.elapse(const Duration(seconds: 1));

        expect(reloads(), 2);
        answer.complete([]);
      });
    });

    test('with a project of someone else it reloads, as losing it is no event', () {
      when(() => api.projects(any())).thenAnswer(
        (_) async => [
          aProject('inbox', kind: ProjectKind.inbox),
          aProject('shared').copyWith(role: Role.editor),
        ],
      );
      connected((async, announce) {
        background(async);
        foreground(async);
        announce(const LiveConnected(resumed: true));
        async.elapse(const Duration(seconds: 1));

        expect(reloads(), 1);
      });
    });

    test('what is sent again is one reload, however long it takes', () {
      connected((async, announce) {
        background(async);
        foreground(async);
        announce(const LiveConnected(resumed: true));
        for (var i = 0; i < 40; i++) {
          announce(changed);
          async.elapse(const Duration(milliseconds: 100));
        }
        expectNoReload();
        async.elapse(const Duration(seconds: 1));

        expect(reloads(), 1);
      });
    });

    test('a write of this device during the cut is loaded but does not stand out', () {
      when(() => api.complete(task, any())).thenAnswer((_) async => aTask('t1'));
      connected((async, announce) {
        background(async);
        unawaited(container.read(taskWriterProvider.notifier).complete(task));
        async.elapse(Duration.zero);
        clearInteractions(api);

        foreground(async);
        announce(const LiveConnected(resumed: true));
        announce(changed);
        async.elapse(const Duration(seconds: 1));
        expect(reloads(), 1);
        expect(container.read(highlightsProvider), isEmpty);

        // The note is gone with its event.
        announce(changed);
        async.elapse(const Duration(seconds: 1));
        expect(container.read(highlightsProvider), {task});
        async.elapse(highlightTime);
      });
    });

    test('the writes of a selection during the cut do not stand out either', () {
      when(() => api.complete(task, any())).thenAnswer((_) async => aTask('t1'));
      connected((async, announce) {
        background(async);
        unawaited(
          container.read(taskWriterProvider.notifier).many([
            task,
          ], (api, id) => api.complete(id, const Completion())),
        );
        async.elapse(Duration.zero);

        foreground(async);
        announce(const LiveConnected(resumed: true));
        announce(changed);
        async.elapse(const Duration(seconds: 1));

        expect(container.read(highlightsProvider), isEmpty);
      });
    });

    for (final (name, lost) in <(String, List<LiveEvent>)>[
      ('a connection that is not resumed', [const LiveConnected(), const LiveChanged()]),
      ('a resync', [const LiveConnected(resumed: true), const LiveChanged(resynced: true)]),
    ]) {
      test('$name forgets the writes noted', () {
        when(() => api.complete(task, any())).thenAnswer((_) async => aTask('t1'));
        connected((async, announce) {
          background(async);
          unawaited(container.read(taskWriterProvider.notifier).complete(task));
          async.elapse(Duration.zero);

          foreground(async);
          lost.forEach(announce);
          announce(changed);
          async.elapse(const Duration(seconds: 1));

          expect(container.read(highlightsProvider), {task});
          async.elapse(highlightTime);
        });
      });
    }

    test('the client is kept in the background, and goes with the pairing', () async {
      var made = 0;
      final kept = ProviderContainer(
        overrides: [
          storageServiceProvider.overrideWithValue(FakeStorage(aPairing)),
          nudoClientFactoryProvider.overrideWithValue((_) {
            made++;
            return FakeClient(api, stream: () => events.stream);
          }),
        ],
      );
      addTearDown(kept.dispose);
      await kept.read(appStartupProvider.future);
      final listening = kept.listen(liveEventsProvider, (_, _) {});
      final first = kept.read(nudoClientProvider);
      listening.close();
      await kept.pump();

      expect(kept.read(nudoClientProvider), same(first));
      expect(made, 1);

      await kept.read(appStartupProvider.notifier).unpair();
      await kept.read(appStartupProvider.notifier).pair(aPairing);
      expect(kept.read(nudoClientProvider), isNot(same(first)));
    });
  });
}
