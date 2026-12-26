import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo/domain/app_settings.dart';
import 'package:nudo_api/nudo_api.dart';
import 'package:patrol_finders/patrol_finders.dart';

import '../../../../support/app_harness.dart';
import '../../../../support/fakes.dart';

void main() {
  // Only the compact density has room of its own around a row.
  patrolWidgetTest('a tap around a row marks it in the mode, and opens it outside', ($) async {
    final harness = AppHarness(
      tasks: [
        aTask('a', title: 'Alpha', due: const LocalDate(2026, 11, 28)),
        aTask('b', title: 'Beta', parent: 'a'),
      ],
    )..storage.looks = const AppSettings(density: AppDensity.compact);
    when(() => harness.api.task(any()))
        .thenAnswer((_) async => aTask('a', title: 'Alpha', due: const LocalDate(2026, 11, 28)));
    await harness.pump($);

    /// Taps the area of the row, above and before the checkbox and the title.
    Future<void> tapAround() async {
      final area = $.tester.getRect(find.byKey(const Key('task-area-a')));
      await $.tester.tapAt(area.topLeft + const Offset(1, 1));
      await $.pumpAndSettle();
    }

    await $(const Key('select')).tap();
    await tapAround();
    expect($('1 selected'), findsOneWidget);
    expect($(const Key('task-title')).exists, isFalse);
    await tapAround();
    expect($('0 selected'), findsOneWidget);

    await $(const Key('selection-close')).tap();
    await tapAround();
    expect($(const Key('task-title')), findsOneWidget);
  });
}
