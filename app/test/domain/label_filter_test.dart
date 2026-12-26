import 'package:flutter_test/flutter_test.dart';
import 'package:nudo/domain/label_filter.dart';
import 'package:nudo/domain/tasks_data.dart';
import 'package:nudo/domain/view_settings.dart';
import 'package:nudo/domain/views.dart';
import 'package:nudo_api/nudo_api.dart';

import '../support/fakes.dart';

void main() {
  test('a label renamed or recoloured keeps its place in the filter', () {
    const filter = LabelFilter([(name: 'bug', color: '111111'), (name: 'ui', color: '222222')]);

    expect(filter.edited('BUG', (name: 'defect', color: '333333')).labels, [
      (name: 'defect', color: '333333'),
      (name: 'ui', color: '222222'),
    ]);
    expect(filter.edited('ui', (name: 'ui', color: '444444')).labels.last.color, '444444');
    // Renamed to one of the filter: one is left.
    expect(filter.edited('ui', (name: 'Bug', color: '222222')).labels, [
      (name: 'Bug', color: '222222'),
    ]);
    expect(filter.edited('docs', (name: 'bug', color: '555555')).labels, filter.labels);
  });

  const today = LocalDate(2026, 11, 28);
  const bug = (name: 'bug', color: 'd73a4a');
  const ui = (name: 'ui', color: '1f6feb');

  List<String> passing(LabelFilter filter, List<Task> tasks) => [
    for (final task in tasks.where(filter.passing(tasks))) task.id.value,
  ];

  List<String> rows(List<TaskSection> sections) => [
    for (final section in sections)
      for (final row in section.rows) '${section.key.name}:${row.task.id.value}',
  ];

  test('a task needs all the labels, ignoring ASCII case', () {
    final tasks = [
      aTask('both', labels: [aLabel('Bug'), aLabel('ui')]),
      aTask('one', labels: [aLabel('bug')]),
      aTask('none'),
    ];

    expect(passing(const LabelFilter(), tasks), ['both', 'one', 'none']);
    expect(passing(const LabelFilter([bug]), tasks), ['both', 'one']);
    expect(passing(const LabelFilter([bug, ui]), tasks), ['both']);
  });

  test('a task passes when one above it has them all, not when they are spread', () {
    final tasks = [
      aTask('root', labels: [aLabel('bug'), aLabel('ui')]),
      aTask('child', parent: 'root'),
      aTask('grandchild', parent: 'child'),
      aTask('half', labels: [aLabel('bug')]),
      aTask('other-half', parent: 'half', labels: [aLabel('ui')]),
    ];

    expect(passing(const LabelFilter([bug, ui]), tasks), ['root', 'child', 'grandchild']);
  });

  test('one name in two projects is one label, with the first colour seen', () {
    final tasks = [
      aTask('a', labels: [aLabel('bug', color: '111111')]),
      aTask(
        'b',
        project: 'p2',
        labels: [aLabel('BUG', project: 'p2', color: '222222')],
      ),
      aTask('c', labels: [aLabel('api', color: '333333')]),
    ];

    expect(passing(const LabelFilter([bug]), tasks), ['a', 'b']);
    expect(const LabelFilter().choices(tasks), [
      (name: 'api', color: '333333'),
      (name: 'bug', color: '111111'),
    ]);
  });

  test('the chosen labels stay among the choices when no task has them', () {
    final filter = const LabelFilter().toggled(ui);

    expect(filter.choices(const []), [ui]);
    expect(filter.contains('UI'), isTrue);
    expect(filter.toggled((name: 'UI', color: '000000')).isEmpty, isTrue);
    expect(filter.without('Ui').isEmpty, isTrue);
  });

  test('a subtask that matches under a parent that does not has a row of its own', () {
    final data = TasksData(
      projects: const [],
      tasks: [
        aTask('parent'),
        aTask('child', parent: 'parent', labels: [aLabel('bug')]),
      ],
    );

    expect(rows(allView(data, today, labels: const LabelFilter([bug]))), ['noDate:child']);
  });

  test('the labels go before the completed filter and the rows', () {
    final done = DateTime(2026, 11, 28, 9).toUtc();
    final data = TasksData(
      projects: const [],
      tasks: [
        aTask('done', completedAt: done, labels: [aLabel('bug')]),
        aTask('under', parent: 'done', due: today),
        aTask('tomorrow', due: const LocalDate(2026, 11, 29), labels: [aLabel('bug')]),
        aTask('unlabelled', due: const LocalDate(2026, 11, 29)),
      ],
    );
    const filter = LabelFilter([bug]);

    // With its parent hidden as completed, the subtask still inherits the label from it.
    expect(rows(todayView(data, today, completed: CompletedFilter.none, labels: filter)), [
      'today:under',
    ]);
    expect(rows(upcomingView(data, today, labels: filter)), ['day-2026-11-29:tomorrow']);
  });

  test('the older completed tasks are filtered too, and lend their labels', () {
    final older = [
      aTask('old', completedAt: DateTime.utc(2026, 11, 10), labels: [aLabel('bug')]),
      aTask('plain', completedAt: DateTime.utc(2026, 11, 11)),
    ];
    final data = TasksData(
      projects: const [],
      tasks: [aTask('open', parent: 'old')],
    );

    final sections = projectView(
      data,
      ProjectId('p1'),
      today,
      completed: CompletedFilter.all,
      older: older,
      labels: const LabelFilter([bug]),
    );

    expect(rows(sections), ['completedOlder:old']);
  });
}
