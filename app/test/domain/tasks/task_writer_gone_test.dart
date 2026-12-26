import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo/domain/providers/app_startup_provider.dart';
import 'package:nudo/domain/tasks/task_writer.dart';
import 'package:nudo/domain/tasks/undo.dart';
import 'package:nudo/infrastructure/nudo_client_factory.dart';
import 'package:nudo/services/storage.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;

import '../../support/fakes.dart';

/// Writes of several requests still on their way when the providers go, as on a switch of
/// server.
void main() {
  const one = TaskId('one');
  const two = TaskId('two');

  setUpAll(() => registerFallbackValue(const TaskPatch()));

  final writes = <String, Future<void> Function(TaskWriter writer)>{
    'a bulk edit': (writer) => writer.editMany(const {
      one: TaskPatch(parentId: Patch.set(TaskId('p'))),
      two: TaskPatch(title: 'Two'),
    }),
    'an undo of labels': (writer) => writer.undo(
      const UndoMany([
        UndoLabels(one, add: ['a'], remove: ['b']),
        UndoLabels(two, add: ['a'], remove: ['b']),
      ]),
    ),
  };

  for (final MapEntry(key: name, value: write) in writes.entries) {
    test('$name that fails after them neither ends nor throws', () async {
      final api = MockNudoApi();
      final answer = Completer<Task>();
      when(() => api.editTask(any(), any())).thenAnswer((_) => answer.future);
      final container = ProviderContainer(
        overrides: [
          storageServiceProvider.overrideWithValue(FakeStorage(aPairing)),
          nudoClientFactoryProvider.overrideWithValue((_) => FakeClient(api)),
        ],
      );
      await container.read(appStartupProvider.future);
      var ended = false;
      Object? thrown;
      unawaited(
        write(container.read(taskWriterProvider.notifier))
            .then<void>((_) => ended = true, onError: (Object error) => thrown = error),
      );
      await pumpEventQueue();

      container.dispose();
      answer.completeError(apiFailure(NudoApiExceptionKind.unreachable));
      await pumpEventQueue();

      expect(ended, isFalse);
      expect(thrown, isNull);
    });
  }
}
