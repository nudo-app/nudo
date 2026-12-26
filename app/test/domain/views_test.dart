import 'package:flutter_test/flutter_test.dart';
import 'package:nudo/domain/label_filter.dart';
import 'package:nudo/domain/task_tree.dart';
import 'package:nudo/domain/tasks_data.dart';
import 'package:nudo/domain/view_settings.dart';
import 'package:nudo/domain/views.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;

import '../support/fakes.dart';

void main() {
  const today = LocalDate(2026, 11, 28);
  const yesterday = LocalDate(2026, 11, 27);
  const twoDaysAgo = LocalDate(2026, 11, 26);
  const tomorrow = LocalDate(2026, 11, 29);

  TasksData data(List<Task> tasks) => TasksData(projects: [aProject('p1')], tasks: tasks);

  Map<SectionKind, List<String>> ids(List<TaskSection> sections) => {
    for (final s in sections)
      (s.key as KindSection).kind: [for (final r in s.rows) r.task.id.value],
  };

  List<String> subtaskIds(TaskRow row) => [for (final line in row.subtasks) line.task.id.value];

  group('which completed tasks', () {
    Task done(String id, int day, {String? parent}) =>
        aTask(id, parent: parent, completedAt: DateTime(2026, 11, day, 9).toUtc());

    final loaded = [aTask('open'), done('t', 28), done('y', 27), done('stale', 26)];
    final older = [done('old', 20), done('older', 10)];

    Map<SectionKind, List<String>> all(CompletedFilter filter) =>
        ids(allView(data(loaded), today, completed: filter, older: older));

    test('today', () {
      expect(all(CompletedFilter.today), {
        SectionKind.noDate: ['open'],
        SectionKind.completedToday: ['t'],
      });
    });

    test('today and yesterday, the default', () {
      expect(all(CompletedFilter.todayAndYesterday), {
        SectionKind.noDate: ['open'],
        SectionKind.completedToday: ['t'],
        SectionKind.completedYesterday: ['y'],
      });
      expect(ids(allView(data(loaded), today)), all(CompletedFilter.todayAndYesterday));
    });

    test('all: the older ones go last, the most recent first', () {
      final sections = all(CompletedFilter.all);

      expect(sections.keys.last, SectionKind.completedOlder);
      expect(sections[SectionKind.completedOlder], ['stale', 'old', 'older']);
    });

    test('none', () {
      expect(all(CompletedFilter.none), {
        SectionKind.noDate: ['open'],
      });
    });

    test('a task that is in both places is the one of the reload', () {
      final sections = allView(
        data([aTask('again')]),
        today,
        completed: CompletedFilter.all,
        older: [done('again', 20)],
      );

      expect(ids(sections), {
        SectionKind.noDate: ['again'],
      });
    });

    test('an open child of a hidden completed task has its own row', () {
      final tasks = data([
        aTask('root'),
        done('mid', 27, parent: 'root'),
        aTask('leaf', parent: 'mid'),
      ]);

      final hidden = allView(tasks, today, completed: CompletedFilter.today).single;
      expect([for (final row in hidden.rows) row.task.id.value], ['leaf', 'root']);
      expect(hidden.rows.last.subtasks, isEmpty);

      final shown = allView(tasks, today).single.rows.single;
      expect(subtaskIds(shown), ['mid', 'leaf']);
    });

    test('an older one is drawn under its open task', () {
      final row = allView(
        data([aTask('root')]),
        today,
        completed: CompletedFilter.all,
        older: [done('child', 20, parent: 'root')],
      ).single.rows.single;

      expect(subtaskIds(row), ['child']);
    });

    test('Upcoming draws under a row only the completed ones shown', () {
      final tasks = data([aTask('root', due: tomorrow), done('child', 27, parent: 'root')]);

      TaskRow row(CompletedFilter filter) =>
          upcomingView(tasks, today, completed: filter).single.rows.single;

      expect(subtaskIds(row(CompletedFilter.todayAndYesterday)), ['child']);
      expect(subtaskIds(row(CompletedFilter.none)), isEmpty);
    });
  });

  group('the parent a row names', () {
    Map<String, String?> parents(List<TaskSection> sections) => {
      for (final s in sections)
        for (final r in s.rows) r.task.id.value: r.parent?.id.value,
    };

    test('a subtask whose parent is not in the view names it', () {
      final tasks = data([
        aTask('root'),
        aTask('due', parent: 'root', due: today),
        aTask('later', parent: 'root', due: tomorrow),
        aTask('plain', due: today),
      ]);

      expect(parents(todayView(tasks, today)), {'due': 'root', 'plain': null});
    });

    test('a subtask drawn under its parent has no row of its own', () {
      final row = allView(
        data([aTask('root'), aTask('a', parent: 'root')]),
        today,
      ).single.rows.single;

      expect(row.parent, isNull);
      expect(subtaskIds(row), ['a']);
    });

    test('a parent that is not loaded is not named', () {
      final tasks = data([aTask('a', parent: 'gone', due: today)]);

      expect(parents(todayView(tasks, today)), {'a': null});
    });

    test('a parent the view leaves out is named in every view', () {
      const bug = LabelFilter([(name: 'bug', color: '1f6feb')]);
      final root = aTask('root', due: today);
      final child = aTask('a', parent: 'root', due: tomorrow, labels: [aLabel('bug')]);
      final tasks = data([root, child]);
      final project = ProjectId('p1');

      expect(parents(upcomingView(tasks, today)), {'a': 'root'});
      expect(parents(allView(tasks, today, labels: bug)), {'a': 'root'});
      expect(parents(projectView(tasks, project, today, labels: bug)), {'a': 'root'});
    });

    test('a completed parent the view hides is named', () {
      final tasks = data([
        aTask('root', completedAt: DateTime(2026, 11, 28, 9).toUtc()),
        aTask('a', parent: 'root'),
      ]);

      expect(parents(allView(tasks, today, completed: CompletedFilter.none)), {'a': 'root'});
    });
  });

  group('subtasks of any level', () {
    test('draws three levels and counts what is open below the last', () {
      final sections = allView(
        data([
          aTask('root'),
          aTask('a', parent: 'root'),
          aTask('b', parent: 'root'),
          aTask('a1', parent: 'a'),
          aTask('a2', parent: 'a'),
          aTask('deep', parent: 'a1', due: today),
          aTask('deeper', parent: 'deep', due: yesterday, stage: 'needs-input'),
          aTask(
            'done',
            parent: 'deep',
            due: yesterday,
            completedAt: DateTime(2026, 11, 28, 9).toUtc(),
          ),
          aTask('b1', parent: 'b'),
          aTask('b2', parent: 'b1'),
        ]),
        today,
      );

      final row = sections.single.rows.single;
      expect(subtaskIds(row), ['a', 'a1', 'a2', 'b', 'b1']);
      expect(
        [for (final line in row.subtasks) line.rails],
        [
          [true],
          [true, true],
          [true, false],
          [false],
          [false, false],
        ],
      );
      expect(
        [for (final line in row.subtasks) line.below],
        [
          null,
          const HiddenBelow(open: 2, overdue: true, waiting: true),
          null,
          null,
          const HiddenBelow(open: 1, overdue: false, waiting: false),
        ],
      );
    });

    test('leaves out of the marker what has nothing open below', () {
      final sections = allView(
        data([
          aTask('root'),
          aTask('a', parent: 'root'),
          aTask('b', parent: 'a'),
          aTask('c', parent: 'b', completedAt: DateTime(2026, 11, 28, 9).toUtc()),
        ]),
        today,
      );

      expect(sections.single.rows.single.subtasks.last.below, isNull);
    });

    test('a task is a row when it fits and nothing above it does', () {
      final sections = todayView(
        data([
          aTask('grandparent', due: today),
          aTask('parent', parent: 'grandparent'),
          aTask('child', parent: 'parent', due: today),
          aTask('undated'),
          aTask('due-sub', parent: 'undated', due: today),
          aTask('under', parent: 'due-sub'),
          aTask('done-sub', parent: 'undated', completedAt: DateTime(2026, 11, 28, 9).toUtc()),
        ]),
        today,
      );

      expect(ids(sections), {
        SectionKind.today: ['grandparent', 'due-sub'],
        SectionKind.completedToday: ['done-sub'],
      });
      expect(subtaskIds(sections.first.rows.first), ['parent', 'child']);
      expect(subtaskIds(sections.first.rows.last), ['under']);
    });

    test('keeps under a task of Today its subtask without a date', () {
      final sections = todayView(
        data([aTask('parent', due: today), aTask('undated', parent: 'parent')]),
        today,
      );

      expect(subtaskIds(sections.single.rows.single), ['undated']);
    });

    test('ends on a cycle of parents', () {
      final sections = allView(
        data([aTask('a', parent: 'b'), aTask('b', parent: 'a'), aTask('c')]),
        today,
      );

      expect(ids(sections), {
        SectionKind.noDate: ['c'],
      });
      final row = taskRow(
        aTask('a', parent: 'b'),
        childrenByParent([aTask('a', parent: 'b'), aTask('b', parent: 'a')]),
        today,
      );
      expect(subtaskIds(row), ['b']);
    });
  });

  group('todayView', () {
    test('splits the open tasks due today or before into Overdue and Today', () {
      final sections = todayView(
        data([
          aTask('late', due: yesterday),
          aTask('now', due: today),
          aTask('soon', due: tomorrow),
          aTask('none'),
        ]),
        today,
      );

      expect(ids(sections), {
        SectionKind.overdue: ['late'],
        SectionKind.today: ['now'],
      });
    });

    test('adds what was completed today and yesterday, whatever its due date', () {
      final sections = todayView(
        data([
          aTask('a', completedAt: DateTime(2026, 11, 28, 0, 1).toUtc()),
          aTask('b', completedAt: DateTime(2026, 11, 27, 23, 59).toUtc(), due: tomorrow),
          aTask('c', completedAt: DateTime(2026, 11, 26, 23, 59).toUtc()),
        ]),
        today,
      );

      expect(ids(sections), {
        SectionKind.completedToday: ['a'],
        SectionKind.completedYesterday: ['b'],
      });
    });

    test("the day a task was completed is the device's, not UTC", () {
      final justAfterMidnight = DateTime(2026, 11, 28, 0, 30).toUtc();
      final justBefore = DateTime(2026, 11, 27, 23, 30).toUtc();

      final sections = todayView(
        data([
          aTask('after', completedAt: justAfterMidnight),
          aTask('before', completedAt: justBefore),
        ]),
        today,
      );

      expect(ids(sections), {
        SectionKind.completedToday: ['after'],
        SectionKind.completedYesterday: ['before'],
      });
    });

    test('leaves subtasks out of the rows and gives each its own, the open ones first', () {
      final sections = todayView(
        data([
          aTask('parent', due: today),
          aTask('done', parent: 'parent', completedAt: DateTime(2026, 11, 28, 9).toUtc()),
          aTask('open', parent: 'parent', due: today),
        ]),
        today,
      );

      expect(ids(sections), {
        SectionKind.today: ['parent'],
      });
      expect(subtaskIds(sections.single.rows.single), ['open', 'done']);
    });

    test('orders like the TUI: Overdue by date, Today in the server order', () {
      final sections = todayView(
        data([
          aTask('c', due: today, time: const LocalTime(9, 0)),
          aTask('d', due: today),
          aTask('b', due: today),
          aTask('a', due: yesterday, time: const LocalTime(18, 0)),
          aTask('f', due: twoDaysAgo),
          aTask('e', due: yesterday, time: const LocalTime(8, 0)),
        ]),
        today,
      );

      expect(ids(sections), {
        SectionKind.overdue: ['f', 'a', 'e'],
        SectionKind.today: ['c', 'd', 'b'],
      });
    });
  });

  group('upcomingView', () {
    List<(SectionKey, List<String>)> days(List<TaskSection> sections) => [
      for (final s in sections) (s.key, [for (final r in s.rows) r.task.id.value]),
    ];

    void expectDays(List<TaskSection> sections, List<(SectionKey, List<String>)> expected) {
      final actual = days(sections);
      expect([for (final (key, _) in actual) key], [for (final (key, _) in expected) key]);
      expect([for (final (_, ids) in actual) ids], [for (final (_, ids) in expected) ids]);
    }

    test('has one section per day after today, each in the server order', () {
      final sections = upcomingView(
        data([
          aTask('later', due: const LocalDate(2026, 12, 3)),
          aTask('b', due: tomorrow, time: const LocalTime(18, 0)),
          aTask('late', due: yesterday),
          aTask('now', due: today),
          aTask('none'),
          aTask('a', due: tomorrow, time: const LocalTime(9, 0)),
          aTask('done', due: tomorrow, completedAt: DateTime(2026, 11, 28, 9).toUtc()),
        ]),
        today,
      );

      expectDays(sections, [
        (const DaySection(tomorrow), ['b', 'a']),
        (const DaySection(LocalDate(2026, 12, 3)), ['later']),
      ]);
    });

    test('orders the days across a change of year', () {
      final sections = upcomingView(
        data([
          aTask('january', due: const LocalDate(2027, 1, 2)),
          aTask('new-year', due: const LocalDate(2027, 1, 1)),
          aTask('eve', due: const LocalDate(2026, 12, 31)),
        ]),
        const LocalDate(2026, 12, 31),
      );

      expectDays(sections, [
        (const DaySection(LocalDate(2027, 1, 1)), ['new-year']),
        (const DaySection(LocalDate(2027, 1, 2)), ['january']),
      ]);
    });

    test('gives a row to what fits under nothing that does, whatever its day', () {
      final sections = upcomingView(
        data([
          aTask('parent', due: tomorrow),
          aTask('child', parent: 'parent', due: const LocalDate(2026, 12, 3)),
          aTask('undated'),
          aTask('sub', parent: 'undated', due: tomorrow),
          aTask('done', completedAt: DateTime(2026, 11, 28, 9).toUtc()),
          aTask('under-done', parent: 'done', due: tomorrow),
        ]),
        today,
      );

      expectDays(sections, [
        (const DaySection(tomorrow), ['parent', 'sub', 'under-done']),
      ]);
      expect(subtaskIds(sections.single.rows.first), ['child']);
    });

    test('counts every open task after today, subtasks included', () {
      final tasks = data([
        aTask('a', due: tomorrow),
        aTask('b', parent: 'a', due: tomorrow),
        aTask('c', due: today),
        aTask('d', due: tomorrow, completedAt: DateTime(2026, 11, 28, 9).toUtc()),
      ]);

      expect(upcomingCount(tasks, today), 2);
    });
  });

  group('projectView', () {
    test('splits by date and keeps only that project', () {
      final sections = projectView(
        data([
          aTask('late', due: yesterday),
          aTask('now', due: today),
          aTask('soon', due: tomorrow),
          aTask('none'),
          aTask('other', project: 'p2', due: today),
          aTask('done', completedAt: DateTime(2026, 11, 28, 9).toUtc()),
        ]),
        const ProjectId('p1'),
        today,
      );

      expect(ids(sections), {
        SectionKind.overdue: ['late'],
        SectionKind.today: ['now'],
        SectionKind.upcoming: ['soon'],
        SectionKind.noDate: ['none'],
        SectionKind.completedToday: ['done'],
      });
    });
  });

  group('allView', () {
    test('has every project', () {
      final sections = allView(data([aTask('a'), aTask('b', project: 'p2')]), today);

      expect(ids(sections), {
        SectionKind.noDate: ['b', 'a'],
      });
    });
  });

  test('todayCounts counts the open tasks of every level', () {
    final counts = todayCounts(
      data([
        aTask('a', due: yesterday),
        aTask('b', due: today),
        aTask('parent'),
        aTask('late-sub', parent: 'parent', due: yesterday),
        aTask('now-sub', parent: 'parent', due: today),
        aTask('later', due: const LocalDate(2026, 11, 29)),
        aTask('c', due: yesterday, completedAt: DateTime(2026, 11, 28, 9).toUtc()),
        aTask(
          'done-sub',
          parent: 'parent',
          due: today,
          completedAt: DateTime(2026, 11, 28, 9).toUtc(),
        ),
      ]),
      today,
    );

    expect(counts, (open: 4, overdue: 2));
    final sections = todayView(
      data([
        aTask('parent'),
        aTask('late-sub', parent: 'parent', due: yesterday),
        aTask('now-sub', parent: 'parent', due: today),
      ]),
      today,
    );
    expect(ids(sections), {
      SectionKind.overdue: ['late-sub'],
      SectionKind.today: ['now-sub'],
    });
  });

  test('an empty reload has no sections', () {
    expect(todayView(data([]), today), isEmpty);
  });
}
