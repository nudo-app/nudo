import 'package:flutter_test/flutter_test.dart';
import 'package:nudo/domain/tasks/selection.dart';
import 'package:nudo_api/nudo_api.dart';

import '../../support/fakes.dart';

void main() {
  const a = TaskId('a');
  const b = TaskId('b');
  const c = TaskId('c');
  const d = TaskId('d');
  // b is under a, c under b; d is apart.
  final tasks = [aTask('a'), aTask('b', parent: 'a'), aTask('c', parent: 'b'), aTask('d')];
  List<String> ids(List<Task> tasks) => [for (final task in tasks) task.id.value];

  test('the marked tasks go in the order of the list, each once', () {
    expect(ids(markedTasks([...tasks, tasks.last], {d, a, const TaskId('gone')})), ['a', 'd']);
  });

  test('a marked parent takes its marked subtasks, at any depth', () {
    expect(ids(selectionRoots(tasks, {a, b, d})), ['a', 'd']);
    expect(ids(selectionRoots(tasks, {a, c})), ['a']);
    expect(ids(selectionRoots(tasks, {b, c})), ['b']);
    expect(ids(selectionRoots(tasks, {c, d})), ['c', 'd']);
  });

  test('what goes with a written task is what was marked in it', () {
    expect(markedWith(tasks, {a, c, d}, {a}), {a, c});
    expect(markedWith(tasks, {a, c, d}, {d}), {d});
    expect(markedWith(tasks, {a, c, d}, {}), isEmpty);
  });
}
