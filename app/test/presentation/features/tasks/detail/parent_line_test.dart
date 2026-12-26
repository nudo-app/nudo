import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;
import 'package:patrol_finders/patrol_finders.dart';

import '../../../../support/app_harness.dart';
import '../../../../support/fakes.dart';

void main() {
  const line = Key('task-parent');

  final parent = aTask('p', project: 'inbox', title: 'Shopping');
  final child = aTask(
    'c',
    project: 'inbox',
    title: 'Buy milk',
    due: const LocalDate(2026, 11, 28),
    parent: 'p',
  );

  /// The detail of the child, with [loaded] in the lists.
  Future<void> open(PatrolTester $, List<Task> loaded) async {
    final harness = AppHarness(
      projects: [aProject('inbox', kind: ProjectKind.inbox)],
      tasks: loaded,
    );
    when(() => harness.api.task(any()))
        .thenAnswer((call) async => call.positionalArguments.single == child.id ? child : parent);
    await harness.pump($);
    await $('Buy milk').tap();
    await $.pumpAndSettle();
  }

  patrolWidgetTest('a subtask names its parent and opens it, and Back returns', ($) async {
    await open($, [parent, child]);

    expect($('Subtask of Shopping'), findsOneWidget);
    await $(line).tap();
    await $.pumpAndSettle();
    expect(find.widgetWithText(TextField, 'Shopping'), findsOneWidget);

    await $(BackButton).tap();
    await $.pumpAndSettle();
    expect($('Subtask of Shopping'), findsOneWidget);
  });

  patrolWidgetTest('the line is a link for a screen reader', ($) async {
    final semantics = $.tester.ensureSemantics();
    await open($, [parent, child]);

    expect($.tester.getSemantics(find.byKey(line)), isSemantics(isLink: true, hasTapAction: true));
    semantics.dispose();
  });

  patrolWidgetTest('there is no line while the parent is not loaded', ($) async {
    await open($, [child]);

    expect($(line), findsNothing);
  });
}
