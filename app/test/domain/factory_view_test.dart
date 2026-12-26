import 'package:flutter_test/flutter_test.dart';
import 'package:nudo/domain/factory_view.dart';
import 'package:nudo/domain/label_filter.dart';
import 'package:nudo/domain/tasks_data.dart';
import 'package:nudo/domain/view_settings.dart';
import 'package:nudo/domain/views.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;

import '../support/fakes.dart';

void main() {
  const today = LocalDate(2026, 11, 28);
  final project = ProjectId('p1');
  const stages = [
    StageDef(id: 'open', color: '#112233'),
    StageDef(id: 'needs-input', color: '#112233'),
    StageDef(id: 'ready', color: '#112233'),
    StageDef(id: 'in-progress', color: '#112233'),
  ];

  List<TaskSection> view(
    List<Task> tasks, {
    CompletedFilter completed = CompletedFilter.todayAndYesterday,
    List<Task> older = const [],
    LabelFilter labels = const LabelFilter(),
  }) => factoryView(
    TasksData(
      projects: [aProject('p1', stages: stages)],
      tasks: tasks,
    ),
    project,
    today,
    completed: completed,
    older: older,
    labels: labels,
  );

  List<String> names(List<TaskSection> sections) => [for (final s in sections) s.key.name];

  Map<String, List<String>> ids(List<TaskSection> sections) => {
    for (final s in sections) s.key.name: [for (final r in s.rows) r.task.id.value],
  };

  List<String> subtaskIds(TaskSection section) => [
    for (final row in section.rows)
      for (final line in row.subtasks) line.task.id.value,
  ];

  Task done(String id, {String? from = 'in-progress', int day = 28, String? parent}) => aTask(
    id,
    parent: parent,
    completedFrom: from,
    completedAt: DateTime(2026, 11, day, 9).toUtc(),
  );

  test('sections follow the stages of the project, then other ids, then unknown', () {
    final sections = view([
      aTask('u', stage: 'unknown'),
      aTask('z', stage: 'zeta'),
      aTask('p', stage: 'in-progress'),
      aTask('o', stage: 'open'),
      aTask('a', stage: 'alpha'),
      done('d'),
    ]);

    expect(names(sections), [
      'stage-open',
      'stage-in-progress',
      'stage-alpha',
      'stage-zeta',
      'stage-unknown',
      'factory-done',
    ]);
  });

  test('open tasks without a stage, and those of other projects, are left out', () {
    final sections = view([
      aTask('plain'),
      aTask('other', project: 'p2', stage: 'open'),
      aTask('o', stage: 'open'),
    ]);

    expect(ids(sections), {
      'stage-open': ['o'],
      'factory-done': <String>[],
    });
  });

  test('the last to enter its stage goes first, and one without the mark last', () {
    final sections = view([
      aTask('none', stage: 'ready'),
      aTask('old', stage: 'ready', stageEnteredAt: DateTime.utc(2026, 11, 1)),
      aTask('new', stage: 'ready', stageEnteredAt: DateTime.utc(2026, 11, 20)),
      aTask('none2', stage: 'ready'),
    ]);

    expect(ids(sections)['stage-ready'], ['new', 'old', 'none', 'none2']);
  });

  test('a subtask goes under its parent only in the same stage', () {
    final sections = view([
      aTask('a', stage: 'ready'),
      aTask('same', parent: 'a', stage: 'ready'),
      aTask('elsewhere', parent: 'a', stage: 'open'),
      aTask('grandchild', parent: 'elsewhere', stage: 'ready'),
      aTask('plain', parent: 'a'),
    ]);

    expect(ids(sections), {
      'stage-open': ['elsewhere'],
      'stage-ready': ['a', 'grandchild'],
      'factory-done': <String>[],
    });
    expect(subtaskIds(sections[0]), <String>[]);
    expect(subtaskIds(sections[1]), ['same']);
    // The ones apart from their parent name it.
    expect(
      {
        for (final section in sections)
          for (final row in section.rows) row.task.id.value: row.parent?.id.value,
      },
      {'elsewhere': 'a', 'a': null, 'grandchild': 'elsewhere'},
    );
  });

  test('the number of a section counts every task, subtasks included', () {
    final sections = view([
      aTask('a', stage: 'ready'),
      aTask('b', parent: 'a', stage: 'ready'),
      aTask('c', parent: 'b', stage: 'ready'),
      aTask('deeper', parent: 'c', stage: 'ready'),
    ]);

    expect(sections.first.rows, hasLength(1));
    expect(sections.first.count, 4);
    expect(sections.first.rows.single.subtasks.last.below?.open, 1);
  });

  test('a completed task shows only if it finished in the factory', () {
    final sections = view([
      done('progress'),
      done('custom', from: 'shipping'),
      done('nowhere', from: null),
      done('open', from: 'open'),
      done('asked', from: 'needs-input'),
      done('planned', from: 'planning'),
      done('ready', from: 'ready'),
      done('unknown', from: 'unknown'),
    ]);

    expect(ids(sections), {
      'factory-done': ['progress', 'custom'],
    });
  });

  test('completed tasks follow the filter, the most recent first', () {
    final loaded = [done('y', day: 27), done('t'), done('stale', day: 26)];
    final older = [done('old', day: 20)];
    List<String>? shown(CompletedFilter filter) =>
        ids(view(loaded, completed: filter, older: older))['factory-done'];

    expect(shown(CompletedFilter.today), ['t']);
    expect(shown(CompletedFilter.todayAndYesterday), ['t', 'y']);
    expect(shown(CompletedFilter.all), ['t', 'y', 'stale', 'old']);
    expect(shown(CompletedFilter.none), isNull);
  });

  test('without tasks, only an empty Completed, and nothing with none', () {
    for (final completed in CompletedFilter.values) {
      final sections = view([aTask('plain')], completed: completed);

      if (completed == CompletedFilter.none) {
        expect(sections, isEmpty);
      } else {
        expect(names(sections), ['factory-done']);
        expect(sections.single.count, 0);
      }
    }
  });

  test('the label filter applies, and a task passes with one above it', () {
    final bug = aLabel('bug');
    final sections = view([
      aTask('tagged', labels: [bug]),
      aTask('under', parent: 'tagged', stage: 'ready'),
      aTask('other', stage: 'open'),
    ], labels: const LabelFilter([(name: 'bug', color: '1f6feb')]));

    expect(ids(sections), {
      'stage-ready': ['under'],
      'factory-done': <String>[],
    });
  });
}
