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

const _id = TaskId('t1');

class _Setup {
  _Setup() {
    registerFallbackValue(const TaskFilter());
    registerFallbackValue(const ProjectsQuery());
    registerFallbackValue(const Completion());
    when(() => api.projects(any()))
        .thenAnswer((_) async => [aProject('inbox', kind: ProjectKind.inbox)]);
    when(() => api.tasks(any())).thenAnswer((_) async => const []);
    when(() => api.complete(any(), any())).thenAnswer((_) async => aTask('t1'));
    when(() => api.uncomplete(any())).thenAnswer((_) async => aTask('t1'));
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
  test('completes with no time, so that the server chooses it, and reloads after', () async {
    final setup = _Setup();
    final container = await setup.container();

    await container.read(taskWriterProvider.notifier).complete(_id);

    final sent = verifyInOrder([
      () => setup.api.complete(_id, captureAny()),
      () => setup.api.tasks(any()),
    ]);
    expect(sent, isNotEmpty);
    expect((sent.first.captured.single as Completion).completedAt, isNull);
  });

  test('uncompletes and reloads after', () async {
    final setup = _Setup();
    final container = await setup.container();

    await container.read(taskWriterProvider.notifier).uncomplete(_id);

    verifyInOrder([() => setup.api.uncomplete(_id), () => setup.api.tasks(any())]);
  });

  test('the undo round trip sends the previous time back', () async {
    final setup = _Setup();
    final container = await setup.container();
    final writer = container.read(taskWriterProvider.notifier);
    final before = DateTime.utc(2026, 11, 27, 18, 45);

    await writer.uncomplete(_id);
    await writer.complete(_id, at: before);

    final sent = verify(() => setup.api.complete(_id, captureAny())).captured.single;
    expect((sent as Completion).completedAt, before);
  });

  test('the id is pending while the request is on its way', () async {
    final setup = _Setup();
    final container = await setup.container();
    final answer = Completer<Task>();
    when(() => setup.api.complete(any(), any())).thenAnswer((_) => answer.future);

    final done = container.read(taskWriterProvider.notifier).complete(_id);
    await Future<void>.delayed(Duration.zero);
    expect(container.read(pendingWritesProvider), {_id});

    answer.complete(aTask('t1'));
    await done;

    expect(container.read(pendingWritesProvider), isEmpty);
  });

  test('a failure is thrown and does not reload', () async {
    final setup = _Setup();
    final container = await setup.container();
    final failure = apiFailure(NudoApiExceptionKind.unreachable);
    when(() => setup.api.complete(any(), any())).thenAnswer((_) async => throw failure);

    await expectLater(container.read(taskWriterProvider.notifier).complete(_id), throwsA(failure));

    verifyNever(() => setup.api.tasks(any()));
    expect(container.read(pendingWritesProvider), isEmpty);
  });

  test('not_found is thrown, and the snapshot is reloaded', () async {
    final setup = _Setup();
    final container = await setup.container();
    final failure = apiFailure(
      NudoApiExceptionKind.notFound,
      body: const ErrorBody(
        error: 'Task not found: t1',
        code: 'not_found',
        entity: 'task',
        reference: 't1',
      ),
    );
    when(() => setup.api.complete(any(), any())).thenAnswer((_) async => throw failure);

    await expectLater(container.read(taskWriterProvider.notifier).complete(_id), throwsA(failure));

    verify(() => setup.api.tasks(any())).called(1);
    expect(container.read(pendingWritesProvider), isEmpty);
  });
}
