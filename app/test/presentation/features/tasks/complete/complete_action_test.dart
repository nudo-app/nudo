import 'dart:async';

import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;
import 'package:patrol_finders/patrol_finders.dart';

import '../../../../support/app_harness.dart';
import '../../../../support/fakes.dart';

void main() {
  const today = LocalDate(2026, 11, 28);
  final doneAt = DateTime.utc(2026, 11, 28, 7, 15);

  AppHarness makeHarness() {
    registerFallbackValue(const Completion());
    registerFallbackValue(const TaskId('x'));
    final harness = AppHarness(
      projects: [aProject('inbox', kind: ProjectKind.inbox)],
      tasks: [
        aTask('open', project: 'inbox', due: today),
        aTask('done', project: 'inbox', completedAt: doneAt),
      ],
    );
    when(() => harness.api.complete(any(), any())).thenAnswer((_) async => aTask('open'));
    when(() => harness.api.uncomplete(any())).thenAnswer((_) async => aTask('open'));
    return harness;
  }

  /// The checkbox on the row of the task titled [title].
  Finder checkboxOf(String title) => find.descendant(
    of: find.ancestor(of: find.text(title), matching: find.byType(Row)).first,
    matching: find.byType(InkResponse),
  );

  patrolWidgetTest('tapping an open task completes it and offers to undo it', ($) async {
    final harness = makeHarness();
    await harness.pump($);
    clearInteractions(harness.api);

    await $.tester.tap(checkboxOf('Task open'));
    await $.pump();

    final sent = verify(() => harness.api.complete(const TaskId('open'), captureAny())).captured;
    expect((sent.single as Completion).completedAt, isNull);
    verify(() => harness.api.tasks(any())).called(1);
    expect($('Completed'), findsOneWidget);

    await $('Undo').tap();
    verify(() => harness.api.uncomplete(const TaskId('open'))).called(1);
  });

  patrolWidgetTest('the notice goes away after 4 seconds', ($) async {
    final harness = makeHarness();
    await harness.pump($);

    await $.tester.tap(checkboxOf('Task open'));
    await $.pump();
    expect($('Undo'), findsOneWidget);

    // The first pump finishes the entrance, which is when the 4 seconds start.
    await $.pump(const Duration(seconds: 1));
    await $.pump(const Duration(seconds: 3));
    expect($('Undo'), findsOneWidget);
    await $.pump(const Duration(seconds: 2));
    await $.pumpAndSettle();
    expect($('Undo'), findsNothing);
  });

  patrolWidgetTest('reopening and undoing restores the previous time', ($) async {
    final harness = makeHarness();
    await harness.pump($);
    await $(const Key('section-completedToday')).tap();
    clearInteractions(harness.api);

    await $.tester.tap(checkboxOf('Task done'));
    await $.pump();
    verify(() => harness.api.uncomplete(const TaskId('done'))).called(1);
    expect($('Reopened'), findsOneWidget);

    await $('Undo').tap();
    final sent = verify(() => harness.api.complete(const TaskId('done'), captureAny())).captured;
    expect((sent.single as Completion).completedAt, doneAt);
  });

  patrolWidgetTest('while the write is on its way the checkbox looks disabled and ignores taps', (
    $,
  ) async {
    final harness = makeHarness();
    final answer = Completer<Task>();
    await harness.pump($);
    when(() => harness.api.complete(any(), any())).thenAnswer((_) => answer.future);

    await $.tester.tap(checkboxOf('Task open'));
    await $.pump();
    await $.tester.tap(checkboxOf('Task open'));
    await $.pump();

    verify(() => harness.api.complete(any(), any())).called(1);
    final opacity = find.ancestor(of: checkboxOf('Task open'), matching: find.byType(Opacity));
    expect($.tester.widget<Opacity>(opacity.first).opacity, lessThan(1));

    answer.complete(aTask('open'));
    await $.pumpAndSettle();
  });

  patrolWidgetTest('not_found shows the error and reloads', ($) async {
    final harness = makeHarness();
    await harness.pump($);
    clearInteractions(harness.api);
    when(() => harness.api.complete(any(), any())).thenAnswer(
      (_) async => throw apiFailure(
        NudoApiExceptionKind.notFound,
        body: const ErrorBody(
          error: 'Task not found: open',
          code: 'not_found',
          entity: 'task',
          reference: 'open',
        ),
      ),
    );

    await $.tester.tap(checkboxOf('Task open'));
    await $.pump();

    expect($('Task not found: open'), findsOneWidget);
    expect($('Undo'), findsNothing);
    verify(() => harness.api.tasks(any())).called(1);
  });
}
