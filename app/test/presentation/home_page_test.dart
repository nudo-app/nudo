import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo/domain/last_view.dart';
import 'package:nudo/presentation/features/home/home_page.dart';
import 'package:nudo/presentation/features/tasks/all_page.dart';
import 'package:nudo/presentation/features/tasks/project_page.dart';
import 'package:nudo/presentation/features/tasks/today_page.dart';
import 'package:nudo/presentation/features/tasks/upcoming_page.dart';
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

  patrolWidgetTest('the home lists Today, Upcoming, All and the projects in the server order', (
    $,
  ) async {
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
        aTask('n', project: 'alpha', due: const LocalDate(2026, 11, 29)),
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
      'Upcoming',
      '1',
      'All',
      '8',
      'Inbox',
      '2',
      'Zeta',
      '3',
      '5',
      'Alpha',
      '1',
      'New list',
    ]);
  });

  patrolWidgetTest('a label filter leaves the counters of the home as they were', ($) async {
    const today = LocalDate(2026, 11, 28);
    await AppHarness(
      projects: [
        aProject('inbox', kind: ProjectKind.inbox),
        aProject('p1', open: 3),
      ],
      tasks: [
        aTask('a', due: today, labels: [aLabel('bug')]),
        aTask('b', due: today),
        aTask('c', due: const LocalDate(2026, 11, 29)),
      ],
    ).pump($);
    await $(const Key('view-options')).tap();
    await $(const Key('filter-bug')).tap();
    await $.tester.tapAt(const Offset(10, 10));
    await $.pumpAndSettle();
    expect($(const Key('pill-bug')), findsOneWidget);

    await $(BackButton).tap();

    final titles = $.tester
        .widgetList<Text>(find.descendant(of: find.byType(HomePage), matching: find.byType(Text)))
        .map((t) => t.data)
        .toList();
    expect(titles.sublist(0, 7), ['Lists', 'Today', '2', 'Upcoming', '1', 'All', '3']);
  });

  patrolWidgetTest('a shared project has its own icon on the home', ($) async {
    final harness = AppHarness(
      projects: [
        aProject('inbox', kind: ProjectKind.inbox),
        aProject('mine', name: 'Mine'),
        aProject('ours', name: 'Ours', shared: true, role: Role.editor),
      ],
    );
    await harness.pump($);
    await $(BackButton).tap();

    Finder icon(String id, IconData data) =>
        find.descendant(of: find.byKey(ValueKey(id)), matching: find.byIcon(data));
    expect(icon('ours', Icons.folder_shared_outlined), findsOneWidget);
    expect(icon('mine', Icons.folder_outlined), findsOneWidget);
    expect(icon('inbox', Icons.inbox_outlined), findsOneWidget);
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

  group('it opens where you left it', () {
    final projects = [aProject('inbox', kind: ProjectKind.inbox), aProject('zeta', name: 'Zeta')];

    patrolWidgetTest('tapping a list saves it', ($) async {
      final harness = AppHarness(projects: projects);
      await harness.pump($);
      await $(BackButton).tap();

      await $('Zeta').tap();
      expect(harness.storage.view, ProjectView(ProjectId('zeta')));

      await $(BackButton).tap();
      expect(harness.storage.view, ProjectView(ProjectId('zeta')), reason: 'going back keeps it');

      await $('All').tap();
      expect(harness.storage.view, const AllView());
    });

    patrolWidgetTest('it starts on All, and back goes to the lists', ($) async {
      await AppHarness(projects: projects, lastView: const AllView()).pump($);

      expect($(AllPage), findsOneWidget);

      await $(BackButton).tap();
      expect($(HomePage), findsOneWidget);
    });

    patrolWidgetTest('Upcoming is saved, and it starts on it', ($) async {
      final harness = AppHarness(projects: projects);
      await harness.pump($);
      await $(BackButton).tap();

      await $('Upcoming').tap();
      expect($(UpcomingPage), findsOneWidget);
      expect(harness.storage.view, const UpcomingView());

      // A new app, as after closing it.
      await $.pumpWidget(const SizedBox());
      await AppHarness(projects: projects, lastView: const UpcomingView()).pump($);
      expect($(UpcomingPage), findsOneWidget);
    });

    patrolWidgetTest('it starts on a project', ($) async {
      await AppHarness(projects: projects, lastView: ProjectView(ProjectId('zeta'))).pump($);

      expect($(ProjectPage), findsOneWidget);
    });

    patrolWidgetTest('a project that is gone ends on Today and is forgotten', ($) async {
      final harness = AppHarness(projects: projects, lastView: ProjectView(ProjectId('gone')));
      await harness.pump($);

      expect($(TodayPage), findsOneWidget);
      expect($(ProjectPage).exists, isFalse);
      expect(harness.storage.view, isNull);
    });

    patrolWidgetTest('with the snapshot failing it stays on the project', ($) async {
      final harness = AppHarness(projects: projects, lastView: ProjectView(ProjectId('zeta')));
      when(() => harness.api.projects(any()))
          .thenThrow(apiFailure(NudoApiExceptionKind.unreachable));
      await harness.pump($);

      expect($(ProjectPage), findsOneWidget);
      expect(harness.storage.view, ProjectView(ProjectId('zeta')));
    });
  });
}
