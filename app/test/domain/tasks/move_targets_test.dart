import 'package:flutter_test/flutter_test.dart';
import 'package:nudo/domain/tasks/move_targets.dart';
import 'package:nudo/domain/tasks_data.dart';
import 'package:nudo_api/nudo_api.dart';

import '../../support/fakes.dart';

/// A target as a short line: what it is, and the path under which it is shown.
String describe(MoveTarget target) => switch (target) {
  TopLevel() => 'top',
  Under(:final task, :final path) => path.isEmpty ? task.id.value : '${task.id.value} [$path]',
  ToProject(:final project) => 'project ${project.id.value}',
};

void main() {
  final projects = [aProject('p1'), aProject('p3'), aProject('p2')];

  List<String> targets(List<Task> tasks, String moved) => moveTargets(
    TasksData(projects: projects, tasks: tasks),
    tasks.singleWhere((task) => task.id.value == moved),
  ).map(describe).toList();

  test('a first-level task can go under another one or to another project, in order', () {
    final tasks = [
      aTask('a'),
      aTask('b', title: 'B'),
      aTask('b1', title: 'B one', parent: 'b'),
      aTask('c'),
      aTask('b11', parent: 'b1'),
      aTask('x', project: 'p2'),
    ];

    expect(targets(tasks, 'a'), [
      'b',
      'b1 [B]',
      'b11 [B › B one]',
      'c',
      'project p3',
      'project p2',
    ]);
  });

  test('a subtask can leave its parent but not its project, and its parent is not offered', () {
    final tasks = [
      aTask('a', title: 'A'),
      aTask('a1', parent: 'a'),
      aTask('a2', title: 'A two', parent: 'a'),
      aTask('b'),
    ];

    expect(targets(tasks, 'a1'), ['top', 'a2 [A]', 'b']);
  });

  test('what hangs from the task is left out, also under a completed one', () {
    final tasks = [
      aTask('a'),
      aTask('a1', parent: 'a', completedAt: DateTime.utc(2026, 11, 28)),
      aTask('a11', parent: 'a1'),
      aTask('b'),
    ];

    expect(targets(tasks, 'a'), ['b', 'project p3', 'project p2']);
  });

  test('what hangs from a task that the reload did not bring is left out', () {
    final done = aTask('a', completedAt: DateTime.utc(2026, 11, 1));
    final tasks = [aTask('a1', parent: 'a'), aTask('b')];

    final targets = moveTargets(TasksData(projects: projects, tasks: tasks), done);

    expect(targets.map(describe), ['b', 'project p3', 'project p2']);
  });

  test('what is known to be under the task is left out, whatever the reload shows', () {
    final task = aTask('a');
    final tasks = [task, aTask('a11', parent: 'a1'), aTask('a111', parent: 'a11'), aTask('b')];

    final targets = moveTargets(
      TasksData(projects: projects, tasks: tasks),
      task,
      below: {const TaskId('a1'), const TaskId('a11')},
    );

    expect(targets.map(describe), ['b', 'project p3', 'project p2']);
  });

  test('an open task under a completed one is offered, the completed one is not', () {
    final tasks = [
      aTask('a'),
      aTask('b', title: 'Done', completedAt: DateTime.utc(2026, 11, 28)),
      aTask('b1', parent: 'b'),
      aTask('c', parent: 'gone'),
    ];

    expect(targets(tasks, 'a'), ['b1 [Done]', 'c', 'project p3', 'project p2']);
  });

  test('a cycle of parents ends', () {
    final tasks = [
      aTask('a', parent: 'b'),
      aTask('b', parent: 'a'),
      aTask('c', parent: 'd'),
      aTask('d', parent: 'c'),
      aTask('e'),
    ];

    expect(targets(tasks, 'a'), ['top', 'e']);
  });

  test('each target has its own patch, never with a project and a parent at once', () {
    final task = aTask('t');

    expect(const TopLevel().patch, const TaskPatch(parentId: Patch.clear()));
    expect(Under(task).patch, TaskPatch(parentId: Patch.set(task.id)));
    expect(ToProject(aProject('p2')).patch, const TaskPatch(projectId: ProjectId('p2')));
  });

  group('several at once', () {
    List<String> common(List<Task> tasks, List<String> moved) => commonMoveTargets(
      TasksData(projects: projects, tasks: tasks),
      [for (final id in moved) tasks.singleWhere((task) => task.id.value == id)],
    ).map(describe).toList();

    test('first-level tasks of one project go under another task or to another project', () {
      final tasks = [aTask('a'), aTask('a1', parent: 'a'), aTask('b'), aTask('c')];

      expect(common(tasks, ['a', 'b']), ['c', 'project p3', 'project p2']);
    });

    test('subtasks of one parent lose it, or go under another task of their project', () {
      final tasks = [aTask('p'), aTask('a', parent: 'p'), aTask('b', parent: 'p'), aTask('c')];

      expect(common(tasks, ['a', 'b']), ['top', 'c']);
    });

    test('a parent that only some have is offered', () {
      final tasks = [aTask('p'), aTask('a', parent: 'p'), aTask('q'), aTask('b', parent: 'q')];

      expect(common(tasks, ['a', 'b']), ['top', 'p', 'q']);
    });

    test('a mix of levels has neither no parent nor projects', () {
      final tasks = [aTask('p'), aTask('a', parent: 'p'), aTask('b'), aTask('c')];

      expect(common(tasks, ['a', 'b']), ['p', 'c']);
    });

    test('a mix of projects offers every project and no task', () {
      final tasks = [aTask('a'), aTask('b', project: 'p2'), aTask('c')];

      expect(common(tasks, ['a', 'b']), ['project p1', 'project p3', 'project p2']);
    });

    test('a mix of projects and levels leaves nowhere, unless all are subtasks', () {
      final tasks = [
        aTask('p'),
        aTask('a', parent: 'p'),
        aTask('q', project: 'p2'),
        aTask('b', project: 'p2', parent: 'q'),
      ];

      expect(common(tasks, ['a', 'q']), isEmpty);
      expect(common(tasks, ['a', 'b']), ['top']);
      expect(common(tasks, []), isEmpty);
    });

    test('a task is at a target that would not change it', () {
      final top = aTask('a');
      final sub = aTask('b', parent: 'a');

      expect([isAt(top, const TopLevel()), isAt(sub, const TopLevel())], [true, false]);
      expect([isAt(top, Under(top)), isAt(sub, Under(top))], [false, true]);
      expect(isAt(top, ToProject(aProject('p1'))), isTrue);
      expect(isAt(top, ToProject(aProject('p2'))), isFalse);
    });
  });
}
