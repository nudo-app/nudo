import 'dart:async';

import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;
import 'package:patrol_finders/patrol_finders.dart';

import '../../../../support/app_harness.dart';
import '../../../../support/fakes.dart';

void main() {
  const field = Key('quick-add');
  const send = Key('quick-add-send');

  AppHarness makeHarness() {
    registerFallbackValue(const NewTask(projectId: ProjectId('p'), title: 't'));
    final harness = AppHarness(
      projects: [
        aProject('inbox', kind: ProjectKind.inbox),
        aProject('work', name: 'Work'),
      ],
    );
    when(() => harness.api.addTask(any())).thenAnswer((_) async => aTask('new'));
    return harness;
  }

  NewTask sent(AppHarness harness) =>
      verify(() => harness.api.addTask(captureAny())).captured.single as NewTask;

  patrolWidgetTest('Today adds to the inbox, due today, and keeps the field open', ($) async {
    final harness = makeHarness();
    await harness.pump($);
    clearInteractions(harness.api);

    await $(field).enterText('  Buy milk  ');
    await $(send).tap();

    final task = sent(harness);
    expect(task.title, 'Buy milk');
    expect(task.projectId, const ProjectId('inbox'));
    expect(task.dueDate, const LocalDate(2026, 11, 28));
    expect(task.id, isNotNull);
    verify(() => harness.api.tasks(any())).called(1);
    expect($.tester.widget<TextField>(find.byType(TextField)).controller!.text, isEmpty);
    expect($.tester.widget<TextField>(find.byType(TextField)).focusNode!.hasFocus, isTrue);
  });

  patrolWidgetTest('the keyboard action sends too', ($) async {
    final harness = makeHarness();
    await harness.pump($);

    await $(field).enterText('From keyboard');
    await $.tester.showKeyboard(find.byKey(field));
    await $.tester.testTextInput.receiveAction(TextInputAction.done);
    await $.pumpAndSettle();

    expect(sent(harness).title, 'From keyboard');
  });

  patrolWidgetTest('an empty title sends nothing', ($) async {
    final harness = makeHarness();
    await harness.pump($);

    await $(field).enterText('   ');
    await $(send).tap();

    verifyNever(() => harness.api.addTask(any()));
  });

  patrolWidgetTest('a failure brings the text back and says why', ($) async {
    final harness = makeHarness();
    await harness.pump($);
    when(() => harness.api.addTask(any()))
        .thenAnswer((_) async => throw apiFailure(NudoApiExceptionKind.unreachable));
    clearInteractions(harness.api);

    await $(field).enterText('Buy milk');
    await $(send).tap();

    expect($.tester.widget<TextField>(find.byType(TextField)).controller!.text, 'Buy milk');
    expect($(find.textContaining("Can't reach the server")), findsOneWidget);
    verifyNever(() => harness.api.tasks(any()));
  });

  patrolWidgetTest('the field waits for the server', ($) async {
    final harness = makeHarness();
    await harness.pump($);
    final answer = Completer<Task>();
    when(() => harness.api.addTask(any())).thenAnswer((_) => answer.future);

    await $(field).enterText('Slow one');
    await $(send).tap();

    // Still editable and focused, so the keyboard stays up; a second confirmation waits.
    final slow = $.tester.widget<TextField>(find.byType(TextField));
    expect(slow.readOnly, isFalse);
    expect(slow.focusNode!.hasFocus, isTrue);
    expect($.tester.widget<IconButton>(find.byKey(send)).onPressed, isNull);
    await $(field).enterText('Second');
    await $.tester.testTextInput.receiveAction(TextInputAction.done);
    await $.pump();
    verify(() => harness.api.addTask(any())).called(1);

    answer.complete(aTask('new'));
    await $.pumpAndSettle();

    expect($.tester.widget<IconButton>(find.byKey(send)).onPressed, isNotNull);
    expect($.tester.widget<TextField>(find.byType(TextField)).controller!.text, 'Second');
  });

  patrolWidgetTest('a failure with a second title typed keeps it and offers the first back', (
    $,
  ) async {
    final harness = makeHarness();
    await harness.pump($);
    final answer = Completer<Task>();
    when(() => harness.api.addTask(any())).thenAnswer((_) => answer.future);

    await $(field).enterText('A');
    await $(send).tap();
    await $(field).enterText('B');
    answer.completeError(apiFailure(NudoApiExceptionKind.unreachable));
    await $.pumpAndSettle();

    String text() => $.tester.widget<TextField>(find.byType(TextField)).controller!.text;
    expect(text(), 'B');
    expect($('Restore text'), findsOneWidget);

    await $('Restore text').tap();

    expect(text(), 'A');
  });

  patrolWidgetTest('All adds to the inbox with no date', ($) async {
    final harness = makeHarness();
    await harness.pump($);
    await $(BackButton).tap();
    await $(const Key('list-all')).tap();

    await $(field).enterText('Somewhere');
    await $(send).tap();

    final task = sent(harness);
    expect(task.projectId, const ProjectId('inbox'));
    expect(task.dueDate, isNull);
  });

  patrolWidgetTest('a project adds to that project with no date', ($) async {
    final harness = makeHarness();
    await harness.pump($);
    await $(BackButton).tap();
    await $('Work').tap();

    await $(field).enterText('For work');
    await $(send).tap();

    final task = sent(harness);
    expect(task.projectId, const ProjectId('work'));
    expect(task.dueDate, isNull);
  });
}
