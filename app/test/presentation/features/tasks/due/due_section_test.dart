import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;
import 'package:patrol_finders/patrol_finders.dart';

import '../../../../support/app_harness.dart';
import '../../../../support/fakes.dart';

/// The one-tap date buttons of the task detail. The device's today is 28 November 2026.
void main() {
  const today = Key('due-quick-today');
  const postpone = Key('due-quick-postpone');
  const forward = Key('due-quick-forward');

  /// Opens the detail of a task due on [due] at [time].
  Future<AppHarness> open(PatrolTester $, {LocalDate? due, LocalTime? time}) async {
    registerFallbackValue(const TaskPatch());
    final task = aTask('t1', project: 'inbox', title: 'Buy milk', due: due, time: time);
    final harness = AppHarness(
      projects: [aProject('inbox', kind: ProjectKind.inbox)],
      tasks: [task],
    );
    when(() => harness.api.task(any())).thenAnswer((_) async => task);
    when(() => harness.api.editTask(any(), any())).thenAnswer((_) async => task);
    await harness.pump($);
    // A task with no date or a later one is not in Today.
    if (due == null || due.compareTo(const LocalDate(2026, 11, 28)) > 0) {
      await $(BackButton).tap();
      await $(const Key('list-all')).tap();
    }
    await $('Buy milk').tap();
    await $.pumpAndSettle();
    return harness;
  }

  Map<String, Object?> sent(AppHarness harness) =>
      (verify(() => harness.api.editTask('t1', captureAny())).captured.single as TaskPatch)
          .toJson();

  /// The patch that changes the date to [date] and nothing else.
  Map<String, Object?> onlyDate(String date) => const TaskPatch().toJson()..['due_date'] = date;

  patrolWidgetTest('Due today sends only the date', ($) async {
    final harness = await open($, due: const LocalDate(2026, 11, 2), time: const LocalTime(9, 0));

    await $(today).tap();

    expect(sent(harness), onlyDate('2026-11-28'));
  });

  patrolWidgetTest('postponing an overdue task gives tomorrow', ($) async {
    final harness = await open($, due: const LocalDate(2026, 11, 2));

    await $(postpone).tap();

    expect(sent(harness), onlyDate('2026-11-29'));
  });

  patrolWidgetTest('bringing forward takes one day off the date', ($) async {
    final harness = await open($, due: const LocalDate(2026, 11, 28));

    expect($(today), findsNothing);
    await $(forward).tap();

    expect(sent(harness), onlyDate('2026-11-27'));
  });

  patrolWidgetTest('a task with no date cannot be brought forward', ($) async {
    final harness = await open($);

    expect($(today), findsOneWidget);
    expect($(forward), findsNothing);
    await $(postpone).tap();

    expect(sent(harness), onlyDate('2026-11-29'));
  });
}
