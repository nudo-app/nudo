import 'dart:async';

import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo/domain/last_view.dart';
import 'package:nudo/domain/view_settings.dart';
import 'package:nudo/presentation/features/search/search_button.dart';
import 'package:nudo/presentation/features/search/search_page.dart';
import 'package:nudo/presentation/widgets/round_checkbox.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;
import 'package:patrol_finders/patrol_finders.dart';

import '../support/app_harness.dart';
import '../support/fakes.dart';

void main() {
  const today = LocalDate(2026, 11, 28);
  const yesterday = LocalDate(2026, 11, 27);
  final completedToday = DateTime(2026, 11, 28, 9).toUtc();

  patrolWidgetTest('the View sheet chooses the completed tasks, and stores it', ($) async {
    final harness = AppHarness(
      tasks: [aTask('a', title: 'Done one', completedAt: completedToday)],
    );
    await harness.pump($);
    expect($('Completed today'), findsOneWidget);

    await $(const Key('view-options')).tap();
    await $(const Key('completed-none')).tap();

    expect($('Completed today').exists, isFalse);
    expect(harness.storage.settings, const ViewSettings(completed: CompletedFilter.none));
    verifyNever(() => harness.api.countTasks(any()));
  });

  patrolWidgetTest('the stored choice applies on opening', ($) async {
    final harness = AppHarness(
      tasks: [aTask('a', title: 'Done one', completedAt: completedToday)],
    );
    harness.storage.settings = const ViewSettings(completed: CompletedFilter.none);
    await harness.pump($);

    expect($('Completed today').exists, isFalse);
    expect($('Nothing for today'), findsOneWidget);
  });

  patrolWidgetTest('with all, the older ones start folded and load by pages', ($) async {
    final harness = AppHarness(
      projects: [
        aProject('inbox', kind: ProjectKind.inbox),
        aProject('p1'),
      ],
      lastView: ProjectView(ProjectId('p1')),
    );
    harness.storage.settings = const ViewSettings(completed: CompletedFilter.all);
    final first = aTask('a', title: 'Old one', completedAt: DateTime.utc(2026, 11, 20));
    final second = aTask('b', title: 'Older one', completedAt: DateTime.utc(2026, 11, 10));
    final limits = <int>[];
    when(() => harness.api.tasks(any())).thenAnswer((invocation) async {
      final filter = invocation.positionalArguments.single as TaskFilter;
      final limit = filter.limit;
      if (limit == null) return <Task>[];
      limits.add(limit);
      return limit == 100 ? [first] : [first, second];
    });
    when(() => harness.api.countTasks(any()))
        .thenAnswer((_) async => const TaskCount(total: 2, byProject: {}));
    await harness.pump($);

    expect($('Completed'), findsOneWidget);
    expect($('Old one').exists, isFalse);

    await $(const Key('section-completedOlder')).tap();
    expect($('Old one'), findsOneWidget);
    expect($('Load more (1 left)'), findsOneWidget);

    await $(const Key('load-more')).tap();

    expect(limits.last, 200);
    expect($('Older one'), findsOneWidget);
    expect($(const Key('load-more')).exists, isFalse);
  });

  patrolWidgetTest('a failure of the older ones stays in their section', ($) async {
    final harness = AppHarness();
    harness.storage.settings = const ViewSettings(completed: CompletedFilter.all);
    var fail = true;
    when(() => harness.api.tasks(any())).thenAnswer((invocation) async {
      final filter = invocation.positionalArguments.single as TaskFilter;
      if (filter.limit == null) return [aTask('a', title: 'Due now', due: today)];
      if (fail) throw apiFailure(NudoApiExceptionKind.unreachable);
      return [aTask('b', title: 'Old one', completedAt: DateTime.utc(2026, 11, 20))];
    });
    when(() => harness.api.countTasks(any()))
        .thenAnswer((_) async => const TaskCount(total: 1, byProject: {}));
    await harness.pump($);

    await $(const Key('section-completedOlder')).tap();
    expect($(const Key('older-retry')), findsOneWidget);
    expect($('Due now'), findsOneWidget);

    fail = false;
    await $(const Key('older-retry')).tap();

    expect($('Old one'), findsOneWidget);
    expect($(const Key('older-retry')).exists, isFalse);
    expect($('Due now'), findsOneWidget);
  });

  patrolWidgetTest('the empty text waits for the first load of the older ones', ($) async {
    final harness = AppHarness();
    harness.storage.settings = const ViewSettings(completed: CompletedFilter.all);
    final count = Completer<TaskCount>();
    when(() => harness.api.countTasks(any())).thenAnswer((_) => count.future);
    await harness.pump($);
    expect($('Nothing for today').exists, isFalse);

    count.complete(const TaskCount(total: 0, byProject: {}));
    await $.pumpAndSettle();

    expect($('Nothing for today'), findsOneWidget);
  });

  patrolWidgetTest('Today shows Overdue, Today and Completed, which starts collapsed', ($) async {
    await AppHarness(
      tasks: [
        aTask('a', title: 'Late one', due: yesterday),
        aTask('b', title: 'Due now', due: today, time: const LocalTime(9, 30)),
        aTask('c', title: 'Done one', completedAt: completedToday),
      ],
    ).pump($);

    expect($('Today'), findsWidgets);
    expect($('Saturday, November 28'), findsOneWidget);
    expect($('Overdue'), findsOneWidget);
    expect($('Late one'), findsOneWidget);
    expect($('Due now'), findsOneWidget);
    expect($('Completed today'), findsOneWidget);
    expect($('Done one').exists, isFalse);

    await $(const Key('section-completedToday')).tap();
    expect($('Done one'), findsOneWidget);
  });

  patrolWidgetTest('Upcoming has a section per day, and the rows say only the time', ($) async {
    await AppHarness(
      lastView: const UpcomingView(),
      tasks: [
        aTask(
          'a',
          project: 'inbox',
          title: 'Soon',
          due: const LocalDate(2026, 11, 29),
          time: const LocalTime(9, 30),
        ),
        aTask('b', title: 'That week', due: const LocalDate(2026, 12, 1)),
        aTask('c', title: 'Next year', due: const LocalDate(2027, 1, 4)),
        aTask('d', title: 'Due now', due: today),
      ],
    ).pump($);

    expect($('Upcoming'), findsOneWidget);
    expect($(const Key('section-day-2026-11-29')).$('Tomorrow'), findsOneWidget);
    expect($(const Key('section-day-2026-12-01')).$('Tuesday'), findsOneWidget);
    expect($(const Key('section-day-2027-01-04')).$('Mon, Jan 4'), findsOneWidget);
    expect($('Tomorrow'), findsOneWidget);
    expect($('09:30 · Inbox'), findsOneWidget);
    expect($('Due now').exists, isFalse);

    await $(const Key('section-day-2026-11-29')).tap();
    expect($('Soon').exists, isFalse);
    expect($('That week'), findsOneWidget);
  });

  patrolWidgetTest('the View sheet filters by labels, and each pill takes its own out', ($) async {
    final harness = AppHarness(
      tasks: [
        aTask('a', title: 'Both', due: today, labels: [aLabel('bug'), aLabel('ui')]),
        aTask('b', title: 'Only bug', due: today, labels: [aLabel('bug')]),
        aTask('c', title: 'Unlabelled', due: today),
      ],
    );
    await harness.pump($);

    await $(const Key('view-options')).tap();
    await $(const Key('filter-bug')).tap();
    await $(const Key('filter-ui')).tap();
    await $.tester.tapAt(const Offset(10, 10));
    await $.pumpAndSettle();

    expect($('Both'), findsOneWidget);
    expect($('Only bug').exists, isFalse);
    expect($('Unlabelled').exists, isFalse);
    expect($(const Key('pill-bug')), findsOneWidget);

    await $(const Key('pill-ui')).$(Icons.close).tap();

    expect($(const Key('pill-ui')).exists, isFalse);
    expect($('Only bug'), findsOneWidget);
    expect($('Unlabelled').exists, isFalse);

    await $(const Key('pill-bug')).$(Icons.close).tap();

    expect($(InputChip).exists, isFalse);
    expect($('Unlabelled'), findsOneWidget);
  });

  patrolWidgetTest('the filter holds on every view, with its own text when nothing matches', (
    $,
  ) async {
    final harness = AppHarness(
      projects: [
        aProject('inbox', kind: ProjectKind.inbox),
        aProject('p1'),
      ],
      lastView: const UpcomingView(),
      tasks: [
        aTask(
          'a',
          title: 'Tomorrow bug',
          due: const LocalDate(2026, 11, 29),
          labels: [aLabel('bug')],
        ),
        aTask(
          'b',
          project: 'inbox',
          title: 'Inbox chore',
          labels: [aLabel('chore', project: 'inbox')],
        ),
      ],
    );
    await harness.pump($);

    await $(const Key('view-options')).tap();
    expect($('Completed tasks').exists, isFalse, reason: 'Upcoming has no completed sections');
    await $(const Key('filter-chore')).tap();
    await $.tester.tapAt(const Offset(10, 10));
    await $.pumpAndSettle();

    expect($('No tasks with these labels'), findsOneWidget);
    expect($('Tomorrow bug').exists, isFalse);

    await $(BackButton).tap();
    await $('All').tap();

    expect($(const Key('pill-chore')), findsOneWidget);
    expect($('Inbox chore'), findsOneWidget);
    expect($('Tomorrow bug').exists, isFalse);
  });

  patrolWidgetTest('a project offers its labels and the chosen ones', ($) async {
    final harness = AppHarness(
      projects: [
        aProject('inbox', kind: ProjectKind.inbox),
        aProject('p1'),
      ],
      lastView: ProjectView(ProjectId('p1')),
      tasks: [
        aTask('a', labels: [aLabel('bug')]),
        aTask(
          'b',
          project: 'inbox',
          labels: [aLabel('chore', project: 'inbox')],
        ),
      ],
    );
    await harness.pump($);

    await $(const Key('view-options')).tap();

    expect($(const Key('filter-bug')), findsOneWidget);
    expect($(const Key('filter-chore')).exists, isFalse);

    // Chosen elsewhere, a label of another project is offered too, so it can be unchecked.
    await $.tester.tapAt(const Offset(10, 10));
    await $.pumpAndSettle();
    await $(BackButton).tap();
    await $('All').tap();
    await $(const Key('view-options')).tap();
    await $(const Key('filter-chore')).tap();
    await $.tester.tapAt(const Offset(10, 10));
    await $.pumpAndSettle();
    await $(BackButton).tap();
    await $('Project p1').tap();
    await $(const Key('view-options')).tap();

    expect($(const Key('filter-bug')), findsOneWidget);
    await $(const Key('filter-chore')).tap();
    expect($(const Key('pill-chore')).exists, isFalse);
  });

  patrolWidgetTest('with no match, the older ones can still be loaded', ($) async {
    final harness = AppHarness();
    harness.storage.settings = const ViewSettings(completed: CompletedFilter.all);
    final undated = aTask('x', labels: [aLabel('bug')]);
    final plain = aTask('a', title: 'Old one', completedAt: DateTime.utc(2026, 11, 20));
    final match = aTask(
      'b',
      title: 'Older bug',
      completedAt: DateTime.utc(2026, 11, 10),
      labels: [aLabel('bug')],
    );
    when(() => harness.api.tasks(any())).thenAnswer((invocation) async {
      final filter = invocation.positionalArguments.single as TaskFilter;
      final limit = filter.limit;
      if (limit == null) return [undated];
      return limit == 100 ? [plain] : [plain, match];
    });
    when(() => harness.api.countTasks(any()))
        .thenAnswer((_) async => const TaskCount(total: 2, byProject: {}));
    await harness.pump($);

    await $(const Key('view-options')).tap();
    await $(const Key('filter-bug')).tap();
    await $.tester.tapAt(const Offset(10, 10));
    await $.pumpAndSettle();

    expect($('No tasks with these labels'), findsOneWidget);
    expect($(const Key('section-completedOlder')).exists, isFalse);

    await $(const Key('load-more')).tap();

    expect($('No tasks with these labels').exists, isFalse);
    await $(const Key('section-completedOlder')).tap();
    expect($('Older bug'), findsOneWidget);
  });

  patrolWidgetTest('Upcoming has the magnifying glass', ($) async {
    await AppHarness(lastView: const UpcomingView()).pump($);

    await $(SearchButton).tap();

    expect($(SearchPage), findsOneWidget);
  });

  patrolWidgetTest('an empty Upcoming says so', ($) async {
    await AppHarness(lastView: const UpcomingView()).pump($);

    expect($('Nothing upcoming'), findsOneWidget);
  });

  patrolWidgetTest('a section collapses and opens again', ($) async {
    await AppHarness(
      tasks: [aTask('a', title: 'Late one', due: yesterday)],
    ).pump($);

    await $(const Key('section-overdue')).tap();
    expect($('Late one').exists, isFalse);

    await $(const Key('section-overdue')).tap();
    expect($('Late one'), findsOneWidget);
  });

  patrolWidgetTest('a row has a round checkbox that does nothing yet', ($) async {
    await AppHarness(tasks: [aTask('a', due: today)]).pump($);

    expect($(RoundCheckbox), findsOneWidget);
    await $(RoundCheckbox).tap();
    expect($.tester.widget<RoundCheckbox>(find.byType(RoundCheckbox)).checked, isFalse);
  });

  patrolWidgetTest('a row says its project and shows its subtasks under it', ($) async {
    await AppHarness(
      projects: [aProject('inbox', kind: ProjectKind.inbox)],
      tasks: [
        aTask('a', project: 'inbox', title: 'Parent', due: today),
        aTask('b', project: 'inbox', parent: 'a', title: 'Child', due: today),
      ],
    ).pump($);

    expect($('Inbox'), findsOneWidget);
    expect($(const Key('task-b')).$('Child'), findsOneWidget);
  });

  patrolWidgetTest('a row shows two levels of subtasks and counts the rest', ($) async {
    await AppHarness(
      projects: [aProject('inbox', kind: ProjectKind.inbox)],
      tasks: [
        aTask('a', project: 'inbox', title: 'Parent', due: today),
        aTask('b', project: 'inbox', parent: 'a', title: 'Child'),
        aTask('c', project: 'inbox', parent: 'b', title: 'Grandchild'),
        aTask('d', project: 'inbox', parent: 'c', title: 'Hidden', due: today),
        aTask('e', project: 'inbox', parent: 'd', title: 'Deepest'),
      ],
    ).pump($);

    expect($(const Key('task-c')).$('Grandchild'), findsOneWidget);
    expect($('Hidden'), findsNothing);
    expect($(const Key('task-c')).$('+2'), findsOneWidget);
    expect(find.byIcon(Icons.help_outline), findsNothing);
  });

  patrolWidgetTest('an empty Today says so', ($) async {
    await AppHarness().pump($);

    expect($('Nothing for today'), findsOneWidget);
  });

  patrolWidgetTest('the first load shows an indicator', ($) async {
    final harness = AppHarness();
    when(() => harness.api.projects(any()))
        .thenAnswer((_) => Future.delayed(const Duration(seconds: 1), () => []));
    await $.pumpWidget(harness.app());
    for (var i = 0; i < 5; i++) {
      await $.tester.pump(const Duration(milliseconds: 50));
    }

    expect($(CircularProgressIndicator), findsOneWidget);
    await $.tester.pump(const Duration(seconds: 2));
  });

  patrolWidgetTest('a failure with no data shows its message and a retry', ($) async {
    final harness = AppHarness();
    when(() => harness.api.projects(any()))
        .thenAnswer((_) async => throw apiFailure(NudoApiExceptionKind.unreachable));
    await harness.pump($);

    expect($('Try again'), findsOneWidget);
    expect($(find.textContaining("Can't reach the server")), findsOneWidget);

    when(() => harness.api.projects(any()))
        .thenAnswer((_) async => [aProject('inbox', kind: ProjectKind.inbox)]);
    await $('Try again').tap();

    expect($('Try again').exists, isFalse);
    expect($('Nothing for today'), findsOneWidget);
  });

  patrolWidgetTest('a failed reload keeps the list and shows the offline notice', ($) async {
    final harness = AppHarness(
      tasks: [aTask('a', title: 'Late one', due: yesterday)],
    );
    await harness.pump($);
    when(() => harness.api.tasks(any()))
        .thenAnswer((_) async => throw apiFailure(NudoApiExceptionKind.unreachable));

    await $.tester.fling(find.byType(ListView), const Offset(0, 400), 1000);
    await $.pumpAndSettle();

    expect($('Late one'), findsOneWidget);
    expect($(const Key('offline-banner')), findsOneWidget);
  });

  patrolWidgetTest('the live stream going down shows the offline notice, and up hides it', (
    $,
  ) async {
    final harness = AppHarness(
      tasks: [aTask('a', title: 'Late one', due: yesterday)],
    );
    await harness.pump($);
    expect($(const Key('offline-banner')).exists, isFalse);

    harness.events.add(const LiveDisconnected(OfflineReason.unreachable));
    await $.pumpAndSettle();
    expect($(const Key('offline-banner')), findsOneWidget);
    expect($('Late one'), findsOneWidget);

    harness.events.add(const LiveConnected());
    await $.pumpAndSettle();
    expect($(const Key('offline-banner')).exists, isFalse);
  });

  patrolWidgetTest('pulling down reloads', ($) async {
    final harness = AppHarness(tasks: [aTask('a', due: today)]);
    await harness.pump($);
    clearInteractions(harness.api);
    when(() => harness.api.tasks(any()))
        .thenAnswer((_) async => [aTask('b', title: 'New one', due: today)]);

    await $.tester.fling(find.byType(ListView), const Offset(0, 400), 1000);
    await $.pumpAndSettle();

    verify(() => harness.api.tasks(any())).called(1);
    expect($('New one'), findsOneWidget);
  });

  patrolWidgetTest('All shows every project with its name on the row', ($) async {
    final harness = AppHarness(
      projects: [
        aProject('inbox', kind: ProjectKind.inbox),
        aProject('zeta', name: 'Zeta'),
      ],
      tasks: [
        aTask('a', title: 'One', project: 'zeta'),
        aTask('b', title: 'Two', due: today),
      ],
    );
    await harness.pump($);
    await $(BackButton).tap();

    await $(const Key('list-all')).tap();

    expect($('One'), findsOneWidget);
    expect($('Two'), findsOneWidget);
    expect($('Zeta'), findsOneWidget);
    // The section of the task with no date; the quick add field is closed.
    expect($('No date'), findsOneWidget);
    expect($('Today'), findsWidgets);
  });

  group('the factory view', () {
    const stages = [
      StageDef(id: 'open', color: '#112233'),
      StageDef(id: 'needs-input', color: '#112233'),
      StageDef(id: 'ready', color: '#112233'),
    ];

    AppHarness factory({List<Task> tasks = const [], bool active = true}) {
      final harness = AppHarness(
        projects: [
          aProject('inbox', kind: ProjectKind.inbox),
          aProject('p1', stages: stages),
        ],
        tasks: tasks,
        lastView: ProjectView(ProjectId('p1')),
      );
      harness.storage.settings = ViewSettings(factory: active);
      return harness;
    }

    patrolWidgetTest('the button groups by stage, hides the add button and is remembered', (
      $,
    ) async {
      final harness = factory(
        active: false,
        tasks: [
          aTask('a', title: 'In ready', stage: 'ready'),
          aTask('b', title: 'No stage'),
        ],
      );
      await harness.pump($);
      expect($('No stage'), findsOneWidget);
      expect($(FloatingActionButton), findsOneWidget);

      await $(const Key('factory')).tap();

      expect($(const Key('section-stage-ready')), findsOneWidget);
      expect($(const Key('section-factory-done')), findsOneWidget);
      expect($('No stage').exists, isFalse);
      expect($(FloatingActionButton).exists, isFalse);
      expect(harness.storage.settings, const ViewSettings(factory: true));

      await $(const Key('factory')).tap();

      expect($('No stage'), findsOneWidget);
      expect(harness.storage.settings, const ViewSettings());
    });

    patrolWidgetTest('a project without a factory shows the usual list and keeps the choice', (
      $,
    ) async {
      final harness = AppHarness(
        projects: [
          aProject('inbox', kind: ProjectKind.inbox),
          aProject('p1'),
        ],
        tasks: [aTask('a', title: 'No stage')],
        lastView: ProjectView(ProjectId('p1')),
      );
      harness.storage.settings = const ViewSettings(factory: true);
      await harness.pump($);

      expect($(const Key('factory')).exists, isFalse);
      expect($('No stage'), findsOneWidget);
      expect($(FloatingActionButton), findsOneWidget);
      expect(harness.storage.settings, const ViewSettings(factory: true));
    });

    patrolWidgetTest('a row shows its date, red only when overdue', ($) async {
      final harness = factory(
        tasks: [
          aTask('a', title: 'Late', stage: 'ready', due: yesterday),
          aTask('b', title: 'Due now', stage: 'ready', due: today),
        ],
      );
      await harness.pump($);

      Color? colorOf(String text) => $.tester.widget<Text>(find.text(text)).style?.color;
      expect(colorOf('Yesterday'), isNot(colorOf('Today')));
      expect(
        colorOf('Today'),
        Theme.of($.tester.element(find.text('Today'))).colorScheme.onSurfaceVariant,
      );
    });

    patrolWidgetTest('empty, Completed shows with 0 and no message', ($) async {
      final harness = factory();
      harness.storage.settings = const ViewSettings(
        completed: CompletedFilter.today,
        factory: true,
      );
      await harness.pump($);

      expect($(const Key('section-factory-done')), findsOneWidget);
      expect($('0'), findsOneWidget);
      expect($('Nothing in the factory').exists, isFalse);
    });

    patrolWidgetTest('empty without completed tasks, the message and no section', ($) async {
      final harness = factory();
      harness.storage.settings = const ViewSettings(completed: CompletedFilter.none, factory: true);
      await harness.pump($);

      expect($('Nothing in the factory'), findsOneWidget);
      expect($(const Key('section-factory-done')).exists, isFalse);
    });

    patrolWidgetTest('with all, the older ones load under its one Completed section', ($) async {
      final harness = factory();
      harness.storage.settings = const ViewSettings(completed: CompletedFilter.all, factory: true);
      final old = aTask(
        'a',
        title: 'Old one',
        completedFrom: 'ready-for-qa',
        completedAt: DateTime.utc(2026, 11, 20),
      );
      when(() => harness.api.tasks(any())).thenAnswer((invocation) async {
        final filter = invocation.positionalArguments.single as TaskFilter;
        return filter.limit == null ? <Task>[] : [old];
      });
      when(() => harness.api.countTasks(any()))
          .thenAnswer((_) async => const TaskCount(total: 2, byProject: {}));
      await harness.pump($);
      expect($(const Key('section-completedOlder')).exists, isFalse);
      expect($(const Key('load-more')).exists, isFalse);

      await $(const Key('section-factory-done')).tap();

      expect($('Old one'), findsOneWidget);
      expect($(const Key('load-more')), findsOneWidget);
    });
  });
}
