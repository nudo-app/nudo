import 'dart:async';
import 'dart:ui' show Tristate;

import 'package:flutter/rendering.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo/domain/app_settings.dart';
import 'package:nudo/domain/last_view.dart';
import 'package:nudo/domain/view_settings.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/search/search_button.dart';
import 'package:nudo/presentation/features/search/search_page.dart';
import 'package:nudo/presentation/theme/app_theme.dart';
import 'package:nudo/presentation/widgets/highlight.dart';
import 'package:nudo/presentation/widgets/round_checkbox.dart';
import 'package:nudo/presentation/widgets/selection_scope.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;
import 'package:patrol_finders/patrol_finders.dart';

import '../support/app_harness.dart';
import '../support/drag.dart';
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

    await $.tester.fling(find.byType(CustomScrollView), const Offset(0, 400), 1000);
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

    await $.tester.fling(find.byType(CustomScrollView), const Offset(0, 400), 1000);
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

    patrolWidgetTest('does not reorder by dragging', ($) async {
      registerFallbackValue(const TaskId('x'));
      registerFallbackValue(const ReorderRequest());
      final harness = factory(
        tasks: [
          aTask('a', title: 'One', stage: 'ready', due: today),
          aTask('b', title: 'Two', stage: 'ready', due: today),
        ],
      );
      await harness.pump($);

      await dragTask($, 'One', 'Two');

      verifyNever(() => harness.api.reorder(any(), any()));
      expect(find.byType(SliverReorderableList), findsNothing);
      expect(paintedOrder($, ['One', 'Two']), ['One', 'Two']);
    });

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

  group('dragging a task', () {
    AppHarness project(List<Task> tasks) {
      registerFallbackValue(const TaskId('x'));
      registerFallbackValue(const ReorderRequest());
      final harness = AppHarness(
        projects: [
          aProject('inbox', kind: ProjectKind.inbox),
          aProject('p1'),
        ],
        lastView: ProjectView(ProjectId('p1')),
        tasks: tasks,
      );
      when(() => harness.api.reorder(any(), any())).thenAnswer((_) async => tasks.first);
      return harness;
    }

    List<Task> dueToday() => [
      for (final (id, title) in [('a', 'One'), ('b', 'Two'), ('c', 'Three')])
        aTask(id, title: title, due: today),
    ];

    /// What was sent, as `(id, request)`.
    List<(TaskId, ReorderRequest)> sent(AppHarness harness) {
      final captured = verify(() => harness.api.reorder(captureAny(), captureAny())).captured;
      return [
        for (var i = 0; i < captured.length; i += 2)
          (captured[i] as TaskId, captured[i + 1] as ReorderRequest),
      ];
    }

    patrolWidgetTest('in Today of a project places it after or before a sibling', ($) async {
      final harness = project(dueToday());
      await harness.pump($);

      await dragTask($, 'One', 'Two');
      await dragTask($, 'Three', 'One');

      expect(sent(harness), const [
        (TaskId('a'), ReorderRequest(after: TaskId('b'))),
        (TaskId('c'), ReorderRequest(before: TaskId('a'))),
      ]);
    });

    patrolWidgetTest('in No date swaps after and before', ($) async {
      // The server order is the reverse of the painted one.
      final harness = project([
        aTask('c', title: 'Three'),
        aTask('b', title: 'Two'),
        aTask('a', title: 'One'),
      ]);
      await harness.pump($);
      expect(paintedOrder($, ['Three', 'Two', 'One']), ['One', 'Two', 'Three']);

      await dragTask($, 'One', 'Two');
      await dragTask($, 'Three', 'One');

      expect(sent(harness), const [
        (TaskId('a'), ReorderRequest(before: TaskId('b'))),
        (TaskId('c'), ReorderRequest(after: TaskId('a'))),
      ]);
    });

    patrolWidgetTest('shows the new order before the server answers, and keeps it', ($) async {
      final tasks = dueToday();
      final harness = project(tasks);
      final answer = Completer<Task>();
      when(() => harness.api.reorder(any(), any())).thenAnswer((_) => answer.future);
      await harness.pump($);

      await dragTask($, 'One', 'Three');
      expect(paintedOrder($, ['One', 'Two', 'Three']), ['Two', 'Three', 'One']);

      // Nothing else is dragged meanwhile.
      await dragTask($, 'Two', 'Three');
      verify(() => harness.api.reorder(any(), any())).called(1);

      when(() => harness.api.tasks(any())).thenAnswer((_) async => [tasks[1], tasks[2], tasks[0]]);
      answer.complete(tasks[0]);
      await $.pumpAndSettle();
      expect(paintedOrder($, ['One', 'Two', 'Three']), ['Two', 'Three', 'One']);

      await dragTask($, 'Two', 'Three');
      expect(sent(harness), const [(TaskId('b'), ReorderRequest(after: TaskId('c')))]);
    });

    patrolWidgetTest('that fails to save puts it back and says why', ($) async {
      final harness = project(dueToday());
      when(() => harness.api.reorder(any(), any()))
          .thenAnswer((_) async => throw apiFailure(NudoApiExceptionKind.unreachable));
      await harness.pump($);

      await dragTask($, 'One', 'Two');

      expect(paintedOrder($, ['One', 'Two', 'Three']), ['One', 'Two', 'Three']);
      expect($(SnackBar), findsOneWidget);
    });

    patrolWidgetTest('keeps the list as it was while a reload arrives', ($) async {
      final tasks = dueToday();
      final harness = project(tasks);
      await harness.pump($);

      final gesture = await dragTask($, 'One', 'Two', drop: false);
      when(() => harness.api.tasks(any()))
          .thenAnswer((_) async => [...tasks, aTask('d', title: 'Four', due: today)]);
      harness.events.add(const LiveChanged());
      // Past the debounce of the reloads.
      await $.pump(const Duration(seconds: 1));
      await $.pumpAndSettle();
      expect($(const Key('section-today')).$('4'), findsOneWidget);
      expect($('Four').exists, isFalse);

      await gesture.up();
      await $.pumpAndSettle();
      expect(sent(harness), const [(TaskId('a'), ReorderRequest(after: TaskId('b')))]);
      expect($('Four'), findsOneWidget);
    });

    patrolWidgetTest('and dropping it where it was sends nothing', ($) async {
      final tasks = dueToday();
      final harness = project(tasks);
      await harness.pump($);

      final gesture = await $.tester.startGesture($.tester.getCenter(find.text('One')));
      await $.pump(const Duration(seconds: 1));
      await gesture.up();
      await $.pumpAndSettle();

      verifyNever(() => harness.api.reorder(any(), any()));
      // The press was not a tap, and the list follows the reloads again.
      expect($(const Key('task-delete')).exists, isFalse);
      when(() => harness.api.tasks(any()))
          .thenAnswer((_) async => [...tasks, aTask('d', title: 'Four', due: today)]);
      harness.events.add(const LiveChanged());
      // Past the debounce of the reloads.
      await $.pump(const Duration(seconds: 1));
      await $.pumpAndSettle();
      expect($('Four'), findsOneWidget);
    });

    patrolWidgetTest('cancelled by the system lets the list follow the reloads', ($) async {
      final tasks = dueToday();
      final harness = project(tasks);
      await harness.pump($);

      final gesture = await dragTask($, 'One', 'Two', drop: false);
      await gesture.cancel();
      await $.pumpAndSettle();
      when(() => harness.api.tasks(any()))
          .thenAnswer((_) async => [...tasks, aTask('d', title: 'Four', due: today)]);
      harness.events.add(const LiveChanged());
      await $.pump(const Duration(seconds: 1));
      await $.pumpAndSettle();

      verifyNever(() => harness.api.reorder(any(), any()));
      expect($('Four'), findsOneWidget);
      expect(paintedOrder($, ['One', 'Two', 'Three']), ['One', 'Two', 'Three']);
    });

    /// Another finger on the row [title], which scrolls rather than taps it.
    Future<void> touch(PatrolTester $, String title) async {
      final finger = await $.tester.startGesture($.tester.getCenter(find.text(title)), pointer: 7);
      await finger.moveBy(const Offset(0, -30));
      await finger.up();
    }

    /// A reload that brings one task more, which shows only if the list follows it.
    Future<void> reloadWithFour(PatrolTester $, AppHarness harness, List<Task> tasks) async {
      when(() => harness.api.tasks(any()))
          .thenAnswer((_) async => [...tasks, aTask('d', title: 'Four', due: today)]);
      harness.events.add(const LiveChanged());
      await $.pump(const Duration(seconds: 1));
      await $.pumpAndSettle();
    }

    patrolWidgetTest('with a second finger on a row is dropped, and the list follows', ($) async {
      final tasks = dueToday();
      final harness = project(tasks);
      await harness.pump($);

      final gesture = await dragTask($, 'One', 'Two', drop: false);
      await touch($, 'Three');
      await gesture.up();
      await $.pumpAndSettle();
      await reloadWithFour($, harness, tasks);

      verifyNever(() => harness.api.reorder(any(), any()));
      expect($('Four'), findsOneWidget);
    });

    patrolWidgetTest('still moves when a row is touched while it lands', ($) async {
      final tasks = dueToday();
      final harness = project(tasks);
      await harness.pump($);

      final gesture = await dragTask($, 'One', 'Two', drop: false);
      await gesture.up();
      await $.pump(const Duration(milliseconds: 50));
      await touch($, 'Three');
      await $.pumpAndSettle();

      expect(sent(harness), const [(TaskId('a'), ReorderRequest(after: TaskId('b')))]);
      await reloadWithFour($, harness, tasks);
      expect($('Four'), findsOneWidget);
    });

    patrolWidgetTest('in the other section while one is being saved lets go of it', ($) async {
      final tasks = [
        ...dueToday().take(2),
        aTask('x', title: 'Later'),
        aTask('y', title: 'Someday'),
      ];
      final harness = project(tasks);
      final answer = Completer<Task>();
      when(() => harness.api.reorder(any(), any())).thenAnswer((_) => answer.future);
      await harness.pump($);

      final other = await $.tester.startGesture($.tester.getCenter(find.text('Later')), pointer: 8);
      await $.pump(const Duration(seconds: 1));
      await dragTask($, 'One', 'Two');
      await other.moveBy(const Offset(0, -60));
      await $.pump(const Duration(milliseconds: 100));
      await other.up();
      await $.pumpAndSettle();
      // The list of No date follows the reload, also before the save ends.
      when(() => harness.api.tasks(any()))
          .thenAnswer((_) async => [aTask('x', title: 'Renamed'), tasks[3]]);
      harness.events.add(const LiveChanged());
      await $.pump(const Duration(seconds: 1));
      await $.pumpAndSettle();
      expect($('Renamed'), findsOneWidget);
      answer.complete(tasks[0]);
      await $.pumpAndSettle();

      expect(sent(harness), const [(TaskId('a'), ReorderRequest(after: TaskId('b')))]);
    });

    patrolWidgetTest('can go on after folding the section during a save', ($) async {
      final tasks = dueToday();
      final harness = project(tasks);
      final answer = Completer<Task>();
      when(() => harness.api.reorder(any(), any())).thenAnswer((_) => answer.future);
      await harness.pump($);

      await dragTask($, 'One', 'Two');
      await $(const Key('section-today')).tap();
      answer.complete(tasks[0]);
      await $.pumpAndSettle();
      await $(const Key('section-today')).tap();
      await dragTask($, 'Two', 'Three');

      expect(sent(harness), const [
        (TaskId('a'), ReorderRequest(after: TaskId('b'))),
        (TaskId('b'), ReorderRequest(after: TaskId('c'))),
      ]);
    });

    patrolWidgetTest('moves the whole tree, and its subtasks are not dragged', ($) async {
      final harness = project([
        aTask('a', title: 'One', due: today),
        aTask('s', title: 'Child', parent: 'a'),
        aTask('t', title: 'Other child', parent: 'a'),
        aTask('b', title: 'Two', due: today),
      ]);
      await harness.pump($);

      await dragTask($, 'Child', 'Other child');
      verifyNever(() => harness.api.reorder(any(), any()));

      await dragTask($, 'One', 'Two');
      expect(sent(harness), const [(TaskId('a'), ReorderRequest(after: TaskId('b')))]);
    });

    patrolWidgetTest('with a label filter takes the sibling that is shown', ($) async {
      final harness = project([
        aTask('a', title: 'One', due: today, labels: [aLabel('bug')]),
        aTask('b', title: 'Hidden', due: today),
        aTask('c', title: 'Three', due: today, labels: [aLabel('bug')]),
      ]);
      await harness.pump($);
      await $(const Key('view-options')).tap();
      await $(const Key('filter-bug')).tap();
      await $.tester.tapAt(const Offset(10, 10));
      await $.pumpAndSettle();

      await dragTask($, 'Three', 'One');

      expect(sent(harness), const [(TaskId('c'), ReorderRequest(before: TaskId('a')))]);
    });

    patrolWidgetTest('does nothing in Overdue, Upcoming and completed', ($) async {
      final harness = project([
        aTask('a', title: 'Late one', due: yesterday),
        aTask('b', title: 'Late two', due: yesterday),
        aTask('c', title: 'Next one', due: const LocalDate(2026, 12, 1)),
        aTask('d', title: 'Next two', due: const LocalDate(2026, 12, 1)),
        aTask('e', title: 'Done one', completedAt: completedToday),
        aTask('f', title: 'Done two', completedAt: completedToday),
      ]);
      await harness.pump($);
      await $('Completed today').tap();

      await dragTask($, 'Late one', 'Late two');
      await dragTask($, 'Next one', 'Next two');
      await dragTask($, 'Done one', 'Done two');

      verifyNever(() => harness.api.reorder(any(), any()));
    });

    for (final view in [const TodayView(), const AllView(), const UpcomingView()]) {
      patrolWidgetTest('does nothing in ${view.runtimeType}', ($) async {
        final due = view is UpcomingView ? const LocalDate(2026, 12, 1) : today;
        final harness = AppHarness(
          lastView: view,
          tasks: [
            aTask('a', title: 'One', due: due),
            aTask('b', title: 'Two', due: due),
          ],
        );
        await harness.pump($);

        await dragTask($, 'One', 'Two');

        verifyNever(() => harness.api.reorder(any(), any()));
        expect(paintedOrder($, ['One', 'Two']), ['One', 'Two']);
      });
    }
  });

  group('folding subtasks', () {
    const fold = Key('fold-a');

    List<Task> family() => [
      aTask('a', title: 'Parent', due: today),
      aTask('b', title: 'Child', parent: 'a'),
      aTask('c', title: 'Grandchild', parent: 'b'),
      aTask('d', title: 'Other', due: today),
    ];

    AppHarness project([List<Task>? tasks]) {
      registerFallbackValue(const TaskId('x'));
      registerFallbackValue(const ReorderRequest());
      final all = tasks ?? family();
      final harness = AppHarness(
        projects: [
          aProject('inbox', kind: ProjectKind.inbox),
          aProject('p1'),
        ],
        lastView: ProjectView(ProjectId('p1')),
        tasks: all,
      );
      when(() => harness.api.reorder(any(), any())).thenAnswer((_) async => all.first);
      return harness;
    }

    patrolWidgetTest('the button folds without opening, and only tasks with them have it', (
      $,
    ) async {
      final harness = project();
      await harness.pump($);
      expect(find.byKey(const Key('fold-d')), findsNothing);
      expect(find.byKey(const Key('fold-c')), findsNothing);
      expect(find.bySemanticsLabel('Fold subtasks'), findsNWidgets(2));
      expect($.tester.getSize(find.byKey(fold)), const Size(48, 48));

      await $(fold).tap();

      expect($('Child').exists, isFalse);
      expect($('Grandchild').exists, isFalse);
      expect($(const Key('task-title')).exists, isFalse);
      expect(find.bySemanticsLabel('Unfold subtasks'), findsOneWidget);
      expect(harness.storage.settings.folded, {const TaskId('a')});

      await $(fold).tap();

      expect($('Grandchild'), findsOneWidget);
      expect(harness.storage.settings.folded, isEmpty);
    });

    patrolWidgetTest('a subtask folds too, and stays folded under a folded task', ($) async {
      final harness = project();
      await harness.pump($);

      await $(const Key('fold-b')).tap();
      expect($('Child'), findsOneWidget);
      expect($('Grandchild').exists, isFalse);

      await $(fold).tap();
      await $(fold).tap();

      expect($('Child'), findsOneWidget);
      expect($('Grandchild').exists, isFalse);
    });

    patrolWidgetTest('is kept in another view and on reopening, not in the detail', ($) async {
      final harness = project();
      harness.storage.settings = const ViewSettings(folded: {TaskId('a')});
      when(() => harness.api.task(any())).thenAnswer((_) async => family().first);
      await harness.pump($);
      expect($('Child').exists, isFalse);

      await $('Parent').tap();
      await $.pumpAndSettle();

      expect($('Child'), findsOneWidget);
      expect(find.byKey(const Key('fold-b')), findsNothing);

      await $.tester.pageBack();
      await $.pumpAndSettle();
      await $.tester.pageBack();
      await $.pumpAndSettle();
      await $(const Key('list-today')).tap();

      expect($('Parent'), findsOneWidget);
      expect($('Child').exists, isFalse);
    });

    patrolWidgetTest('does not hide a subtask that the label filter shows on its own', ($) async {
      final harness = project([
        aTask('a', title: 'Parent', due: today),
        aTask('b', title: 'Child', parent: 'a', due: today, labels: [aLabel('bug')]),
      ]);
      harness.storage.settings = const ViewSettings(folded: {TaskId('a')});
      await harness.pump($);
      expect($('Child').exists, isFalse);

      await $(const Key('view-options')).tap();
      await $(const Key('filter-bug')).tap();
      await $.tester.tapAt(const Offset(10, 10));
      await $.pumpAndSettle();

      expect($('Parent').exists, isFalse);
      expect($('Child'), findsOneWidget);
      expect(find.byKey(fold), findsNothing);
      expect(harness.storage.settings.folded, {const TaskId('a')});
    });

    patrolWidgetTest('works in the factory view, with the subtasks of the same stage', ($) async {
      const stages = [StageDef(id: 'ready', color: '#112233')];
      final harness = AppHarness(
        projects: [
          aProject('inbox', kind: ProjectKind.inbox),
          aProject('p1', stages: stages),
        ],
        tasks: [
          aTask('a', title: 'Parent', stage: 'ready'),
          aTask('b', title: 'Child', parent: 'a', stage: 'ready'),
        ],
        lastView: ProjectView(ProjectId('p1')),
      );
      harness.storage.settings = const ViewSettings(factory: true);
      await harness.pump($);

      await $(fold).tap();

      expect($('Parent'), findsOneWidget);
      expect($('Child').exists, isFalse);
    });

    patrolWidgetTest('a long press on the button drags the folded tree', ($) async {
      final harness = project();
      harness.storage.settings = const ViewSettings(folded: {TaskId('a')});
      await harness.pump($);

      final from = $.tester.getCenter(find.byKey(fold));
      final to = $.tester.getCenter(find.text('Other'));
      final gesture = await $.tester.startGesture(from);
      await $.pump(const Duration(milliseconds: 600));
      for (var step = 1; step <= 10; step++) {
        await gesture.moveTo(Offset.lerp(from, Offset(from.dx, to.dy + 20), step / 10)!);
        await $.pump(const Duration(milliseconds: 100));
      }
      await gesture.up();
      await $.pumpAndSettle();

      verify(() => harness.api.reorder(const TaskId('a'), const ReorderRequest(after: TaskId('d'))))
          .called(1);
      // The long press did not fold or unfold.
      expect(harness.storage.settings.folded, {const TaskId('a')});
    });

    patrolWidgetTest('during a save folds, and the list can still be dragged', ($) async {
      final harness = project();
      final answer = Completer<Task>();
      when(() => harness.api.reorder(any(), any())).thenAnswer((_) => answer.future);
      await harness.pump($);

      await dragTask($, 'Parent', 'Other');
      await $(fold).tap();
      expect($('Child').exists, isFalse);
      answer.complete(family().first);
      await $.pumpAndSettle();
      await dragTask($, 'Parent', 'Other');

      verify(() => harness.api.reorder(any(), any())).called(2);
    });

    patrolWidgetTest('folds while a dropped row lands, and the row still moves', ($) async {
      final harness = project();
      await harness.pump($);

      final gesture = await dragTask($, 'Other', 'Parent', drop: false);
      await gesture.up();
      await $.pump(const Duration(milliseconds: 50));
      await $.tester.tap(find.byKey(fold), pointer: 7);
      await $.pumpAndSettle();

      expect($('Child').exists, isFalse);
      verify(
        () => harness.api.reorder(const TaskId('d'), const ReorderRequest(before: TaskId('a'))),
      ).called(1);
    });

    patrolWidgetTest('of a subtask line during a drag folds, and the drag goes on', ($) async {
      final harness = project();
      await harness.pump($);

      final gesture = await dragTask($, 'Other', 'Parent', drop: false);
      await $.tester.tap(find.byKey(const Key('fold-b')), pointer: 7);
      await $.pump();
      await gesture.up();
      await $.pumpAndSettle();

      expect($('Grandchild').exists, isFalse);
      verify(
        () => harness.api.reorder(const TaskId('d'), const ReorderRequest(before: TaskId('a'))),
      ).called(1);
    });

    patrolWidgetTest('with a second finger while another row is dragged folds, and lets go', (
      $,
    ) async {
      final harness = project();
      await harness.pump($);

      final gesture = await dragTask($, 'Other', 'Parent', drop: false);
      await $.tester.tap(find.byKey(fold), pointer: 7);
      await gesture.up();
      await $.pumpAndSettle();

      expect($('Child').exists, isFalse);
      verifyNever(() => harness.api.reorder(any(), any()));
      await dragTask($, 'Other', 'Parent');
      verify(() => harness.api.reorder(any(), any())).called(1);
    });
  });

  group('the fold button of a tall row', () {
    final long = List.filled(12, 'a long title').join(' ');

    for (final (name, id) in [('a task', 'a'), ('a subtask', 'b')]) {
      patrolWidgetTest('of $name is a square on the first line, and below it opens', ($) async {
        final tasks = [
          aTask('a', title: id == 'a' ? long : 'Parent', due: today, labels: [aLabel('bug')]),
          aTask('b', title: id == 'b' ? long : 'Child', parent: 'a', labels: [aLabel('bug')]),
          aTask('c', title: 'Grandchild', parent: 'b'),
        ];
        final harness = AppHarness(tasks: tasks);
        when(() => harness.api.task(any()))
            .thenAnswer((_) async => tasks.firstWhere((task) => task.id.value == id));
        registerFallbackValue(const TaskId('x'));
        await harness.pump($);
        final button = $.tester.getRect(find.byKey(Key('fold-$id')));
        final row = $.tester.getRect(find.byKey(Key('task-$id')));
        expect(button.size, const Size(48, 48));
        expect(button.topRight, row.topRight);
        expect(row.height, greaterThan(90));

        await $.tester.tapAt(Offset(button.center.dx, button.bottom + 20));
        await $.pumpAndSettle();

        expect($(const Key('task-title')), findsOneWidget);
        expect(harness.storage.settings.folded, isEmpty);
      });
    }
  });

  group('the short ids', () {
    final task = aTask('a', title: 'Parent', due: today).copyWith(shortId: 'k3x9qd');
    final child = aTask('b', title: 'Child', parent: 'a').copyWith(shortId: 'm7w2ht');

    patrolWidgetTest('are hidden until the View sheet shows them, also in the detail', ($) async {
      final harness = AppHarness(tasks: [task, child]);
      when(() => harness.api.task(any())).thenAnswer((_) async => task);
      await harness.pump($);
      expect(find.text('Parent'), findsOneWidget);
      expect(find.textContaining('k3x9qd'), findsNothing);

      await $(const Key('view-options')).tap();
      await $(const Key('show-ids')).tap();
      await $.tester.tapAt(const Offset(10, 10));
      await $.pumpAndSettle();

      expect(harness.storage.settings.showIds, isTrue);
      expect(find.text('k3x9qd Parent'), findsOneWidget);
      expect(find.text('m7w2ht Child'), findsOneWidget);

      await $(const Key('task-a')).tap();
      await $.pumpAndSettle();

      expect(find.text('m7w2ht Child'), findsOneWidget);
    });
  });

  group('the parent of a loose subtask', () {
    final trip = aTask('a', title: 'Trip');
    final text = find.text('Subtask of Trip');

    Color? colorOf(PatrolTester $, Finder finder) => $.tester.widget<Text>(finder).style?.color;

    ColorScheme scheme(PatrolTester $) => Theme.of($.tester.element(text)).colorScheme;

    patrolWidgetTest('shows on its row, and not on the others', ($) async {
      final semantics = $.tester.ensureSemantics();
      await AppHarness(
        tasks: [
          trip,
          aTask('b', title: 'Book', parent: 'a', due: today),
          aTask('c', title: 'Plain', due: today),
        ],
      ).pump($);

      expect(text, findsOneWidget);
      expect(find.textContaining('Subtask of'), findsOneWidget);
      expect(colorOf($, text), scheme($).onSurfaceVariant);
      // Read with the row.
      expect(
        $.tester.getSemantics(find.byKey(const Key('task-b'))).label,
        allOf(contains('Book'), contains('Subtask of Trip')),
      );
      semantics.dispose();
    });

    final line = find.byKey(const Key('task-details-b'));

    patrolWidgetTest('goes after the details, with a separator, when it fits', ($) async {
      await AppHarness(
        tasks: [
          trip,
          aTask('b', title: 'Book', parent: 'a', due: yesterday),
        ],
      ).pump($);

      final details = find.textContaining('Yesterday');
      expect($.tester.getTopLeft(text).dy, $.tester.getTopLeft(details).dy);
      // The date and project, the separator and the parent.
      expect(line, paintsExactlyCountTimes(#drawParagraph, 3));
    });

    patrolWidgetTest('keeps its colour in a late row of the factory', ($) async {
      final harness = AppHarness(
        projects: [
          aProject('inbox', kind: ProjectKind.inbox),
          aProject(
            'p1',
            stages: const [
              StageDef(id: 'open', color: '#112233'),
              StageDef(id: 'ready', color: '#112233'),
            ],
          ),
        ],
        tasks: [
          trip.copyWith(stage: 'open'),
          aTask('b', title: 'Book', parent: 'a', stage: 'ready', due: yesterday),
        ],
        lastView: ProjectView(ProjectId('p1')),
      );
      harness.storage.settings = const ViewSettings(factory: true);
      await harness.pump($);

      final details = find.textContaining('Yesterday');
      expect(colorOf($, details), NudoColors.of($.tester.element(details)).overdue);
      expect(colorOf($, text), scheme($).onSurfaceVariant);
    });

    patrolWidgetTest('keeps its colour in Overdue, where the date is red', ($) async {
      await AppHarness(
        tasks: [
          trip,
          aTask('b', title: 'Book', parent: 'a', due: yesterday),
        ],
      ).pump($);

      final details = find.textContaining('Yesterday');
      expect(colorOf($, details), NudoColors.of($.tester.element(details)).overdue);
      expect(colorOf($, text), scheme($).onSurfaceVariant);
    });

    patrolWidgetTest('is not on a subtask drawn under its parent', ($) async {
      await AppHarness(
        lastView: const AllView(),
        tasks: [
          trip,
          aTask('b', title: 'Book', parent: 'a', due: today),
        ],
      ).pump($);

      expect(find.text('Book'), findsOneWidget);
      expect(find.textContaining('Subtask of'), findsNothing);
    });

    patrolWidgetTest('shows when the row has no other details', ($) async {
      final harness = AppHarness(
        lastView: ProjectView(ProjectId('p1')),
        projects: [
          aProject('inbox', kind: ProjectKind.inbox),
          aProject('p1'),
        ],
        tasks: [
          trip.copyWith(completedAt: completedToday),
          aTask('b', title: 'Book', parent: 'a'),
        ],
      );
      harness.storage.settings = const ViewSettings(completed: CompletedFilter.none);
      await harness.pump($);

      expect(text, findsOneWidget);
      expect(find.textContaining('·'), findsNothing);
    });

    patrolWidgetTest('a long title is cut and leaves the date and the project whole', ($) async {
      $.tester.platformDispatcher.textScaleFactorTestValue = 2.5;
      addTearDown($.tester.platformDispatcher.clearTextScaleFactorTestValue);
      final title = 'A very long title that does not fit on one line ' * 4;
      final harness = AppHarness(
        tasks: [
          aTask('a', title: title),
          aTask('b', title: 'Book', parent: 'a', due: yesterday),
        ],
      );
      harness.storage.looks = const AppSettings(density: AppDensity.compact);
      await harness.pump($);

      final parent = find.text('Subtask of $title');
      final rendered = $.tester.renderObject<RenderParagraph>(parent);
      expect(rendered.didExceedMaxLines, isTrue);
      final details = find.textContaining('Yesterday');
      expect($.tester.widget<Text>(details).maxLines, isNull);
      expect($.tester.getTopLeft(parent).dy, $.tester.getBottomLeft(details).dy);
      // Without the separator, which would hang at the end of the date.
      expect(line, paintsExactlyCountTimes(#drawParagraph, 2));
      expect($.tester.takeException(), isNull);
    });
  });

  group('highlighting what changed elsewhere', () {
    List<Task> family({LocalDate? due = today, String title = 'Parent'}) => [
      aTask('a', title: title, due: due),
      aTask('b', title: 'Child', parent: 'a'),
      aTask('d', title: 'Other', due: today),
    ];

    /// How strong the background of the row with [key] is, from 0 to its 12 %.
    double strength(PatrolTester $, String key) {
      final paint = find.ancestor(
        of: find.byKey(Key(key)),
        matching: find.byWidgetPredicate(
          (widget) => widget is CustomPaint && widget.painter is HighlightPainter,
        ),
      );
      return ($.tester.widget<CustomPaint>(paint).painter! as HighlightPainter).color.a;
    }

    /// How far below the row with [key] its background goes.
    double bleedBelow(PatrolTester $, String key) {
      final paint = find.ancestor(
        of: find.byKey(Key(key)),
        matching: find.byWidgetPredicate(
          (widget) => widget is CustomPaint && widget.painter is HighlightPainter,
        ),
      );
      return ($.tester.widget<CustomPaint>(paint).painter! as HighlightPainter).bleedBelow;
    }

    void answer(AppHarness harness, List<Task> tasks) =>
        when(() => harness.api.tasks(any())).thenAnswer((_) async => tasks);

    /// The server announces a change of [ids]; the debounced reload shows it.
    Future<void> announce(PatrolTester $, AppHarness harness, List<String> ids) async {
      for (final id in ids) {
        harness.events.add(
          LiveTaskChanged(
            id: TaskId(id),
            projectId: const ProjectId('p1'),
            kind: ChangeKind.updated,
          ),
        );
      }
      await $.tester.pump();
      await $.tester.pump(const Duration(milliseconds: 300));
      await $.tester.pump();
    }

    patrolWidgetTest('a row and a subtask line fade in, and out after 5 seconds', ($) async {
      final harness = AppHarness(tasks: family());
      await harness.pump($);
      expect(strength($, 'task-a'), 0);

      await announce($, harness, ['a', 'b']);
      await $.tester.pump(const Duration(milliseconds: 150));
      expect(strength($, 'task-a'), inExclusiveRange(0, 0.12));

      await $.tester.pump(const Duration(milliseconds: 150));
      expect(strength($, 'task-a'), closeTo(0.12, 0.005));
      expect(strength($, 'task-b'), closeTo(0.12, 0.005));
      expect(strength($, 'task-d'), 0);

      await $.tester.pump(const Duration(seconds: 5));
      await $.pumpAndSettle();
      expect(strength($, 'task-a'), 0);
      expect(strength($, 'task-b'), 0);
    });

    patrolWidgetTest('of a task and its first subtask do not overlap', ($) async {
      final harness = AppHarness(tasks: family());
      await harness.pump($);

      expect(bleedBelow($, 'task-a'), 0);
      expect(bleedBelow($, 'task-d'), 4);
    });

    patrolWidgetTest('stays on a task that moves to another section', ($) async {
      final harness = AppHarness(tasks: family());
      await harness.pump($);

      answer(harness, family(due: yesterday, title: 'Now late'));
      await announce($, harness, ['a']);
      await $.pumpAndSettle();

      expect($('Now late'), findsOneWidget);
      expect(strength($, 'task-a'), closeTo(0.12, 0.005));
      await $.tester.pump(const Duration(seconds: 5));
      await $.pumpAndSettle();
      expect(strength($, 'task-a'), 0);
    });

    patrolWidgetTest('comes and goes at once without animations', ($) async {
      $.tester.platformDispatcher.accessibilityFeaturesTestValue = const FakeAccessibilityFeatures(
        disableAnimations: true,
      );
      addTearDown($.tester.platformDispatcher.clearAccessibilityFeaturesTestValue);
      final harness = AppHarness(tasks: family());
      await harness.pump($);

      await announce($, harness, ['a']);
      expect(strength($, 'task-a'), closeTo(0.12, 0.005));

      await $.tester.pump(const Duration(seconds: 5));
      await $.tester.pump();
      expect(strength($, 'task-a'), 0);
    });

    patrolWidgetTest('is not drawn on the subtasks in the detail of a task', ($) async {
      final harness = AppHarness(tasks: family());
      when(() => harness.api.task(any())).thenAnswer((_) async => family().first);
      await harness.pump($);
      await $(const Key('task-a')).tap();
      await $.pumpAndSettle();

      await announce($, harness, ['b']);
      await $.pumpAndSettle();

      expect(strength($, 'subtask-b'), 0);
      await $.tester.pump(const Duration(seconds: 5));
    });
  });

  group('selecting several tasks', () {
    setUpAll(() async {
      await AppLocale.en.build();
      await AppLocale.es.build();
      registerFallbackValue(const ReorderRequest());
      registerFallbackValue(const Completion());
      registerFallbackValue(const TaskPatch());
      registerFallbackValue(const TaskId(''));
    });

    /// Today's tasks, `a` with the subtask `b` and `c` apart; a reload brings [tasks], which
    /// deleting takes from and restoring gives back.
    ({AppHarness harness, List<Task> tasks}) selectable({List<Task>? of}) {
      final tasks =
          of ??
          [
            aTask('a', title: 'Alpha', due: today),
            aTask('b', title: 'Beta', parent: 'a'),
            aTask('c', title: 'Gamma', due: today),
          ];
      final harness = AppHarness();
      when(() => harness.api.tasks(any())).thenAnswer((_) async => [...tasks]);
      return (harness: harness, tasks: tasks);
    }

    void deletes(AppHarness harness, List<Task> tasks, {Set<String> failing = const {}}) {
      when(() => harness.api.deleteTask(any())).thenAnswer((invocation) async {
        final id = invocation.positionalArguments.single as TaskId;
        if (failing.contains(id.value)) throw apiFailure(NudoApiExceptionKind.unreachable);
        tasks.removeWhere((task) => task.id == id || task.parentId == id);
      });
    }

    Finder row(String id) => find.byKey(Key('task-$id'));

    Future<void> select(PatrolTester $, List<String> ids) async {
      await $(const Key('select')).tap();
      for (final id in ids) {
        await $(row(id)).tap();
      }
    }

    bool enabled(PatrolTester $, String key) =>
        $.tester.widget<ButtonStyleButton>(find.byKey(Key(key))).onPressed != null;

    patrolWidgetTest('tapping marks and unmarks, and neither opens nor completes', ($) async {
      final (:harness, tasks: _) = selectable();
      await harness.pump($);

      await $(const Key('select')).tap();
      expect($('0 selected'), findsOneWidget);
      expect(enabled($, 'selection-delete'), isFalse);
      expect(enabled($, 'selection-hand-over'), isFalse);
      expect($(const Key('add-task')).exists, isFalse);
      expect($(const Key('view-options')).exists, isFalse);
      expect(find.byType(RoundCheckbox), findsNothing);

      await $(row('a')).tap();
      await $(find.byType(SelectionMark).at(1)).tap();
      expect($('2 selected'), findsOneWidget);
      expect(enabled($, 'selection-delete'), isTrue);
      expect($(const Key('task-title')).exists, isFalse);
      verifyNever(() => harness.api.complete(any(), any()));

      await $(row('a')).tap();
      expect($('1 selected'), findsOneWidget);
    });

    patrolWidgetTest('going back leaves the mode and not the page', ($) async {
      final (:harness, tasks: _) = selectable();
      await harness.pump($);
      await select($, ['a']);

      await $.tester.binding.handlePopRoute();
      await $.pumpAndSettle();

      expect($('1 selected').exists, isFalse);
      expect(row('a'), findsOneWidget);
      expect(find.byType(SelectionMark), findsNothing);

      await select($, []);
      expect($('0 selected'), findsOneWidget);
      await $(const Key('selection-close')).tap();
      expect($(const Key('selection-delete')).exists, isFalse);
    });

    patrolWidgetTest('a reload unmarks a task that is gone', ($) async {
      final (:harness, :tasks) = selectable();
      await harness.pump($);
      await select($, ['a', 'c']);

      tasks.removeLast();
      harness.events.add(const LiveChanged());
      // Past the debounce of the reloads.
      await $.pump(const Duration(seconds: 1));
      await $.pumpAndSettle();

      expect($('1 selected'), findsOneWidget);
    });

    patrolWidgetTest('a marked task and its subtask are deleted at once, with Undo', ($) async {
      final (:harness, :tasks) = selectable();
      deletes(harness, tasks);
      when(() => harness.api.restore(any())).thenAnswer((invocation) async {
        final id = invocation.positionalArguments.single as TaskId;
        tasks.add(aTask(id.value, title: 'Back ${id.value}', due: today));
        return tasks.last;
      });
      await harness.pump($);
      await select($, ['a', 'b', 'c']);
      clearInteractions(harness.api);

      await $(const Key('selection-delete')).tap();

      verify(() => harness.api.deleteTask(const TaskId('a'))).called(1);
      verify(() => harness.api.deleteTask(const TaskId('c'))).called(1);
      verifyNever(() => harness.api.deleteTask(const TaskId('b')));
      verify(() => harness.api.tasks(any())).called(1);
      expect($('3 tasks deleted'), findsOneWidget);
      expect($(const Key('selection-delete')).exists, isFalse);

      await $('Undo').tap();

      expect($('Back a'), findsOneWidget);
      expect($('Back c'), findsOneWidget);
    });

    patrolWidgetTest('a deletion that fails halfway leaves the rest marked', ($) async {
      final (:harness, :tasks) = selectable();
      deletes(harness, tasks, failing: {'c'});
      await harness.pump($);
      await select($, ['a', 'c']);

      await $(const Key('selection-delete')).tap();

      expect($(RegExp("^1 of 2: Can't reach the server")), findsOneWidget);
      expect($('Undo'), findsOneWidget);
      expect($('1 selected'), findsOneWidget);
      expect(row('a'), findsNothing);
      expect(row('c'), findsOneWidget);
    });

    patrolWidgetTest('Undo says how many came back when one no longer exists', ($) async {
      final (:harness, :tasks) = selectable();
      deletes(harness, tasks);
      when(() => harness.api.restore(any())).thenAnswer((invocation) async {
        if (invocation.positionalArguments.single == const TaskId('a')) {
          throw apiFailure(
            NudoApiExceptionKind.notFound,
            body: const ErrorBody(code: 'not_found', error: 'not found', entity: 'task'),
          );
        }
        return aTask('c');
      });
      await harness.pump($);
      await select($, ['a', 'c']);
      await $(const Key('selection-delete')).tap();

      await $('Undo').tap();

      verify(() => harness.api.restore(const TaskId('c'))).called(1);
      expect($(RegExp('^1 of 2 undone: ')), findsOneWidget);
      expect($('Undo').exists, isFalse);
    });

    patrolWidgetTest('handing over writes the ones with no stage and counts the rest', ($) async {
      final (:harness, tasks: _) = selectable(
        of: [
          aTask('a', due: today),
          aTask('c', due: today),
          aTask('d', due: today, stage: 'open'),
        ],
      );
      when(() => harness.api.editTask(any(), any())).thenAnswer((_) async => aTask('a'));
      await harness.pump($);
      await select($, ['a', 'c', 'd']);

      await $(const Key('selection-hand-over')).tap();

      const patch = TaskPatch(stage: Patch.set('open'));
      verify(() => harness.api.editTask('a', patch)).called(1);
      verify(() => harness.api.editTask('c', patch)).called(1);
      verifyNever(() => harness.api.editTask('d', any()));
      expect($('2 handed to agents (open) · 1 left as it was'), findsOneWidget);
      expect($('Undo').exists, isFalse);
      expect($(const Key('selection-hand-over')).exists, isFalse);
    });

    patrolWidgetTest('when none can be handed over, it says why and writes nothing', ($) async {
      final (:harness, tasks: _) = selectable(
        of: [aTask('a', due: today, stage: 'in-progress')],
      );
      await harness.pump($);
      await select($, ['a']);

      await $(const Key('selection-hand-over')).tap();

      expect($(RegExp('^Its stage is ')), findsOneWidget);
      expect($('1 selected'), findsOneWidget);
      verifyNever(() => harness.api.editTask(any(), any()));
    });

    for (final failing in [false, true]) {
      final end = failing ? 'fails halfway' : 'ends';
      patrolWidgetTest('a deletion that $end after leaving the page offers Undo', ($) async {
        final (:harness, :tasks) = selectable();
        final answer = Completer<void>();
        when(() => harness.api.deleteTask(any())).thenAnswer((invocation) async {
          final id = invocation.positionalArguments.single as TaskId;
          await answer.future;
          if (failing && id.value == 'c') throw apiFailure(NudoApiExceptionKind.unreachable);
          tasks.removeWhere((task) => task.id == id || task.parentId == id);
        });
        await harness.pump($);
        await select($, ['a', 'c']);
        await $(const Key('selection-delete')).tap(settlePolicy: SettlePolicy.noSettle);
        await $.pump();

        // One step back leaves the mode, the next one the page.
        await $.tester.binding.handlePopRoute();
        await $.pump();
        await $.tester.binding.handlePopRoute();
        await $.pumpAndSettle();
        expect($('Lists'), findsOneWidget);
        answer.complete();
        await $.pumpAndSettle();

        expect($(failing ? RegExp('^1 of 2: ') : '2 tasks deleted'), findsOneWidget);
        expect($('Undo'), findsOneWidget);
        expect($(const Key('selection-delete')).exists, isFalse);
      });
    }

    patrolWidgetTest('the actions stay off until the reload ends', ($) async {
      final (:harness, :tasks) = selectable();
      deletes(harness, tasks);
      await harness.pump($);
      await select($, ['a', 'c']);
      final reload = Completer<List<Task>>();
      when(() => harness.api.tasks(any())).thenAnswer((_) => reload.future);

      await $(const Key('selection-delete')).tap(settlePolicy: SettlePolicy.noSettle);
      await $.pump();

      expect(enabled($, 'selection-delete'), isFalse);
      expect(enabled($, 'selection-hand-over'), isFalse);
      await $.tester.tap(find.byKey(const Key('selection-delete')));
      await $.pump();

      reload.complete([...tasks]);
      await $.pumpAndSettle();

      verify(() => harness.api.deleteTask(const TaskId('a'))).called(1);
      verify(() => harness.api.deleteTask(const TaskId('c'))).called(1);
      expect($('2 tasks deleted'), findsOneWidget);
      expect($('Undo'), findsOneWidget);
    });

    patrolWidgetTest('a write leaves a mode entered while it was on its way', ($) async {
      final (:harness, :tasks) = selectable();
      final answer = Completer<void>();
      when(() => harness.api.deleteTask(any())).thenAnswer((_) async {
        await answer.future;
        tasks.removeWhere((task) => task.id == const TaskId('c'));
      });
      await harness.pump($);
      await select($, ['c']);
      await $(const Key('selection-delete')).tap(settlePolicy: SettlePolicy.noSettle);
      await $.pump();

      await $(const Key('selection-close')).tap(settlePolicy: SettlePolicy.noSettle);
      await $(const Key('select')).tap(settlePolicy: SettlePolicy.noSettle);
      await $.pump();
      answer.complete();
      await $.pumpAndSettle();

      expect($('0 selected'), findsOneWidget);
      expect($('1 task deleted'), findsOneWidget);
    });

    patrolWidgetTest('folding and collapsing unmark what they hide', ($) async {
      final (:harness, tasks: _) = selectable();
      await harness.pump($);
      await select($, ['b', 'c']);

      await $(const Key('fold-a')).tap();
      expect($('1 selected'), findsOneWidget);
      await $(const Key('fold-a')).tap();
      expect($('1 selected'), findsOneWidget);

      await $(row('b')).tap();
      await $(const Key('section-today')).tap();
      expect($('0 selected'), findsOneWidget);
    });

    patrolWidgetTest('a marked row says that it is selected', ($) async {
      final (:harness, tasks: _) = selectable();
      final semantics = $.tester.ensureSemantics();
      await harness.pump($);
      await select($, ['b']);

      // The rows of a task and of a subtask.
      for (final (id, selected) in [('a', Tristate.isFalse), ('b', Tristate.isTrue)]) {
        expect($.tester.getSemantics(row(id)).flagsCollection.isSelected, selected, reason: id);
      }
      semantics.dispose();
    });

    patrolWidgetTest('a project selects from its menu, folds and does not drag', ($) async {
      final harness = AppHarness(
        projects: [
          aProject('inbox', kind: ProjectKind.inbox),
          aProject('p1'),
        ],
        tasks: [
          aTask('a', title: 'Alpha'),
          aTask('b', title: 'Beta', parent: 'a'),
          aTask('c', title: 'Gamma'),
        ],
        lastView: ProjectView(ProjectId('p1')),
      );
      await harness.pump($);
      await $(const Key('project-menu')).tap();
      await $(const ValueKey('project-select')).tap();
      await $(row('c')).tap();

      await $(const Key('fold-a')).tap();
      expect(row('b'), findsNothing);
      expect($('1 selected'), findsOneWidget);

      await dragTask($, 'Gamma', 'Alpha');
      verifyNever(() => harness.api.reorder(any(), any()));
      expect($('1 selected'), findsOneWidget);
    });

    patrolWidgetTest('an older completed task stays marked and can be deleted', ($) async {
      final harness = AppHarness();
      harness.storage.settings = const ViewSettings(completed: CompletedFilter.all);
      var tasks = [aTask('a', title: 'Old one', completedAt: DateTime.utc(2026, 11, 20))];
      when(() => harness.api.tasks(any())).thenAnswer((invocation) async {
        final filter = invocation.positionalArguments.single as TaskFilter;
        return filter.limit == null ? <Task>[] : tasks;
      });
      when(() => harness.api.countTasks(any()))
          .thenAnswer((_) async => TaskCount(total: tasks.length, byProject: const {}));
      when(() => harness.api.deleteTask(any())).thenAnswer((_) async => tasks = []);
      await harness.pump($);
      await $(const Key('section-completedOlder')).tap();
      await select($, ['a']);

      harness.events.add(const LiveChanged());
      await $.pump(const Duration(seconds: 1));
      await $.pumpAndSettle();
      expect($('1 selected'), findsOneWidget);

      await $(const Key('selection-delete')).tap();

      verify(() => harness.api.deleteTask(const TaskId('a'))).called(1);
      expect($('1 task deleted'), findsOneWidget);
    });

    patrolWidgetTest('changing the label filter leaves the mode', ($) async {
      final (:harness, tasks: _) = selectable(
        of: [
          aTask('a', due: today, labels: [aLabel('bug')]),
        ],
      );
      await harness.pump($);
      await $(const Key('view-options')).tap();
      await $(const Key('filter-bug')).tap();
      await $.tester.tapAt(const Offset(10, 10));
      await $.pumpAndSettle();
      await select($, ['a']);
      expect($('1 selected'), findsOneWidget);

      await $(const Key('pill-bug')).$(Icons.close).tap();

      expect($(const Key('selection-delete')).exists, isFalse);
    });

    for (final locale in ['en', 'es']) {
      patrolWidgetTest('the bar fits large text in $locale', ($) async {
        $.tester.view.physicalSize = const Size(320, 900);
        $.tester.view.devicePixelRatio = 1;
        $.tester.platformDispatcher.textScaleFactorTestValue = 2;
        LocaleSettings.setLocaleRawSync(locale);
        addTearDown(() => LocaleSettings.setLocaleSync(AppLocale.en));
        addTearDown($.tester.view.reset);
        addTearDown($.tester.platformDispatcher.clearAllTestValues);
        // In a stage, so that the longer of the two labels shows.
        final (:harness, tasks: _) = selectable(
          of: [aTask('c', due: today, stage: 'open')],
        );
        await harness.pump($);

        await select($, ['c']);

        expect($.tester.takeException(), isNull);
        expect($(const Key('selection-delete')).hitTestable(), findsOneWidget);
        expect($(const Key('selection-hand-over')).hitTestable(), findsOneWidget);
      });
    }
  });
}
