import 'package:flutter_test/flutter_test.dart';
import 'package:nudo/domain/tasks_data.dart';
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
    for (final s in sections) s.kind: [for (final r in s.rows) r.task.id.value],
  };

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
      expect(sections.single.rows.single.subtasks.map((task) => task.id.value), ['open', 'done']);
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
  });

  test('an empty reload has no sections', () {
    expect(todayView(data([]), today), isEmpty);
  });
}
