import 'package:flutter_test/flutter_test.dart';
import 'package:nudo/domain/task_tree.dart';
import 'package:nudo_api/nudo_api.dart';

import '../support/fakes.dart';

void main() {
  /// `a` has `b` (with `c` and `d`) and `e` (with `f`); `c` has `g`, which gets no line.
  final row = taskRow(
    aTask('a'),
    childrenByParent([
      aTask('b', parent: 'a'),
      aTask('c', parent: 'b'),
      aTask('d', parent: 'b'),
      aTask('e', parent: 'a'),
      aTask('f', parent: 'e'),
      aTask('g', parent: 'c'),
    ]),
    const LocalDate(2026, 11, 28),
  );

  List<String> visible(Set<String> folded) => [
    for (final line in visibleSubtasks(row, {for (final id in folded) TaskId(id)}))
      line.task.id.value,
  ];

  test('with nothing folded every line is drawn', () {
    expect(visible({}), ['b', 'c', 'd', 'e', 'f']);
  });

  test('a folded root has no line', () {
    expect(visible({'a'}), isEmpty);
  });

  test('a folded subtask hides what hangs from it and not its siblings', () {
    expect(visible({'b'}), ['b', 'e', 'f']);
    expect(visible({'e'}), ['b', 'c', 'd', 'e']);
  });

  test('folded inside folded stays hidden, and what is folded below changes nothing else', () {
    expect(visible({'a', 'b'}), isEmpty);
    expect(visible({'b', 'e'}), ['b', 'e']);
    expect(visible({'c', 'x'}), ['b', 'c', 'd', 'e', 'f']);
  });
}
