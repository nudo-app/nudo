import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo/domain/providers/app_startup_provider.dart';
import 'package:nudo/domain/providers/live_sync.dart';
import 'package:nudo/domain/providers/tasks_snapshot.dart';
import 'package:nudo/domain/providers/today_provider.dart';
import 'package:nudo/infrastructure/nudo_client_factory.dart';
import 'package:nudo/services/storage.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;

import '../support/fakes.dart';

class _Setup {
  _Setup() {
    registerFallbackValue(const TaskFilter());
    registerFallbackValue(const ProjectsQuery());
    when(() => api.projects(any()))
        .thenAnswer((_) async => [aProject('inbox', kind: ProjectKind.inbox)]);
    when(() => api.tasks(any())).thenAnswer((_) async => [aTask('a')]);
  }

  final api = MockNudoApi();
  late final client = FakeClient(api);

  Future<ProviderContainer> container() async {
    final container = ProviderContainer(
      overrides: [
        storageServiceProvider.overrideWithValue(FakeStorage(aPairing)),
        nudoClientFactoryProvider.overrideWithValue((_) => client),
        clockProvider.overrideWithValue(() => DateTime(2026, 11, 28, 10, 30)),
      ],
    );
    addTearDown(container.dispose);
    await container.read(appStartupProvider.future);
    return container;
  }
}

void main() {
  test("asks for the device's today and for the tasks completed since yesterday", () async {
    final setup = _Setup();
    final container = await setup.container();

    await container.read(tasksSnapshotProvider.future);

    final query = verify(() => setup.api.projects(captureAny())).captured.single as ProjectsQuery;
    expect(query.today, const LocalDate(2026, 11, 28));
    final filter = verify(() => setup.api.tasks(captureAny())).captured.single as TaskFilter;
    expect(filter.status, StatusFilter.all);
    expect(filter.completedSince, DateTime(2026, 11, 27).toUtc());
    expect(filter.projectId, isNull);
  });

  test('does not ask for the inbox when the projects have it', () async {
    final setup = _Setup();

    await (await setup.container()).read(tasksSnapshotProvider.future);

    verifyNever(() => setup.api.inbox());
  });

  test('adds the inbox, first, when the projects do not have it', () async {
    final setup = _Setup();
    when(() => setup.api.projects(any())).thenAnswer((_) async => [aProject('p1')]);
    final inbox = Project(
      id: const ProjectId('inbox'),
      key: 'inbox',
      name: 'Inbox',
      kind: ProjectKind.inbox,
      createdAt: DateTime.utc(2026),
      updatedAt: DateTime.utc(2026),
    );
    when(() => setup.api.inbox()).thenAnswer((_) async => inbox);

    final data = await (await setup.container()).read(tasksSnapshotProvider.future);

    expect(data.projects.map((p) => p.id.value), ['inbox', 'p1']);
    expect(data.projects.first.kind, ProjectKind.inbox);
  });

  test('a reload keeps the data while it runs and replaces it after', () async {
    final setup = _Setup();
    final container = await setup.container();
    // The pages that show the snapshot keep it alive.
    container.listen(tasksSnapshotProvider, (_, _) {});
    await container.read(tasksSnapshotProvider.future);
    final answer = Completer<List<Task>>();
    when(() => setup.api.tasks(any())).thenAnswer((_) => answer.future);

    final reload = container.read(tasksSnapshotProvider.notifier).reloadTasks();
    await Future<void>.delayed(Duration.zero);

    final during = container.read(tasksSnapshotProvider);
    expect(during.isLoading, isTrue);
    expect(during.value?.tasks.single.id.value, 'a');

    answer.complete([aTask('b')]);
    await reload;
    expect(container.read(tasksSnapshotProvider).value?.tasks.single.id.value, 'b');
  });

  test('a failed reload keeps the data and says why', () async {
    final setup = _Setup();
    final container = await setup.container();
    await container.read(tasksSnapshotProvider.future);
    final failure = apiFailure(NudoApiExceptionKind.unreachable);
    when(() => setup.api.tasks(any())).thenAnswer((_) async => throw failure);

    await container.read(tasksSnapshotProvider.notifier).reloadTasks();

    final state = container.read(tasksSnapshotProvider);
    expect(state.hasError, isTrue);
    expect(state.error, failure);
    expect(state.value?.tasks.single.id.value, 'a');
  });

  test('when reloads overlap only the last one counts', () async {
    final setup = _Setup();
    final container = await setup.container();
    await container.read(tasksSnapshotProvider.future);
    final slow = Completer<List<Task>>();
    final answers = [
      slow.future,
      Future.value([aTask('last')]),
    ];
    when(() => setup.api.tasks(any())).thenAnswer((_) => answers.removeAt(0));
    final notifier = container.read(tasksSnapshotProvider.notifier);

    final first = notifier.reloadTasks();
    await notifier.reloadTasks();
    slow.complete([aTask('first')]);
    await first;

    expect(container.read(tasksSnapshotProvider).value?.tasks.single.id.value, 'last');
  });

  test('the first load failing is an error with no data', () async {
    final setup = _Setup();
    when(() => setup.api.projects(any()))
        .thenAnswer((_) async => throw apiFailure(NudoApiExceptionKind.timeout));
    final container = await setup.container();

    await expectLater(
      container.read(tasksSnapshotProvider.future),
      throwsA(isA<NudoApiException>()),
    );

    final state = container.read(tasksSnapshotProvider);
    expect(state.hasError, isTrue);
    expect(state.hasValue, isFalse);
  });

  test('the connection is unknown until the stream says otherwise', () async {
    final container = await _Setup().container();

    expect(container.read(connectionStateProvider), ServerLink.unknown);
  });
}
