import 'dart:async';

import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;
import 'package:patrol_finders/patrol_finders.dart';

import '../../../../support/app_harness.dart';
import '../../../../support/fakes.dart';

void main() {
  const title = Key('task-title');
  const fullId = '0194a000-0000-7000-8000-000000000001';

  AppHarness setup() {
    registerFallbackValue(const TaskId('x'));
    registerFallbackValue(const TaskPatch());
    final task = aTask(
      fullId,
      project: 'inbox',
      title: 'Buy milk',
      due: const LocalDate(2026, 11, 28),
    );
    final harness = AppHarness(
      projects: [aProject('inbox', kind: ProjectKind.inbox)],
      tasks: [task],
    );
    when(() => harness.api.task(any())).thenAnswer((_) async => task);
    when(() => harness.api.deleteTask(any())).thenAnswer((_) async {});
    when(() => harness.api.restore(any())).thenAnswer((_) async => task);
    return harness;
  }

  Future<void> open(PatrolTester $, AppHarness harness) async {
    await harness.pump($);
    await $('Buy milk').tap();
    await $.pumpAndSettle();
  }

  patrolWidgetTest('deleting reloads, closes the detail and offers to undo', ($) async {
    final harness = setup();
    await open($, harness);
    clearInteractions(harness.api);

    await $(const Key('task-delete')).tap();
    await $.pumpAndSettle();

    verify(() => harness.api.deleteTask(const TaskId(fullId))).called(1);
    verify(() => harness.api.tasks(any())).called(greaterThanOrEqualTo(1));
    expect(find.byKey(title), findsNothing);
    expect($('Deleted'), findsOneWidget);
    expect($('Undo'), findsOneWidget);
    expect($('This task no longer exists'), findsNothing);
  });

  patrolWidgetTest('deleting a task with subtasks says how many went with it', ($) async {
    final harness = setup();
    final root = aTask(
      fullId,
      project: 'inbox',
      title: 'Buy milk',
      due: const LocalDate(2026, 11, 28),
    );
    final child = aTask('c', project: 'inbox', parent: fullId);
    final grandchild = aTask('g', project: 'inbox', parent: 'c');
    when(() => harness.api.tasks(any())).thenAnswer((call) async {
      final filter = call.positionalArguments.single as TaskFilter;
      return filter.parentId == null ? [root] : [child, grandchild];
    });
    await open($, harness);

    await $(const Key('task-delete')).tap();
    await $.pumpAndSettle();

    expect($('Deleted with 2 subtasks'), findsOneWidget);
    expect($('Undo'), findsOneWidget);
  });

  patrolWidgetTest('undo restores the task with its full id', ($) async {
    final harness = setup();
    await open($, harness);

    await $(const Key('task-delete')).tap();
    await $.pumpAndSettle();
    clearInteractions(harness.api);
    await $('Undo').tap();
    await $.pump();

    verify(() => harness.api.restore(const TaskId(fullId))).called(1);
    verify(() => harness.api.tasks(any())).called(1);
  });

  patrolWidgetTest('a restore that finds nothing shows the error', ($) async {
    final harness = setup();
    when(() => harness.api.restore(any())).thenThrow(
      apiFailure(
        NudoApiExceptionKind.notFound,
        body: const ErrorBody(
          error: 'not found',
          code: 'not_found',
          entity: 'task',
          reference: 'abc',
        ),
      ),
    );
    await open($, harness);

    await $(const Key('task-delete')).tap();
    await $.pumpAndSettle();
    await $('Undo').tap();
    await $.pump();
    await $.pump();

    expect($('Task not found: abc'), findsOneWidget);
    expect($('Deleted'), findsNothing);
  });

  patrolWidgetTest('a failed delete keeps the detail open and shows the reason', ($) async {
    final harness = setup();
    when(() => harness.api.deleteTask(any()))
        .thenThrow(apiFailure(NudoApiExceptionKind.unreachable));
    await open($, harness);

    await $(const Key('task-delete')).tap();
    await $.pumpAndSettle();

    expect(find.byKey(title), findsOneWidget);
    expect($('Deleted'), findsNothing);
    expect($("Can't reach the server: check the address and your connection"), findsOneWidget);
  });

  patrolWidgetTest('deleting with an edit in progress sends no edit and keeps the notice', (
    $,
  ) async {
    final harness = setup();
    when(() => harness.api.editTask(any(), any())).thenThrow(
      apiFailure(
        NudoApiExceptionKind.notFound,
        body: const ErrorBody(
          error: 'not found',
          code: 'not_found',
          entity: 'task',
          reference: 'x',
        ),
      ),
    );
    await open($, harness);
    clearInteractions(harness.api);

    await $.tester.enterText(find.byKey(title), 'Half typed');
    await $.pump();
    await $(const Key('task-delete')).tap();
    await $.pumpAndSettle();

    verify(() => harness.api.deleteTask(const TaskId(fullId))).called(1);
    verifyNever(() => harness.api.editTask(any(), any()));
    expect($('Deleted'), findsOneWidget);
    expect($('Undo'), findsOneWidget);
  });

  patrolWidgetTest('a failed delete with an edit discarded shows the saved title, with no notice', (
    $,
  ) async {
    final harness = setup();
    final deletion = Completer<void>();
    when(() => harness.api.deleteTask(any())).thenAnswer((_) => deletion.future);
    await open($, harness);
    clearInteractions(harness.api);

    await $.tester.enterText(find.byKey(title), 'Half typed');
    await $.pump();
    await $(const Key('task-delete')).tap();
    await $.pump();
    FocusManager.instance.primaryFocus?.unfocus();
    await $.pump();
    deletion.completeError(apiFailure(NudoApiExceptionKind.unreachable));
    await $.pumpAndSettle();

    verifyNever(() => harness.api.editTask(any(), any()));
    expect($.tester.widget<TextField>(find.byKey(title)).controller!.text, 'Buy milk');
    expect($('Deleted'), findsNothing);
  });
}
