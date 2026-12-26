import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo/domain/providers/app_startup_provider.dart';
import 'package:nudo/domain/providers/tasks_snapshot.dart';
import 'package:nudo/domain/providers/today_provider.dart';
import 'package:nudo/domain/tasks/pending_writes_provider.dart';
import 'package:nudo/domain/tasks/task_writer.dart';
import 'package:nudo/domain/tasks/undo.dart';
import 'package:nudo/domain/view_settings.dart';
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
  FakeStorage storage = FakeStorage(aPairing);
  late final client = FakeClient(api);

  Future<ProviderContainer> container({bool loaded = true}) async {
    final container = ProviderContainer(
      overrides: [
        storageServiceProvider.overrideWithValue(storage),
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

  test('a reorder sends the neighbour and reloads', () async {
    final setup = _Setup();
    const id = TaskId('a');
    const request = ReorderRequest(after: TaskId('b'));
    when(() => setup.api.reorder(id, request)).thenAnswer((_) async => aTask('a'));
    final container = await setup.container();

    await container.read(taskWriterProvider.notifier).reorder(id, request);

    verify(() => setup.api.reorder(id, request)).called(1);
    verify(() => setup.api.tasks(any())).called(1);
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

  group('undo', () {
    const task = TaskId('t1');

    _Setup setup() {
      registerFallbackValue(const TaskPatch());
      registerFallbackValue(task);
      final setup = _Setup();
      when(() => setup.api.editTask(any(), any())).thenAnswer((_) async => aTask('t1'));
      when(() => setup.api.restore(any())).thenAnswer((_) async => aTask('t1'));
      when(() => setup.api.uncomplete(any())).thenAnswer((_) async => aTask('t1'));
      return setup;
    }

    test('sends only the field that was changed', () async {
      final fixture = setup();
      final writer = (await fixture.container()).read(taskWriterProvider.notifier);
      const date = LocalDate(2026, 11, 28);

      for (final (undo, patch) in [
        (
          const UndoDue(task, date: date, time: LocalTime(9, 0)),
          const TaskPatch(dueDate: Patch.set(date), dueTime: Patch.set(LocalTime(9, 0))),
        ),
        (
          const UndoDue(task, date: null, time: null),
          const TaskPatch(dueDate: Patch.clear(), dueTime: Patch.clear()),
        ),
        (
          const UndoMoved(task, project: ProjectId('p1')),
          const TaskPatch(projectId: ProjectId('p1')),
        ),
        (
          const UndoReparented(task, parent: TaskId('t2')),
          const TaskPatch(parentId: Patch.set(TaskId('t2'))),
        ),
        (const UndoReparented(task, parent: null), const TaskPatch(parentId: Patch.clear())),
        (
          const UndoLabels(task, add: ['bug'], remove: ['docs']),
          const TaskPatch(addLabels: ['bug'], removeLabels: ['docs']),
        ),
      ]) {
        await writer.undo(undo);

        final sent = verify(() => fixture.api.editTask('t1', captureAny())).captured.single;
        expect(sent, patch);
      }
    });

    test('several go in order, with every task pending, and reload once', () async {
      final fixture = setup();
      final container = await fixture.container();
      final pending = <Set<TaskId>>[];
      when(() => fixture.api.uncomplete(any())).thenAnswer((_) async {
        pending.add(container.read(pendingWritesProvider));
        return aTask('t2');
      });

      await container
          .read(taskWriterProvider.notifier)
          .undo(const UndoMany([UndoDeleted(task), UndoDone(TaskId('t2'), completedAt: null)]));

      verifyInOrder([
        () => fixture.api.restore(task),
        () => fixture.api.uncomplete(const TaskId('t2')),
        () => fixture.api.tasks(any()),
      ]);
      verifyNever(() => fixture.api.tasks(any()));
      expect(pending, [
        {task, const TaskId('t2')},
      ]);
      expect(container.read(pendingWritesProvider), isEmpty);
    });

    test('several stop at the first failure and reload what was reverted', () async {
      final fixture = setup();
      final container = await fixture.container();
      final failure = apiFailure(NudoApiExceptionKind.unreachable);
      when(() => fixture.api.uncomplete(any())).thenAnswer((_) async => throw failure);

      await expectLater(
        container
            .read(taskWriterProvider.notifier)
            .undo(
              const UndoMany([
                UndoDeleted(task),
                UndoDone(TaskId('t2'), completedAt: null),
                UndoMoved(TaskId('t3'), project: ProjectId('p1')),
              ]),
            ),
        throwsA(
          isA<PartialUndo>()
              .having((partial) => partial.done, 'done', 1)
              .having((partial) => partial.total, 'total', 3)
              .having((partial) => partial.error, 'error', failure),
        ),
      );

      verify(() => fixture.api.tasks(any())).called(1);
      verifyNever(() => fixture.api.editTask(any(), any()));
      expect(container.read(pendingWritesProvider), isEmpty);
    });

    test('a task that no longer exists does not keep the others from coming back', () async {
      final fixture = setup();
      final container = await fixture.container();
      final purged = apiFailure(
        NudoApiExceptionKind.notFound,
        body: const ErrorBody(code: 'not_found', error: 'not found'),
      );
      when(() => fixture.api.restore(any())).thenAnswer((invocation) async {
        if (invocation.positionalArguments.single == const TaskId('t2')) throw purged;
        return aTask('t1');
      });

      await expectLater(
        container
            .read(taskWriterProvider.notifier)
            .undo(
              const UndoMany([
                UndoDeleted(TaskId('t1')),
                UndoDeleted(TaskId('t2')),
                UndoDeleted(TaskId('t3')),
              ]),
            ),
        throwsA(
          isA<PartialUndo>()
              .having((partial) => partial.done, 'done', 2)
              .having((partial) => partial.total, 'total', 3)
              .having((partial) => partial.error, 'error', purged),
        ),
      );

      verify(() => fixture.api.restore(const TaskId('t3'))).called(1);
      verify(() => fixture.api.tasks(any())).called(1);
    });

    test('restoring a task that is not deleted does no harm', () async {
      final fixture = setup();
      final container = await fixture.container();
      when(() => fixture.api.restore(any())).thenAnswer(
        (_) async => throw apiFailure(
          NudoApiExceptionKind.invalid,
          body: const ErrorBody(code: 'invalid', error: 'task is not deleted'),
        ),
      );
      when(() => fixture.api.task(any())).thenAnswer((_) async => aTask('t1'));

      await container.read(taskWriterProvider.notifier).undo(const UndoDeleted(task));

      verify(() => fixture.api.tasks(any())).called(1);
    });

    test('a refused restore of a task that is not there is thrown', () async {
      final fixture = setup();
      final container = await fixture.container();
      final refusal = apiFailure(
        NudoApiExceptionKind.invalid,
        body: const ErrorBody(code: 'invalid', error: 'its parent task is deleted'),
      );
      when(() => fixture.api.restore(any())).thenAnswer((_) async => throw refusal);
      when(() => fixture.api.task(any()))
          .thenAnswer((_) async => throw apiFailure(NudoApiExceptionKind.notFound));

      await expectLater(
        container.read(taskWriterProvider.notifier).undo(const UndoDeleted(task)),
        throwsA(refusal),
      );
    });
  });

  group('moving a task under a folded one', () {
    const folded = ViewSettings(folded: {TaskId('p'), TaskId('q')});
    const under = TaskPatch(parentId: Patch.set(TaskId('p')));

    Future<(_Setup, ProviderContainer)> ready({FakeStorage? storage}) async {
      final setup = _Setup();
      if (storage != null) setup.storage = storage;
      setup.storage.settings = folded;
      when(() => setup.api.editTask(any(), any())).thenAnswer((_) async => aTask('t'));
      return (setup, await setup.container());
    }

    test('unfolds it and leaves the others folded', () async {
      final (setup, container) = await ready();

      await container.read(taskWriterProvider.notifier).edit(const TaskId('t'), under);

      expect(setup.storage.settings.folded, {const TaskId('q')});
    });

    test('so does undoing the move out of it', () async {
      final (setup, container) = await ready();

      await container
          .read(taskWriterProvider.notifier)
          .undo(const UndoReparented(TaskId('t'), parent: TaskId('p')));

      expect(setup.storage.settings.folded, {const TaskId('q')});
    });

    test('nothing changes without a new parent', () async {
      final (setup, container) = await ready();
      final writer = container.read(taskWriterProvider.notifier);

      await writer.edit(const TaskId('t'), const TaskPatch(parentId: Patch.clear()));
      await writer.edit(const TaskId('t'), const TaskPatch(title: 'New'));
      await writer.undo(const UndoReparented(TaskId('t'), parent: null));

      expect(setup.storage.settings, folded);
    });

    test('nothing changes when the server refuses', () async {
      final (setup, container) = await ready();
      when(() => setup.api.editTask(any(), any()))
          .thenThrow(apiFailure(NudoApiExceptionKind.invalid));

      await expectLater(
        container.read(taskWriterProvider.notifier).edit(const TaskId('t'), under),
        throwsA(isA<NudoApiException>()),
      );

      expect(setup.storage.settings, folded);
    });

    test('preferences that cannot be saved do not make the edit fail', () async {
      final (_, container) = await ready(storage: _ReadOnlyStorage());

      await container.read(taskWriterProvider.notifier).edit(const TaskId('t'), under);
    });
  });

  group('several tasks', () {
    const ids = [TaskId('a'), TaskId('b'), TaskId('c')];

    test('are written in order, all pending, and reloaded once', () async {
      final setup = _Setup();
      final container = await setup.container();
      final sent = <TaskId>[];
      final pending = <int>[];

      final written = await container.read(taskWriterProvider.notifier).many(ids, (api, id) async {
        sent.add(id);
        pending.add(container.read(pendingWritesProvider).length);
        return null;
      });

      expect(written.error, isNull);
      expect(written.done.keys, ids);
      expect(sent, ids);
      expect(pending, [3, 3, 3]);
      expect(container.read(pendingWritesProvider), isEmpty);
      verify(() => setup.api.tasks(any())).called(1);
    });

    test('stay pending until the reload has ended', () async {
      final setup = _Setup();
      final container = await setup.container();
      final reload = Completer<List<Task>>();
      when(() => setup.api.tasks(any())).thenAnswer((_) => reload.future);

      final written = container
          .read(taskWriterProvider.notifier)
          .many(ids, (api, id) async => null);
      await pumpEventQueue();

      expect(container.read(pendingWritesProvider), ids.toSet());
      reload.complete(const []);
      await written;
      expect(container.read(pendingWritesProvider), isEmpty);
    });

    test('stop at the first failure, and say what was done', () async {
      final setup = _Setup();
      final container = await setup.container();
      final failure = apiFailure(NudoApiExceptionKind.unreachable);
      final sent = <TaskId>[];

      final written = await container.read(taskWriterProvider.notifier).many(ids, (api, id) async {
        sent.add(id);
        if (id == const TaskId('b')) throw failure;
        return aTask(id.value);
      });

      expect(written.error, failure);
      expect(written.done.keys, [const TaskId('a')]);
      expect(sent, ids.take(2));
      expect(container.read(pendingWritesProvider), isEmpty);
      verify(() => setup.api.tasks(any())).called(1);
    });
  });
}

class _ReadOnlyStorage extends FakeStorage {
  _ReadOnlyStorage() : super(aPairing);

  @override
  Future<void> setViewSettings(ViewSettings settings) async => throw Exception('read only');
}
