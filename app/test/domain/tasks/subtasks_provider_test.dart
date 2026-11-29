import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo/domain/providers/nudo_client_provider.dart';
import 'package:nudo/domain/tasks/subtasks_provider.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;

import '../../support/fakes.dart';

void main() {
  test('asks for the subtasks of the parent, open and completed', () async {
    registerFallbackValue(const TaskFilter());
    final api = MockNudoApi();
    final child = aTask('c', parent: 'p');
    when(() => api.tasks(any())).thenAnswer((_) async => [child]);
    final container = ProviderContainer(
      overrides: [nudoClientProvider.overrideWithValue(FakeClient(api))],
    );
    addTearDown(container.dispose);

    final tasks = await container.read(subtasksProvider(const TaskId('p')).future);

    expect(tasks, [child]);
    final filter = verify(() => api.tasks(captureAny())).captured.single as TaskFilter;
    expect(filter.parentId, const TaskId('p'));
    expect(filter.status, StatusFilter.all);
  });

  test('puts them in the TUI order: open first, then the latest completed', () async {
    registerFallbackValue(const TaskFilter());
    final api = MockNudoApi();
    final old = aTask('old', parent: 'p', completedAt: DateTime.utc(2026, 11, 27));
    final first = aTask('first', parent: 'p');
    final recent = aTask('recent', parent: 'p', completedAt: DateTime.utc(2026, 11, 28));
    final second = aTask('second', parent: 'p');
    when(() => api.tasks(any())).thenAnswer((_) async => [old, first, recent, second]);
    final container = ProviderContainer(
      overrides: [nudoClientProvider.overrideWithValue(FakeClient(api))],
    );
    addTearDown(container.dispose);

    final tasks = await container.read(subtasksProvider(const TaskId('p')).future);

    expect(tasks, [first, second, recent, old]);
  });
}
