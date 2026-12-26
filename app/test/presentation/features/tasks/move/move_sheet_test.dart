import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo_api/nudo_api.dart';
import 'package:patrol_finders/patrol_finders.dart';

import '../../../../support/app_harness.dart';
import '../../../../support/fakes.dart';

void main() {
  late List<Task> tasks;
  late List<ProjectSummary> projects;

  setUp(() {
    tasks = [
      aTask('t1', project: 'inbox', title: 'Buy milk', due: const LocalDate(2026, 11, 28)),
      aTask('t2', project: 'inbox', title: 'Árbol'),
      aTask('t3', project: 'inbox', title: 'Water it', parent: 't2'),
    ];
    projects = [aProject('inbox', kind: ProjectKind.inbox), aProject('p2', name: 'Arboretum')];
  });

  /// Opens the detail of `t1` and its move sheet, over a server that has [tasks] and
  /// [projects] as they are at each reload.
  Future<AppHarness> openSheet(PatrolTester $) async {
    final harness = AppHarness();
    // Nothing is under `t1`, which is what its subtasks are asked for.
    when(() => harness.api.tasks(any())).thenAnswer((call) async {
      final filter = call.positionalArguments.first as TaskFilter;
      return filter.parentId == null ? tasks : <Task>[];
    });
    when(() => harness.api.projects(any())).thenAnswer((_) async => projects);
    when(() => harness.api.task('t1')).thenAnswer((_) async => tasks.first);
    await harness.pump($);
    await $('Buy milk').tap();
    await $.pumpAndSettle();
    await $(const Key('task-move')).tap();
    await $.pumpAndSettle();
    return harness;
  }

  Finder inSheet(String text) =>
      find.descendant(of: find.byType(BottomSheet), matching: find.text(text));

  double top(PatrolTester $, String key) => $.tester.getTopLeft(find.byKey(Key(key))).dy;

  patrolWidgetTest('it lists tasks with their path and then projects', ($) async {
    await openSheet($);

    expect(find.byKey(const Key('move-top-level')), findsNothing);
    expect(
      find.descendant(of: find.byKey(const Key('move-task-t3')), matching: find.text('Árbol')),
      findsOneWidget,
    );
    expect(top($, 'move-task-t2'), lessThan(top($, 'move-task-t3')));
    expect(top($, 'move-task-t3'), lessThan(top($, 'move-project-p2')));
    // The filter does not take the focus by itself: the list is read first.
    expect($.tester.testTextInput.isVisible, isFalse);
  });

  patrolWidgetTest('the filter ignores accents and looks into the path, by groups', ($) async {
    await openSheet($);

    await $(const Key('move-search')).enterText('arbo');

    expect(inSheet('Árbol'), findsNWidgets(2), reason: 'a title and a path');
    expect(find.byKey(const Key('move-task-t3')), findsOneWidget);
    expect(top($, 'move-task-t3'), lessThan(top($, 'move-project-p2')));

    await $(const Key('move-search')).enterText('water');

    expect(find.byKey(const Key('move-task-t3')), findsOneWidget);
    expect(find.byKey(const Key('move-task-t2')), findsNothing);
    expect(find.byKey(const Key('move-project-p2')), findsNothing);
  });

  patrolWidgetTest('a filter that matches nothing says so', ($) async {
    await openSheet($);

    await $(const Key('move-search')).enterText('zzz');

    expect(inSheet('No matches'), findsOneWidget);
    expect(
      find.descendant(of: find.byType(BottomSheet), matching: find.byType(ListTile)),
      findsNothing,
    );
  });

  patrolWidgetTest('a destination renamed or deleted elsewhere is updated', ($) async {
    final harness = await openSheet($);

    tasks = [tasks.first, aTask('t2', project: 'inbox', title: 'Tree')];
    projects = [projects.first];
    harness.events.add(const LiveChanged());
    await $.pump(const Duration(seconds: 1));
    await $.pumpAndSettle();

    expect(inSheet('Tree'), findsOneWidget);
    expect(find.byKey(const Key('move-task-t3')), findsNothing);
    expect(find.byKey(const Key('move-project-p2')), findsNothing);
  });
}
