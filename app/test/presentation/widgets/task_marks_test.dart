import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/presentation/widgets/task_marks.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;
import 'package:patrol_finders/patrol_finders.dart';

import '../../support/app_harness.dart';
import '../../support/fakes.dart';

void main() {
  Task task({bool blocked = false, bool asks = false, String? stage, DateTime? completedAt}) =>
      aTask(
        't1',
        project: 'inbox',
        title: 'Buy milk',
        due: const LocalDate(2026, 11, 28),
        stage: stage,
        completedAt: completedAt,
      ).copyWith(blocked: blocked, comments: [if (asks) aComment('q1', question: true)]);

  /// The row of [shown] in the list, with the completed section open.
  Future<void> list(PatrolTester $, Task shown) async {
    await AppHarness(tasks: [shown]).pump($);
    final completed = $(const Key('section-completedToday'));
    if (completed.exists) await completed.tap();
    expect($('Buy milk'), findsOneWidget);
  }

  Finder inMarks(Finder finder) => find.descendant(of: find.byType(TaskMarks), matching: finder);

  final waiting = find.byIcon(Icons.pause);

  patrolWidgetTest('the row of a blocked task has the waiting mark', ($) async {
    await list($, task(blocked: true));

    final icon = $.tester.widget<Icon>(inMarks(waiting));
    final scheme = Theme.of($.tester.element(find.byType(TaskMarks))).colorScheme;
    expect(icon.color, scheme.onSurfaceVariant);
    expect(
      inMarks(
        find.byWidgetPredicate(
          (widget) => widget is Semantics && widget.properties.label == 'Waiting',
        ),
      ),
      findsOneWidget,
    );
  });

  patrolWidgetTest('the row of a task that is not blocked has none', ($) async {
    await list($, task());

    expect(waiting, findsNothing);
  });

  patrolWidgetTest('a completed task has no waiting mark', ($) async {
    await list($, task(blocked: true, completedAt: testNow.toUtc()));

    expect(waiting, findsNothing);
  });

  patrolWidgetTest('the waiting mark comes after the stage and the questions', ($) async {
    await list($, task(blocked: true, asks: true, stage: 'ready'));

    final questions = inMarks(find.byIcon(Icons.help_outline));
    expect(
      $.tester.getTopRight(inMarks(find.text('ready'))).dx,
      lessThan($.tester.getTopLeft(questions).dx),
    );
    expect($.tester.getTopRight(questions).dx, lessThan($.tester.getTopLeft(inMarks(waiting)).dx));
  });

  patrolWidgetTest('the row of a task with links has their mark', ($) async {
    await list($, task().copyWith(links: [aLink('a')]));

    final icon = $.tester.widget<Icon>(inMarks(find.byIcon(Icons.link)));
    expect(icon.semanticLabel, 'Has links');
  });
}
