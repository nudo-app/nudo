import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/presentation/features/home/home_page.dart';
import 'package:nudo/presentation/features/tasks/today_page.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;
import 'package:patrol_finders/patrol_finders.dart';

import '../support/app_harness.dart';
import '../support/fakes.dart';

void main() {
  patrolWidgetTest('a paired app starts on Today, over the home page', ($) async {
    await AppHarness().pump($);

    expect($(TodayPage), findsOneWidget);
    expect($(HomePage).exists, isFalse, reason: 'it is under Today and not visible');
    expect($(BackButton), findsOneWidget);
  });

  patrolWidgetTest('the home lists Today, All and the projects in the server order', ($) async {
    final harness = AppHarness(
      projects: [
        aProject('inbox', kind: ProjectKind.inbox, open: 2),
        aProject('zeta', name: 'Zeta', open: 5, overdue: 3),
        aProject('alpha', name: 'Alpha', open: 1),
      ],
      tasks: [
        aTask('a', project: 'inbox', due: const LocalDate(2026, 11, 28)),
        aTask('b', project: 'zeta', due: const LocalDate(2026, 11, 20)),
        aTask('c', project: 'alpha'),
        aTask('s', project: 'alpha', parent: 'c', due: const LocalDate(2026, 11, 20)),
      ],
    );
    await harness.pump($);

    await $(BackButton).tap();

    expect($(HomePage), findsOneWidget);
    final titles = $.tester
        .widgetList<Text>(find.descendant(of: find.byType(HomePage), matching: find.byType(Text)))
        .map((t) => t.data)
        .toList();
    expect(titles, [
      'Lists',
      'Today',
      '2', // overdue of Today, in red: a task and a subtask
      '3', // open tasks of Today, subtasks included
      'All',
      '8',
      'Inbox',
      '2',
      'Zeta',
      '3',
      '5',
      'Alpha',
      '1',
    ]);
  });

  patrolWidgetTest('a project of the home opens its tasks', ($) async {
    final harness = AppHarness(
      projects: [
        aProject('inbox', kind: ProjectKind.inbox),
        aProject('zeta', name: 'Zeta'),
      ],
      tasks: [
        aTask('z', project: 'zeta', title: 'In zeta'),
        aTask('i', title: 'In inbox'),
      ],
    );
    await harness.pump($);
    await $(BackButton).tap();

    await $('Zeta').tap();

    expect($('In zeta'), findsOneWidget);
    expect($('In inbox').exists, isFalse);
  });
}
