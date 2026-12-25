import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo/domain/last_view.dart';
import 'package:nudo/presentation/widgets/round_checkbox.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;
import 'package:patrol_finders/patrol_finders.dart';

import '../support/app_harness.dart';
import '../support/fakes.dart';

void main() {
  const today = LocalDate(2026, 11, 28);
  const yesterday = LocalDate(2026, 11, 27);
  final completedToday = DateTime(2026, 11, 28, 9).toUtc();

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
}
