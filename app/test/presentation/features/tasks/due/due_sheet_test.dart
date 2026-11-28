import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;
import 'package:patrol_finders/patrol_finders.dart';

import '../../../../support/app_harness.dart';
import '../../../../support/fakes.dart';

void main() {
  // The device's today is Saturday 2026-11-28 (see testNow).
  AppHarness setup({LocalDate? due = const LocalDate(2026, 11, 28), LocalTime? time}) {
    registerFallbackValue(const TaskPatch());
    final task = aTask('t1', project: 'inbox', title: 'Buy milk', due: due, time: time);
    final harness = AppHarness(
      projects: [aProject('inbox', kind: ProjectKind.inbox)],
      tasks: [task],
    );
    when(() => harness.api.task(any())).thenAnswer((_) async => task);
    when(() => harness.api.editTask(any(), any())).thenAnswer((_) async => task);
    return harness;
  }

  Future<void> openTask(PatrolTester $, AppHarness harness, {bool inAll = false}) async {
    await harness.pump($);
    if (inAll) {
      // A task with no date is not in Today.
      await $(BackButton).tap();
      await $(const Key('list-all')).tap();
    }
    await $('Buy milk').tap();
    await $.pumpAndSettle();
  }

  Future<void> openSheet(PatrolTester $, AppHarness harness, {bool inAll = false}) async {
    await openTask($, harness, inAll: inAll);
    clearInteractions(harness.api);
    await $(const Key('task-due')).tap();
    await $.pumpAndSettle();
  }

  Map<String, dynamic> sentJson(AppHarness harness) {
    final patch = verify(() => harness.api.editTask('t1', captureAny())).captured.single;
    return (patch as TaskPatch).toJson();
  }

  patrolWidgetTest('the row shows the date and the time of the task', ($) async {
    final harness = setup(time: const LocalTime(9, 30));
    await openTask($, harness);

    expect(
      find.descendant(of: find.byKey(const Key('task-due')), matching: find.text('Today · 09:30')),
      findsOneWidget,
    );
  });

  patrolWidgetTest('Tomorrow sets the date and leaves the time out', ($) async {
    final harness = setup(time: const LocalTime(9, 30));
    await openSheet($, harness);

    await $(const Key('due-tomorrow')).tap();
    await $.pumpAndSettle();

    final json = sentJson(harness);
    expect(json['due_date'], '2026-11-29');
    expect(json.containsKey('due_time'), isFalse);
    // The subtask list reads again too; only the snapshot reload has no parent.
    final loads = verify(() => harness.api.tasks(captureAny())).captured.cast<TaskFilter>();
    expect(loads.where((filter) => filter.parentId == null), hasLength(1));
  });

  patrolWidgetTest('Next Monday on a Saturday is the 30th', ($) async {
    final harness = setup();
    await openSheet($, harness);

    await $(const Key('due-nextMonday')).tap();
    await $.pumpAndSettle();

    expect(sentJson(harness)['due_date'], '2026-11-30');
  });

  patrolWidgetTest('No date sends a null date', ($) async {
    final harness = setup(time: const LocalTime(9, 30));
    await openSheet($, harness);

    await $(const Key('due-none')).tap();
    await $.pumpAndSettle();

    final json = sentJson(harness);
    expect(json.containsKey('due_date'), isTrue);
    expect(json['due_date'], isNull);
    expect(json.containsKey('due_time'), isFalse);
  });

  patrolWidgetTest('choosing the date the task already has sends nothing', ($) async {
    final harness = setup();
    await openSheet($, harness);

    await $(const Key('due-today')).tap();
    await $.pumpAndSettle();

    verifyNever(() => harness.api.editTask(any(), any()));
  });

  patrolWidgetTest('dismissing the sheet sends nothing', ($) async {
    final harness = setup();
    await openSheet($, harness);

    await $.tester.tapAt(const Offset(10, 10));
    await $.pumpAndSettle();

    expect(find.byKey(const Key('due-today')), findsNothing);
    verifyNever(() => harness.api.editTask(any(), any()));
  });

  patrolWidgetTest('the date picker sets the date it returns', ($) async {
    final harness = setup();
    await openSheet($, harness);

    await $(const Key('due-pick-date')).tap();
    await $.pumpAndSettle();
    await $('30').tap();
    await $('OK').tap();
    await $.pumpAndSettle();

    expect(sentJson(harness)['due_date'], '2026-11-30');
  });

  patrolWidgetTest('the date picker opens on a task due years ago', ($) async {
    final harness = setup(due: const LocalDate(2020, 3, 15));
    await openSheet($, harness, inAll: true);

    await $(const Key('due-pick-date')).tap();
    await $.pumpAndSettle();
    expect(find.byType(DatePickerDialog), findsOneWidget);
    await $('OK').tap();
    await $.pumpAndSettle();

    // The same date: nothing to send.
    verifyNever(() => harness.api.editTask(any(), any()));
  });

  patrolWidgetTest('the time picker sets the time and leaves the date out', ($) async {
    final harness = setup();
    await openSheet($, harness);

    await $(const Key('due-pick-time')).tap();
    await $.pumpAndSettle();
    await $('OK').tap();
    await $.pumpAndSettle();

    final json = sentJson(harness);
    expect(json['due_time'], '09:00:00');
    expect(json.containsKey('due_date'), isFalse);
  });

  patrolWidgetTest('Remove time sends a null time and leaves the date out', ($) async {
    final harness = setup(time: const LocalTime(9, 30));
    await openSheet($, harness);

    await $(const Key('due-remove-time')).tap();
    await $.pumpAndSettle();

    final json = sentJson(harness);
    expect(json.containsKey('due_time'), isTrue);
    expect(json['due_time'], isNull);
    expect(json.containsKey('due_date'), isFalse);
  });

  patrolWidgetTest('a task with no date has no time to set or remove', ($) async {
    final harness = setup(due: null);
    await openSheet($, harness, inAll: true);

    expect(find.byKey(const Key('due-remove-time')), findsNothing);
    await $(const Key('due-pick-time')).tap();
    await $.pumpAndSettle();
    expect(find.text('OK'), findsNothing);
  });
}
