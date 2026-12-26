import 'package:flutter_test/flutter_test.dart';
import 'package:nudo/domain/tasks/task_refs.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;

import '../../support/fakes.dart';

void main() {
  const self = TaskId('5e1f00');
  final tasks = [aTask('5e1f00'), aTask('abc123'), aTask('44862a'), aTask('decade')];

  Map<String, TaskId> refs(String text, [List<Task>? loaded]) =>
      taskRefs(text, loaded ?? tasks, self).ids;

  test('finds the short ids of loaded tasks around punctuation', () {
    expect(refs('See #44862a, (abc123) and `decade`; éabc123é.'), {
      '44862a': const TaskId('44862a'),
      'abc123': const TaskId('abc123'),
      'decade': const TaskId('decade'),
    });
  });

  test('leaves a word that no loaded task has', () {
    expect(refs('a decade ago', [aTask('abc123')]), isEmpty);
  });

  test('leaves what is part of a longer word, a UUID or a git SHA', () {
    expect(
      refs(
        'xabc123 abc123x abc123_ _abc123 ABC123 '
        '01a2af6e-ef0d-7704-8b7a-ff9a9aabc123 9f8e7d6c5b4a3f2e1d0cabc123abc1230f9e8d7c',
      ),
      isEmpty,
    );
  });

  test('gives a repeated short id once', () {
    expect(refs('abc123 and abc123'), {'abc123': const TaskId('abc123')});
  });

  test('leaves the short id of the task itself', () {
    expect(refs('this is 5e1f00'), isEmpty);
  });

  test('leaves a short id that two tasks have, also if one is the task itself', () {
    final twins = [
      ...tasks,
      aTask('t2').copyWith(shortId: 'abc123'),
      aTask('t3').copyWith(shortId: '5e1f00'),
    ];
    expect(refs('abc123 5e1f00 44862a', twins), {'44862a': const TaskId('44862a')});
  });

  test('is equal when the links are', () {
    expect(taskRefs('abc123', tasks, self), taskRefs('and abc123 again', tasks, self));
    expect(
      taskRefs('abc123', tasks, self).hashCode,
      taskRefs('and abc123 again', tasks, self).hashCode,
    );
    expect(taskRefs('abc123', tasks, self), isNot(taskRefs('44862a', tasks, self)));
  });
}
