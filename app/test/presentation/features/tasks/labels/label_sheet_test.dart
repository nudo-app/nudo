import 'package:material_ui/material_ui.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;
import 'package:patrol_finders/patrol_finders.dart';

import '../../../../support/app_harness.dart';
import '../../../../support/fakes.dart';

LabelSummary summary(String name, int open) => LabelSummary(
  id: LabelId('l-$name'),
  projectId: const ProjectId('inbox'),
  name: name,
  color: 'd93f0b',
  openTasks: open,
);

Label label(String name) =>
    Label(id: LabelId('l-$name'), projectId: const ProjectId('inbox'), name: name, color: 'd93f0b');

void main() {
  /// A server whose task `t1` has the labels [has], in a project with `bug` (1 open), `docs`
  /// (1 open) and `urgent` (4 open).
  AppHarness setup({List<String> has = const []}) {
    registerFallbackValue(const TaskPatch());
    final harness = AppHarness(
      projects: [aProject('inbox', kind: ProjectKind.inbox)],
      tasks: [aTask('t1', project: 'inbox', title: 'Buy milk', due: const LocalDate(2026, 11, 28))],
    );
    when(() => harness.api.task(any())).thenAnswer(
      (_) async => aTask(
        't1',
        project: 'inbox',
        title: 'Buy milk',
      ).copyWith(labels: [for (final n in has) label(n)]),
    );
    when(() => harness.api.labels(any()))
        .thenAnswer((_) async => [summary('docs', 1), summary('bug', 1), summary('urgent', 4)]);
    when(() => harness.api.editTask(any(), any())).thenAnswer((_) async => aTask('t1'));
    return harness;
  }

  Future<void> openDetail(PatrolTester $, AppHarness harness) async {
    await harness.pump($);
    await $('Buy milk').tap();
    await $.pumpAndSettle();
  }

  /// Opens the sheet with a tap on the labels under the title, or on the empty chip.
  Future<void> openSheet(PatrolTester $, AppHarness harness) async {
    await openDetail($, harness);
    final chips = find.byKey(const Key('labels-edit'));
    await $.tester.tap(chips.evaluate().isEmpty ? find.byKey(const Key('labels-empty')) : chips);
    await $.pumpAndSettle();
  }

  TaskPatch sentPatch(AppHarness harness) =>
      verify(() => harness.api.editTask('t1', captureAny())).captured.single as TaskPatch;

  /// A checked chip shows a check before its name.
  bool checked(PatrolTester $, String name) => find
      .descendant(of: find.byKey(Key('label-$name')), matching: find.byIcon(Icons.check))
      .evaluate()
      .isNotEmpty;

  /// The labels of the sheet, in the order shown.
  List<String> shownNames(PatrolTester $) => [
    for (final element
        in find
            .byWidgetPredicate(
              (widget) =>
                  widget.key is ValueKey<String> &&
                  (widget.key! as ValueKey<String>).value.startsWith('label-') &&
                  !const {
                    'label-create',
                    'label-search',
                    'label-failure',
                  }.contains((widget.key! as ValueKey<String>).value),
            )
            .evaluate())
      (element.widget.key! as ValueKey<String>).value.substring('label-'.length),
  ];

  patrolWidgetTest('the detail shows the task labels as chips', ($) async {
    final harness = setup(has: ['bug']);
    await openDetail($, harness);

    expect($('bug'), findsOneWidget);
    expect($(const Key('labels-empty')), findsNothing);
  });

  patrolWidgetTest('a tap on a label chip opens the sheet', ($) async {
    final harness = setup(has: ['bug']);
    await openDetail($, harness);

    await $('bug').tap();

    expect(checked($, 'bug'), isTrue);
  });

  patrolWidgetTest('a task with no labels shows the empty chip', ($) async {
    final harness = setup();
    await openDetail($, harness);

    expect($(const Key('labels-empty')), findsOneWidget);
  });

  patrolWidgetTest('the sheet lists most used first and, on a tie, by name', ($) async {
    final harness = setup();
    await openSheet($, harness);

    expect(shownNames($), ['urgent', 'bug', 'docs']);
    verify(() => harness.api.labels(const ProjectId('inbox'))).called(greaterThan(0));
  });

  patrolWidgetTest('a checked label goes first and back to its place when unchecked', ($) async {
    final harness = setup();
    await openSheet($, harness);

    await $(const Key('label-docs')).tap();
    expect(shownNames($), ['docs', 'urgent', 'bug']);

    await $(const Key('label-docs')).tap();
    expect(shownNames($), ['urgent', 'bug', 'docs']);
  });

  patrolWidgetTest('checking a label sends only add_labels', ($) async {
    final harness = setup();
    await openSheet($, harness);
    clearInteractions(harness.api);

    await $(const Key('label-bug')).tap();

    final patch = sentPatch(harness);
    expect(patch.addLabels, ['bug']);
    expect(patch.removeLabels, isEmpty);
    expect(patch.title, isNull);
    expect(checked($, 'bug'), isTrue);
  });

  patrolWidgetTest('unchecking a label sends only remove_labels', ($) async {
    final harness = setup(has: ['bug']);
    await openSheet($, harness);
    expect(checked($, 'bug'), isTrue);
    clearInteractions(harness.api);

    await $(const Key('label-bug')).tap();

    final patch = sentPatch(harness);
    expect(patch.removeLabels, ['bug']);
    expect(patch.addLabels, isEmpty);
    expect(checked($, 'bug'), isFalse);
  });

  patrolWidgetTest('a name that does not exist offers to create it', ($) async {
    final harness = setup();
    await openSheet($, harness);
    clearInteractions(harness.api);

    await $.tester.enterText(find.byKey(const Key('label-search')), 'ideas');
    await $.pumpAndSettle();
    expect($(const Key('label-create')), findsOneWidget);
    await $(const Key('label-create')).tap();

    expect(sentPatch(harness).addLabels, ['ideas']);
    expect(checked($, 'ideas'), isTrue);
  });

  patrolWidgetTest('a name that exists is not offered again, whatever its case', ($) async {
    final harness = setup();
    await openSheet($, harness);

    await $.tester.enterText(find.byKey(const Key('label-search')), 'BUG');
    await $.pumpAndSettle();

    expect($(const Key('label-create')), findsNothing);
    expect($(const Key('label-bug')), findsOneWidget);
    expect($(const Key('label-docs')), findsNothing);
  });

  patrolWidgetTest('a failure leaves the chip as it was', ($) async {
    final harness = setup();
    when(() => harness.api.editTask(any(), any()))
        .thenThrow(apiFailure(NudoApiExceptionKind.unreachable));
    await openSheet($, harness);

    await $(const Key('label-bug')).tap();

    expect(checked($, 'bug'), isFalse);
    expect($(const Key('label-failure')).visible, isTrue);
    expect(find.byKey(const Key('label-failure')).hitTestable(), findsOneWidget);
  });

  patrolWidgetTest('names are compared as the store does: ASCII only', ($) async {
    final harness = setup();
    when(() => harness.api.labels(any())).thenAnswer((_) async => [summary('Éxito', 1)]);
    await openSheet($, harness);

    await $.tester.enterText(find.byKey(const Key('label-search')), 'éxito');
    await $.pumpAndSettle();

    // É and é are different names, so this one is a new label.
    expect($(const Key('label-create')), findsOneWidget);
  });
}
