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

final _v7 = RegExp(r'^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$');

class _Setup {
  _Setup() {
    registerFallbackValue(const TaskFilter());
    registerFallbackValue(const ProjectsQuery());
    registerFallbackValue(const NewTask(projectId: ProjectId('p'), title: 't'));
    when(() => api.projects(any()))
        .thenAnswer((_) async => [aProject('inbox', kind: ProjectKind.inbox)]);
    when(() => api.tasks(any())).thenAnswer((_) async => const []);
    when(() => api.addTask(any())).thenAnswer((_) async => aTask('new'));
  }

  final api = MockNudoApi();
  late final client = FakeClient(api);

  Future<ProviderContainer> container({bool loaded = true}) async {
    final container = ProviderContainer(
      overrides: [
        storageServiceProvider.overrideWithValue(FakeStorage(aPairing)),
        nudoClientFactoryProvider.overrideWithValue((_) => client),
        clockProvider.overrideWithValue(() => DateTime(2026, 11, 28, 10, 30)),
      ],
    );
    addTearDown(container.dispose);
    await container.read(appStartupProvider.future);
    if (loaded) await container.read(tasksSnapshotProvider.future);
    clearInteractions(api);
    return container;
  }
}

void main() {
  setUpAll(() => registerFallbackValue(const TaskPatch()));

  const draft = NewTask(projectId: ProjectId('p1'), title: 'Buy milk');

  test('adds with a new UUID v7 as id, whatever the draft held', () async {
    final setup = _Setup();
    final container = await setup.container();
    final writer = container.read(taskWriterProvider.notifier);

    final first = await writer.add(draft.copyWith(id: const TaskId('mine')));
    final second = await writer.add(draft);

    final sent = verify(() => setup.api.addTask(captureAny())).captured.cast<NewTask>();
    expect(sent.map((task) => task.id), [first, second]);
    expect(first.value, matches(_v7));
    expect(second, isNot(first));
    expect(sent.first.title, 'Buy milk');
    expect(sent.first.projectId, const ProjectId('p1'));
  });

  test('reloads once the server has answered, and applies nothing from the answer', () async {
    final setup = _Setup();
    final container = await setup.container();

    await container.read(taskWriterProvider.notifier).add(draft);

    verifyInOrder([() => setup.api.addTask(any()), () => setup.api.tasks(any())]);
    expect(container.read(tasksSnapshotProvider).value?.tasks, isEmpty);
  });

  test('a failure is thrown as it came and does not reload', () async {
    final setup = _Setup();
    final container = await setup.container();
    final failure = apiFailure(NudoApiExceptionKind.unreachable);
    when(() => setup.api.addTask(any())).thenAnswer((_) async => throw failure);

    await expectLater(container.read(taskWriterProvider.notifier).add(draft), throwsA(failure));

    verifyNever(() => setup.api.tasks(any()));
    expect(container.read(pendingWritesProvider), isEmpty);
  });

  test('notes that changed on the server reload the snapshot and are still thrown', () async {
    final setup = _Setup();
    final container = await setup.container();
    final failure = apiFailure(
      NudoApiExceptionKind.invalid,
      body: const ErrorBody(error: 'notes changed', code: 'notes_changed'),
    );
    when(() => setup.api.editTask(any(), any())).thenAnswer((_) async => throw failure);

    await expectLater(
      container
          .read(taskWriterProvider.notifier)
          .edit(const TaskId('t1'), const TaskPatch(notesMd: 'Mine', ifNotesHash: 'old')),
      throwsA(failure),
    );

    verify(() => setup.api.tasks(any())).called(1);
    expect(container.read(pendingWritesProvider), isEmpty);
  });

  test('an edit returns the task the server answers with', () async {
    final setup = _Setup();
    final container = await setup.container();
    final answer = aTask('t1', title: 'Saved');
    when(() => setup.api.editTask(any(), any())).thenAnswer((_) async => answer);

    final task = await container
        .read(taskWriterProvider.notifier)
        .edit(const TaskId('t1'), const TaskPatch(title: 'Saved'));

    expect(task, answer);
  });

  test('the id is pending while the request is on its way', () async {
    final setup = _Setup();
    final container = await setup.container();
    final answer = Completer<Task>();
    when(() => setup.api.addTask(any())).thenAnswer((_) => answer.future);

    final done = container.read(taskWriterProvider.notifier).add(draft);
    await Future<void>.delayed(Duration.zero);
    final sent = verify(() => setup.api.addTask(captureAny())).captured.single as NewTask;
    expect(container.read(pendingWritesProvider), {sent.id});

    answer.complete(aTask('new'));
    await done;

    expect(container.read(pendingWritesProvider), isEmpty);
  });

  test('the inbox comes from the snapshot, or from the server if it is missing', () async {
    final setup = _Setup();
    final container = await setup.container();
    final writer = container.read(taskWriterProvider.notifier);

    expect(await writer.inbox(), const ProjectId('inbox'));
    verifyNever(() => setup.api.inbox());
  });

  test('the inbox is asked of the server when the snapshot has not loaded', () async {
    final setup = _Setup();
    final container = await setup.container(loaded: false);
    when(() => setup.api.inbox()).thenAnswer(
      (_) async => Project(
        id: const ProjectId('the-inbox'),
        key: 'inbox',
        name: 'Inbox',
        kind: ProjectKind.inbox,
        createdAt: DateTime.utc(2026),
        updatedAt: DateTime.utc(2026),
      ),
    );

    expect(await container.read(taskWriterProvider.notifier).inbox(), const ProjectId('the-inbox'));
    verify(() => setup.api.inbox()).called(1);
  });

  test('adding and removing a dependency write on the task that waits and reload', () async {
    final setup = _Setup();
    final container = await setup.container();
    final writer = container.read(taskWriterProvider.notifier);
    const task = TaskId('t1');
    const other = TaskId('t2');
    final pending = <Set<TaskId>>[];
    when(() => setup.api.addDependency(task, const AddDependency(dependsOn: 't2')))
        .thenAnswer((_) async {
          pending.add(container.read(pendingWritesProvider));
          return aTask('t1');
        });
    when(() => setup.api.removeDependency(task, other)).thenAnswer((_) async {
      pending.add(container.read(pendingWritesProvider));
    });

    await writer.addDependency(task, other);
    await writer.removeDependency(task, other);

    expect(pending, [
      {task},
      {task},
    ]);
    verify(() => setup.api.tasks(any())).called(2);
  });
}
