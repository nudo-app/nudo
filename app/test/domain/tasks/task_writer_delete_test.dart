import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo/domain/providers/app_startup_provider.dart';
import 'package:nudo/domain/providers/tasks_snapshot.dart';
import 'package:nudo/domain/providers/today_provider.dart';
import 'package:nudo/domain/tasks/pending_writes_provider.dart';
import 'package:nudo/domain/tasks/task_writer.dart';
import 'package:nudo/infrastructure/nudo_client_factory.dart';
import 'package:nudo/services/storage.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;

import '../../support/fakes.dart';

const _id = TaskId('0194a000-0000-7000-8000-000000000001');

class _Setup {
  _Setup() {
    registerFallbackValue(const TaskFilter());
    registerFallbackValue(const ProjectsQuery());
    registerFallbackValue(_id);
    when(() => api.projects(any()))
        .thenAnswer((_) async => [aProject('inbox', kind: ProjectKind.inbox)]);
    when(() => api.tasks(any())).thenAnswer((_) async => const []);
    when(() => api.deleteTask(any())).thenAnswer((_) async {});
    when(() => api.restore(any())).thenAnswer((_) async => aTask('t1'));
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
    await container.read(tasksSnapshotProvider.future);
    clearInteractions(api);
    return container;
  }
}

void main() {
  test('deletes and reloads after', () async {
    final setup = _Setup();
    final container = await setup.container();

    await container.read(taskWriterProvider.notifier).delete(_id);

    verifyInOrder([() => setup.api.deleteTask(_id), () => setup.api.tasks(any())]);
  });

  test('restores with the full id and reloads after', () async {
    final setup = _Setup();
    final container = await setup.container();

    await container.read(taskWriterProvider.notifier).restore(_id);

    verifyInOrder([() => setup.api.restore(_id), () => setup.api.tasks(any())]);
  });

  test('the id is pending while the delete is on its way', () async {
    final setup = _Setup();
    final container = await setup.container();
    final answer = Completer<void>();
    when(() => setup.api.deleteTask(any())).thenAnswer((_) => answer.future);

    final done = container.read(taskWriterProvider.notifier).delete(_id);
    await Future<void>.delayed(Duration.zero);
    expect(container.read(pendingWritesProvider), {_id});

    answer.complete();
    await done;
    expect(container.read(pendingWritesProvider), isEmpty);
  });

  test('a failed delete is thrown and does not reload', () async {
    final setup = _Setup();
    final container = await setup.container();
    final failure = apiFailure(NudoApiExceptionKind.unreachable);
    when(() => setup.api.deleteTask(any())).thenAnswer((_) async => throw failure);

    await expectLater(container.read(taskWriterProvider.notifier).delete(_id), throwsA(failure));

    verifyNever(() => setup.api.tasks(any()));
  });

  test('restore not_found is thrown, and the snapshot is reloaded', () async {
    final setup = _Setup();
    final container = await setup.container();
    final failure = apiFailure(
      NudoApiExceptionKind.notFound,
      body: const ErrorBody(error: 'Task not found', code: 'not_found', entity: 'task'),
    );
    when(() => setup.api.restore(any())).thenAnswer((_) async => throw failure);

    await expectLater(container.read(taskWriterProvider.notifier).restore(_id), throwsA(failure));

    verify(() => setup.api.tasks(any())).called(1);
  });
}
