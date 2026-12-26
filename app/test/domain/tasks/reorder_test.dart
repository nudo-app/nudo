import 'package:flutter_test/flutter_test.dart';
import 'package:nudo/domain/task_tree.dart';
import 'package:nudo/domain/tasks/reorder.dart';
import 'package:nudo_api/nudo_api.dart';

import '../../support/fakes.dart';

/// Rows by name; `x<y` is a subtask of `y`, which is not among the rows.
List<TaskRow> _rows(List<String> names) => [
  for (final name in names)
    TaskRow(switch (name.split('<')) {
      [final id, final parent] => aTask(id, parent: parent),
      _ => aTask(name),
    }),
];

ReorderRequest _after(String id) => ReorderRequest(after: TaskId(id));

ReorderRequest _before(String id) => ReorderRequest(before: TaskId(id));

void main() {
  final rows = _rows(['a', 'b', 'c', 'd']);

  test('down goes after the sibling above the gap', () {
    expect(reorderRequest(rows, 0, 1), _after('b'));
    expect(reorderRequest(rows, 0, 2), _after('c'));
    expect(reorderRequest(rows, 0, 3), _after('d'));
  });

  test('up goes before the sibling below the gap', () {
    expect(reorderRequest(rows, 3, 2), _before('c'));
    expect(reorderRequest(rows, 3, 1), _before('b'));
    expect(reorderRequest(rows, 3, 0), _before('a'));
  });

  test('painted against the order of the server, after and before are swapped', () {
    expect(reorderRequest(rows, 0, 2, reversed: true), _before('c'));
    expect(reorderRequest(rows, 3, 0, reversed: true), _after('a'));
  });

  test('the same place asks for nothing', () {
    expect(reorderRequest(rows, 1, 1), isNull);
  });

  test('rows of another parent are not neighbours', () {
    final mixed = _rows(['a', 'x<p', 'b', 'y<p']);

    expect(reorderRequest(mixed, 0, 1), isNull);
    expect(reorderRequest(mixed, 0, 3), _after('b'));
    expect(reorderRequest(mixed, 2, 1), isNull);
    expect(reorderRequest(mixed, 2, 0), _before('a'));
  });

  test('moving a row leaves the others in their order', () {
    List<String> ids(List<TaskRow> rows) => [for (final row in rows) row.task.id.value];

    expect(ids(movedRows(rows, 0, 2)), ['b', 'c', 'a', 'd']);
    expect(ids(movedRows(rows, 3, 0)), ['d', 'a', 'b', 'c']);
    expect(ids(rows), ['a', 'b', 'c', 'd']);
  });
}
