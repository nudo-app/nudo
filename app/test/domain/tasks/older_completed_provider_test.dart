import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo/domain/providers/app_startup_provider.dart';
import 'package:nudo/domain/providers/nudo_client_provider.dart';
import 'package:nudo/domain/providers/tasks_snapshot.dart';
import 'package:nudo/domain/providers/today_provider.dart';
import 'package:nudo/domain/tasks/older_completed_provider.dart';
import 'package:nudo/services/storage.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;

import '../../support/fakes.dart';

void main() {
  const project = ProjectId('p1');
  final now = DateTime(2026, 11, 28, 10);
  final old = aTask('old', completedAt: DateTime.utc(2026, 11, 20));

  late MockNudoApi api;
  late ProviderContainer container;

  setUp(() async {
    registerFallbackValue(const TaskFilter());
    registerFallbackValue(const ProjectsQuery());
    api = MockNudoApi();
    when(() => api.projects(any()))
        .thenAnswer((_) async => [aProject('inbox', kind: ProjectKind.inbox)]);
    when(() => api.tasks(any())).thenAnswer((_) async => [old]);
    when(() => api.countTasks(any()))
        .thenAnswer((_) async => const TaskCount(total: 150, byProject: {}));
    container = ProviderContainer(
      overrides: [
        nudoClientProvider.overrideWithValue(FakeClient(api)),
        storageServiceProvider.overrideWithValue(FakeStorage(aPairing)),
        clockProvider.overrideWithValue(() => now),
      ],
    );
    addTearDown(container.dispose);
    // A reload needs a pairing.
    await container.read(appStartupProvider.future);
  });

  /// The filters of the calls for the older tasks since the last time.
  List<TaskFilter> asked() =>
      verify(() => api.tasks(captureAny())).captured
          .cast<TaskFilter>()
          .where((filter) => filter.status == StatusFilter.completed)
          .toList();

  /// With the snapshot already loaded, as when a list shows.
  Future<OlderCompleted> read([ProjectId? of]) async {
    container.listen(tasksSnapshotProvider, (_, _) {});
    await container.read(tasksSnapshotProvider.future);
    container.listen(olderCompletedProvider(of), (_, _) {});
    return container.read(olderCompletedProvider(of).future);
  }

  test('asks for nothing until it is watched', () async {
    container.listen(tasksSnapshotProvider, (_, _) {});
    await container.read(tasksSnapshotProvider.future);

    expect(asked(), isEmpty);
    verifyNever(() => api.countTasks(any()));
  });

  test('asks for the completed ones before the cut of the snapshot, and counts them', () async {
    final older = await read(project);

    expect(older.tasks, [old]);
    expect(older.total, 150);
    expect(older.left, 149);
    final filter = asked().single;
    expect(filter.completedBefore, completedCut(now));
    expect(filter.completedBefore, DateTime(2026, 11, 27).toUtc());
    expect(filter.projectId, project);
    expect(filter.limit, olderPageSize);
    final counted = verify(() => api.countTasks(captureAny())).captured.single as TaskFilter;
    expect(counted, filter.copyWith(limit: null));
  });

  test('loading more asks for a longer page and keeps what is shown meanwhile', () async {
    await read();
    asked();
    final answer = Completer<List<Task>>();
    when(() => api.tasks(any())).thenAnswer((_) => answer.future);

    container.read(olderCompletedLimitProvider(null).notifier).loadMore();
    final loading = container.read(olderCompletedProvider(null));
    expect(loading.isLoading, isTrue);
    expect(loading.value?.tasks, [old]);

    final older = aTask('older', completedAt: DateTime.utc(2026, 11, 10));
    answer.complete([old, older]);
    final next = await container.read(olderCompletedProvider(null).future);

    expect(next.tasks, [old, older]);
    final filter = asked().single;
    expect(filter.limit, olderPageSize * 2);
    expect(filter.projectId, isNull);
  });

  test('asks again when the snapshot reloads', () async {
    await read();
    asked();

    await container.read(tasksSnapshotProvider.notifier).reloadTasks();
    await container.read(olderCompletedProvider(null).future);

    expect(asked(), hasLength(1));
  });

  test('a failure is in the state, with what was there, and it can be asked again', () async {
    await read();
    when(() => api.tasks(any()))
        .thenAnswer((_) async => throw apiFailure(NudoApiExceptionKind.unreachable));

    container.read(olderCompletedLimitProvider(null).notifier).loadMore();
    await expectLater(
      container.read(olderCompletedProvider(null).future),
      throwsA(isA<NudoApiException>()),
    );
    final failed = container.read(olderCompletedProvider(null));
    expect(failed.hasError, isTrue);
    expect(failed.value?.tasks, [old]);

    when(() => api.tasks(any())).thenAnswer((_) async => [old]);
    container.invalidate(olderCompletedProvider(null));
    final older = await container.read(olderCompletedProvider(null).future);
    expect(older.tasks, [old]);
    expect(container.read(olderCompletedProvider(null)).hasError, isFalse);
  });
}
