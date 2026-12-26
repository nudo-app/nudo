import 'package:flutter_test/flutter_test.dart';
import 'package:nudo/domain/tasks/undo.dart';
import 'package:nudo_api/nudo_api.dart';

import '../../support/fakes.dart';

void main() {
  const id = TaskId('t1');
  final done = DateTime.utc(2026, 11, 27, 9);
  final before = aTask(
    't1',
    project: 'p1',
    parent: 't9',
    due: const LocalDate(2026, 11, 28),
    time: const LocalTime(9, 0),
    completedAt: done,
  );

  test('completion puts back the time the task had', () {
    final undo = undoBetween(UndoField.completion, before, before.copyWith(completedAt: null));

    expect(undo, isA<UndoDone>().having((u) => u.completedAt, 'completedAt', done));
  });

  test('the due date carries the date and the time', () {
    final after = before.copyWith(dueTime: const LocalTime(10, 30));

    expect(
      undoBetween(UndoField.due, before, after),
      isA<UndoDue>()
          .having((u) => u.id, 'id', id)
          .having((u) => u.date, 'date', const LocalDate(2026, 11, 28))
          .having((u) => u.time, 'time', const LocalTime(9, 0)),
    );
  });

  test('the project and the parent put back the ones before', () {
    expect(
      undoBetween(UndoField.project, before, before.copyWith(projectId: const ProjectId('p2'))),
      isA<UndoMoved>().having((u) => u.project, 'project', const ProjectId('p1')),
    );
    expect(
      undoBetween(UndoField.parent, before, before.copyWith(parentId: null)),
      isA<UndoReparented>().having((u) => u.parent, 'parent', const TaskId('t9')),
    );
  });

  test('a field that did not move gives nothing, whatever else changed meanwhile', () {
    final after = before.copyWith(title: 'Renamed elsewhere', stage: 'ready');

    for (final field in UndoField.values) {
      expect(undoBetween(field, before, after), isNull, reason: field.name);
    }
    expect(undoLabels(before, after, ['docs']), isNull);
  });

  test('labels count only the ones asked for, ignoring case', () {
    final stale = before.copyWith(labels: [aLabel('Bug'), aLabel('old')]);
    // `old` was taken off and `theirs` put on by another session.
    final after = before.copyWith(labels: [aLabel('docs'), aLabel('theirs')]);

    final undo = undoLabels(stale, after, ['bug', ' DOCS ']);

    expect(undo?.add, ['Bug']);
    expect(undo?.remove, ['docs']);
  });

  test('a label checked and unchecked again gives nothing', () {
    expect(undoLabels(before, before, ['docs']), isNull);
  });
}
