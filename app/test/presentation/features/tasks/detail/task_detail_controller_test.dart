import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo/domain/providers/app_startup_provider.dart';
import 'package:nudo/domain/providers/tasks_snapshot.dart';
import 'package:nudo/domain/providers/today_provider.dart';
import 'package:nudo/infrastructure/nudo_client_factory.dart';
import 'package:nudo/presentation/features/tasks/detail/task_detail_controller.dart';
import 'package:nudo/services/storage.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;

import '../../../../support/fakes.dart';

const _id = TaskId('t1');

void main() {
  final api = MockNudoApi();

  Future<ProviderContainer> container() async {
    registerFallbackValue(const TaskFilter());
    registerFallbackValue(const ProjectsQuery());
    registerFallbackValue(const TaskPatch());
    when(() => api.projects(any()))
        .thenAnswer((_) async => [aProject('inbox', kind: ProjectKind.inbox)]);
    when(() => api.tasks(any())).thenAnswer((_) async => const []);
    when(() => api.task(any()))
        .thenAnswer((_) async => aTask('t1', title: 'Buy milk').copyWith(notesMd: 'Notes'));
    when(() => api.editTask(any(), any())).thenAnswer((_) async => aTask('t1'));
    final container = ProviderContainer(
      overrides: [
        storageServiceProvider.overrideWithValue(FakeStorage(aPairing)),
        nudoClientFactoryProvider.overrideWithValue((_) => FakeClient(api)),
        clockProvider.overrideWithValue(() => DateTime(2026, 11, 28, 10, 30)),
      ],
    );
    addTearDown(container.dispose);
    await container.read(appStartupProvider.future);
    await container.read(tasksSnapshotProvider.future);
    await container.read(taskDetailControllerProvider(_id).future);
    clearInteractions(api);
    return container;
  }

  Future<TaskPatch> saved(ProviderContainer c, {String? title, String? notes}) async {
    await c.read(taskDetailControllerProvider(_id).notifier).save(title: title, notes: notes);
    final patch = verify(() => api.editTask('t1', captureAny())).captured.single as TaskPatch;
    clearInteractions(api);
    return patch;
  }

  test('the patch carries only the changed fields', () async {
    final c = await container();

    final both = await saved(c, title: 'Buy oat milk', notes: 'Notes');
    expect(both.title, 'Buy oat milk');
    expect(both.notesMd, isNull);
    expect(both.toJson().keys, unorderedEquals(['title', 'add_labels', 'remove_labels']));

    final notes = await saved(c, title: 'Buy milk', notes: 'New notes');
    expect(notes.title, isNull);
    expect(notes.notesMd, 'New notes');
  });

  test('a title that is empty or unchanged after trimming is not sent', () async {
    final c = await container();

    await c.read(taskDetailControllerProvider(_id).notifier).save(title: '  ', notes: 'Notes');
    await c.read(taskDetailControllerProvider(_id).notifier).save(title: ' Buy milk ');

    verifyNever(() => api.editTask(any(), any()));
  });

  test('the task is read again when the snapshot reloads', () async {
    final c = await container();
    when(() => api.task(any())).thenAnswer((_) async => aTask('t1', title: 'Renamed'));

    await c.read(tasksSnapshotProvider.notifier).reloadTasks();
    final task = await c.read(taskDetailControllerProvider(_id).future);

    expect(task.title, 'Renamed');
  });
}
