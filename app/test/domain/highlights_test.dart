import 'dart:async';

import 'package:fake_async/fake_async.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo/domain/providers/app_startup_provider.dart';
import 'package:nudo/domain/providers/highlights_provider.dart';
import 'package:nudo/domain/providers/live_sync.dart';
import 'package:nudo/domain/providers/tasks_snapshot.dart';
import 'package:nudo/domain/providers/today_provider.dart';
import 'package:nudo/infrastructure/nudo_client_factory.dart';
import 'package:nudo/services/storage.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;

import '../support/fakes.dart';

LiveTaskChanged _change(String id, [ChangeKind kind = ChangeKind.updated]) =>
    LiveTaskChanged(id: TaskId(id), projectId: const ProjectId('p1'), kind: kind);

const _a = TaskId('a');
const _b = TaskId('b');

/// Long enough for the debounce to fire.
const _debounce = Duration(milliseconds: 300);

void main() {
  late MockNudoApi api;
  late StreamController<LiveEvent> events;

  setUpAll(() {
    registerFallbackValue(const TaskFilter());
    registerFallbackValue(const ProjectsQuery());
  });

  setUp(() {
    api = MockNudoApi();
    when(() => api.projects(any()))
        .thenAnswer((_) async => [aProject('inbox', kind: ProjectKind.inbox)]);
    when(() => api.tasks(any())).thenAnswer((_) async => []);
  });

  /// Runs [body] on a fake clock over a paired app that has loaded its tasks and follows
  /// the live stream.
  void follow(void Function(FakeAsync async, ProviderContainer container) body) {
    fakeAsync((async) {
      events = StreamController<LiveEvent>.broadcast();
      final client = FakeClient(api, stream: () => events.stream);
      final container = ProviderContainer(
        overrides: [
          storageServiceProvider.overrideWithValue(FakeStorage(aPairing)),
          nudoClientFactoryProvider.overrideWithValue((_) => client),
          clockProvider.overrideWithValue(() => DateTime(2026, 11, 28, 10)),
        ],
      );
      unawaited(container.read(appStartupProvider.future));
      async.flushMicrotasks();
      // The pages that show the snapshot keep it alive.
      container
        ..listen(tasksSnapshotProvider, (_, _) {})
        ..listen(highlightsProvider, (_, _) {})
        ..listen(connectionStateProvider, (_, _) {});
      async.flushMicrotasks();

      body(async, container);

      container.dispose();
      expect(async.pendingTimers.where((t) => t.duration == highlightTime), isEmpty);
    });
  }

  void announce(FakeAsync async, LiveEvent event) {
    events.add(event);
    async.flushMicrotasks();
  }

  test('a task stands out once the reload is in, and not before', () {
    follow((async, container) {
      final answer = Completer<List<Task>>();
      when(() => api.tasks(any())).thenAnswer((_) => answer.future);

      announce(async, _change('a'));
      expect(container.read(highlightsProvider), isEmpty);
      async.elapse(_debounce);
      expect(container.read(highlightsProvider), isEmpty);

      answer.complete([]);
      async.flushMicrotasks();
      expect(container.read(highlightsProvider), {_a});
    });
  });

  test('it lasts 5 seconds, counted again from another change of the same task', () {
    follow((async, container) {
      announce(async, _change('a', ChangeKind.created));
      announce(async, _change('b'));
      async.elapse(_debounce);
      expect(container.read(highlightsProvider), {_a, _b});

      async.elapse(const Duration(seconds: 3));
      announce(async, _change('a'));
      async
        ..elapse(_debounce)
        ..elapse(const Duration(milliseconds: 1700));
      expect(container.read(highlightsProvider), {_a});

      async.elapse(const Duration(milliseconds: 3299));
      expect(container.read(highlightsProvider), {_a});
      async.elapse(const Duration(milliseconds: 1));
      expect(container.read(highlightsProvider), isEmpty);
    });
  });

  test('a deleted task does not stand out', () {
    follow((async, container) {
      announce(async, _change('a', ChangeKind.deleted));
      async.elapse(_debounce);

      expect(container.read(highlightsProvider), isEmpty);
    });
  });

  test('after a failed reload the change waits for the next one', () {
    follow((async, container) {
      when(() => api.tasks(any())).thenAnswer((_) async => throw Exception('offline'));
      announce(async, _change('a'));
      async.elapse(_debounce);
      expect(container.read(tasksSnapshotProvider).hasError, isTrue);
      expect(container.read(highlightsProvider), isEmpty);

      when(() => api.tasks(any())).thenAnswer((_) async => []);
      announce(async, const LiveChanged());
      async.elapse(_debounce);
      expect(container.read(highlightsProvider), {_a});
    });
  });

  test('a superseded reload shows nothing, and the one that replaces it shows all', () {
    follow((async, container) {
      final answers = <Completer<List<Task>>>[];
      when(() => api.tasks(any())).thenAnswer((_) {
        answers.add(Completer());
        return answers.last.future;
      });

      announce(async, _change('a'));
      async.elapse(_debounce);
      announce(async, _change('b'));
      async.elapse(_debounce);
      expect(answers, hasLength(2));

      answers.first.complete([]);
      async.flushMicrotasks();
      expect(container.read(highlightsProvider), isEmpty);

      answers.last.complete([]);
      async.flushMicrotasks();
      expect(container.read(highlightsProvider), {_a, _b});
    });
  });

  test('a change that arrives during a reload waits for the next one', () {
    follow((async, container) {
      final answer = Completer<List<Task>>();
      when(() => api.tasks(any())).thenAnswer((_) => answer.future);
      announce(async, _change('a'));
      async.elapse(_debounce);

      announce(async, _change('b'));
      when(() => api.tasks(any())).thenAnswer((_) async => []);
      answer.complete([]);
      async.flushMicrotasks();
      expect(container.read(highlightsProvider), {_a});

      async.elapse(_debounce);
      expect(container.read(highlightsProvider), {_a, _b});
    });
  });

  test('a reload of its own, as after a write here, highlights nothing', () {
    follow((async, container) {
      unawaited(container.read(tasksSnapshotProvider.notifier).reloadTasks());
      async.flushMicrotasks();

      expect(container.read(highlightsProvider), isEmpty);
    });
  });

  test('a load that rebuilds the snapshot shows what was waiting', () {
    follow((async, container) {
      announce(async, _change('a'));
      container.invalidate(tasksSnapshotProvider);
      async.elapse(Duration.zero);

      expect(container.read(highlightsProvider), {_a});
      async.elapse(_debounce);
    });
  });

  test('unpairing forgets what stands out and what was waiting', () {
    follow((async, container) {
      announce(async, _change('a'));
      async.elapse(_debounce);
      announce(async, _change('b'));

      unawaited(container.read(appStartupProvider.notifier).unpair());
      async.flushMicrotasks();

      expect(container.read(highlightsProvider), isEmpty);
      container.read(highlightsProvider.notifier).loaded(1000);
      expect(container.read(highlightsProvider), isEmpty);
    });
  });
}
