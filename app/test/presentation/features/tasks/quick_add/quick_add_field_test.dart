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

  /// Opens the sheet with the field, as the view's add button does.
  Future<void> openAdder(PatrolTester $) => $(const Key('add-task')).tap();

  NewTask sent(AppHarness harness) =>
      verify(() => harness.api.addTask(captureAny())).captured.single as NewTask;

  patrolWidgetTest('the field stays hidden until the add button opens it', ($) async {
    await makeHarness().pump($);
    expect($(field), findsNothing);

    await openAdder($);

    expect($(field), findsOneWidget);
    expect($.tester.widget<TextField>(find.byKey(field)).focusNode!.hasFocus, isTrue);
  });

  patrolWidgetTest('Today adds to the inbox, due today, and keeps the field open', ($) async {
    final harness = makeHarness();
    await harness.pump($);
    clearInteractions(harness.api);

    await openAdder($);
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

    await openAdder($);
    await $(field).enterText('From keyboard');
    await $.tester.showKeyboard(find.byKey(field));
    await $.tester.testTextInput.receiveAction(TextInputAction.done);
    await $.pumpAndSettle();

    expect(sent(harness).title, 'From keyboard');
  });

  patrolWidgetTest('an empty title sends nothing', ($) async {
    final harness = makeHarness();
    await harness.pump($);

    await openAdder($);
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

    await openAdder($);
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

    await openAdder($);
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

    await openAdder($);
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

    await openAdder($);
    await $(field).enterText('Somewhere');
    await $(send).tap();

    final task = sent(harness);
    expect(task.projectId, const ProjectId('inbox'));
    expect(task.dueDate, isNull);
  });

  patrolWidgetTest('the chips set the date of the next task only', ($) async {
    final harness = makeHarness();
    await harness.pump($);

    // Today is the default in the Today view.
    await openAdder($);
    expect($.tester.widget<ChoiceChip>(find.byKey(const Key('due-today'))).selected, isTrue);
    await $(const Key('due-nextMonday')).tap();
    await $(field).enterText('Monday thing');
    await $(send).tap();
    expect(sent(harness).dueDate, const LocalDate(2026, 11, 30));

    expect($.tester.widget<ChoiceChip>(find.byKey(const Key('due-today'))).selected, isTrue);
    clearInteractions(harness.api);
    await $(field).enterText('Today thing');
    await $(send).tap();
    expect(sent(harness).dueDate, const LocalDate(2026, 11, 28));
  });

  patrolWidgetTest('a failed add keeps the chosen date for the resend', ($) async {
    final harness = makeHarness();
    await harness.pump($);
    when(() => harness.api.addTask(any()))
        .thenAnswer((_) async => throw apiFailure(NudoApiExceptionKind.unreachable));

    await openAdder($);
    await $(const Key('due-nextMonday')).tap();
    await $(field).enterText('Retry me');
    await $(send).tap();
    expect($.tester.widget<ChoiceChip>(find.byKey(const Key('due-nextMonday'))).selected, isTrue);

    when(() => harness.api.addTask(any())).thenAnswer((_) async => aTask('new'));
    clearInteractions(harness.api);
    await $(send).tap();

    expect(sent(harness).dueDate, const LocalDate(2026, 11, 30));
  });

  patrolWidgetTest('a chip tapped while the add is on its way is kept', ($) async {
    final harness = makeHarness();
    await harness.pump($);
    final answer = Completer<Task>();
    when(() => harness.api.addTask(any())).thenAnswer((_) => answer.future);

    await openAdder($);
    await $(field).enterText('Slow');
    await $(send).tap();
    await $(const Key('due-tomorrow')).tap();
    answer.complete(aTask('new'));
    await $.pumpAndSettle();

    expect($.tester.widget<ChoiceChip>(find.byKey(const Key('due-tomorrow'))).selected, isTrue);
  });

  patrolWidgetTest('No date adds a task with no date even in Today', ($) async {
    final harness = makeHarness();
    await harness.pump($);

    await openAdder($);
    await $(const Key('due-none')).tap();
    await $(field).enterText('Someday');
    await $(send).tap();

    expect(sent(harness).dueDate, isNull);
  });

  patrolWidgetTest('a project adds to that project with no date', ($) async {
    final harness = makeHarness();
    await harness.pump($);
    await $(BackButton).tap();
    await $('Work').tap();

    await openAdder($);
    await $(field).enterText('For work');
    await $(send).tap();

    final task = sent(harness);
    expect(task.projectId, const ProjectId('work'));
    expect(task.dueDate, isNull);
  });

  patrolWidgetTest('chosen labels go with the task by name and are cleared after', ($) async {
    final harness = makeHarness();
    when(() => harness.api.labels(const ProjectId('work'))).thenAnswer(
      (_) async => [
        LabelSummary(
          id: const LabelId('l1'),
          projectId: const ProjectId('work'),
          name: 'bug',
          color: 'b60205',
          openTasks: 1,
        ),
      ],
    );
    await harness.pump($);
    await $(BackButton).tap();
    await $('Work').tap();

    await openAdder($);
    await $(const Key('quick-add-labels')).tap();
    await $.pumpAndSettle();
    await $(const Key('label-bug')).tap();
    await $.tester.enterText(find.byKey(const Key('label-search')), 'ideas');
    await $.pumpAndSettle();
    await $(const Key('label-create')).tap();
    await $.pumpAndSettle();
    // Nothing is sent from the sheet: the names wait for the task.
    registerFallbackValue(const TaskPatch());
    verifyNever(() => harness.api.editTask(any(), any()));
    await $.tester.tapAt(const Offset(10, 10));
    await $.pumpAndSettle();

    await $(field).enterText('Labelled');
    await $(send).tap();

    expect(sent(harness).labels, ['bug', 'ideas']);
    clearInteractions(harness.api);

    await $(field).enterText('Plain');
    await $(send).tap();
    expect(sent(harness).labels, isEmpty);
  });

  patrolWidgetTest('a failed add keeps the labels, and a retry sends them', ($) async {
    final harness = makeHarness();
    when(() => harness.api.labels(const ProjectId('work'))).thenAnswer((_) async => const []);
    when(() => harness.api.addTask(any())).thenThrow(apiFailure(NudoApiExceptionKind.unreachable));
    await harness.pump($);
    await $(BackButton).tap();
    await $('Work').tap();

    await openAdder($);
    await $(const Key('quick-add-labels')).tap();
    await $.pumpAndSettle();
    await $.tester.enterText(find.byKey(const Key('label-search')), 'bug');
    await $.pumpAndSettle();
    await $(const Key('label-create')).tap();
    await $.pumpAndSettle();
    await $.tester.tapAt(const Offset(10, 10));
    await $.pumpAndSettle();
    await $(field).enterText('Will fail');
    await $(send).tap();

    expect($.tester.widget<TextField>(find.byKey(field)).controller!.text, 'Will fail');
    expect($(Badge), findsOneWidget);
    clearInteractions(harness.api);
    when(() => harness.api.addTask(any())).thenAnswer((_) async => aTask('new'));
    await $(send).tap();

    expect(sent(harness).labels, ['bug']);
  });

  patrolWidgetTest(
    'a failed add keeps the labels chosen, as it keeps the date, while a new title is typed',
    ($) async {
      final harness = makeHarness();
      when(() => harness.api.labels(const ProjectId('work'))).thenAnswer((_) async => const []);
      final gate = Completer<void>();
      when(() => harness.api.addTask(any())).thenAnswer((_) async {
        await gate.future;
        throw apiFailure(NudoApiExceptionKind.unreachable);
      });
      await harness.pump($);
      await $(BackButton).tap();
      await $('Work').tap();

      await openAdder($);
      await $(const Key('quick-add-labels')).tap();
      await $.pumpAndSettle();
      await $.tester.enterText(find.byKey(const Key('label-search')), 'bug');
      await $.pumpAndSettle();
      await $(const Key('label-create')).tap();
      await $.pumpAndSettle();
      await $.tester.tapAt(const Offset(10, 10));
      await $.pumpAndSettle();
      await $(field).enterText('First');
      await $(send).tap();
      await $.tester.enterText(find.byKey(field), 'Second');
      await $.pump();
      gate.complete();
      await $.pumpAndSettle();

      expect($.tester.widget<TextField>(find.byKey(field)).controller!.text, 'Second');
      // Nothing was reset: the labels are still chosen.
      expect($.tester.widget<Badge>(find.byType(Badge)).isLabelVisible, isTrue);
      // The notice offers the first title back.
      await $('Restore text').tap();
      expect($.tester.widget<TextField>(find.byKey(field)).controller!.text, 'First');
    },
  );

  group('@date in the text', () {
    String text(PatrolTester $) => $.tester.widget<TextField>(find.byKey(field)).controller!.text;

    bool chosen(PatrolTester $, String chip) =>
        $.tester.widget<ChoiceChip>(find.byKey(Key(chip))).selected;

    patrolWidgetTest('wins over the date of the view and its chips', ($) async {
      final harness = makeHarness();
      await harness.pump($);
      await openAdder($);
      await $(const Key('due-none')).tap();

      await $(field).enterText('Buy milk @tomorrow');
      await $.pump();
      expect(chosen($, 'due-tomorrow'), isTrue);
      expect(chosen($, 'due-none'), isFalse);
      await $(send).tap();

      final task = sent(harness);
      expect(task.title, 'Buy milk');
      expect(task.dueDate, const LocalDate(2026, 11, 29));
      expect(text($), isEmpty);
      expect(chosen($, 'due-today'), isTrue);
    });

    patrolWidgetTest('is taken off the text by a chip tapped afterwards', ($) async {
      final harness = makeHarness();
      await harness.pump($);
      await openAdder($);

      await $(field).enterText('Buy milk @fri');
      await $(const Key('due-tomorrow')).tap();

      expect(text($), 'Buy milk');
      await $(send).tap();
      expect(sent(harness).dueDate, const LocalDate(2026, 11, 29));
    });

    patrolWidgetTest('that is not a date stops the add and says so', ($) async {
      final harness = makeHarness();
      await harness.pump($);
      await openAdder($);

      await $(field).enterText('Buy milk @someday');
      await $(send).tap();

      verifyNever(() => harness.api.addTask(any()));
      expect(text($), 'Buy milk @someday');
      expect($("Unrecognized date: 'someday'"), findsOneWidget);
      // A chip leaves a word that is not a date where it is.
      await $(const Key('due-tomorrow')).tap();
      expect(text($), 'Buy milk @someday');
    });

    patrolWidgetTest('alone asks for a title', ($) async {
      final harness = makeHarness();
      await harness.pump($);
      await openAdder($);

      await $(field).enterText('@today');
      await $(send).tap();

      verifyNever(() => harness.api.addTask(any()));
      expect(text($), '@today');
      expect($('A task needs a title'), findsOneWidget);
    });

    patrolWidgetTest('comes back with the text when sending fails', ($) async {
      final harness = makeHarness();
      when(() => harness.api.addTask(any()))
          .thenThrow(apiFailure(NudoApiExceptionKind.unreachable));
      await harness.pump($);
      await openAdder($);

      await $(field).enterText('Buy milk @fri');
      await $(send).tap();

      expect(text($), 'Buy milk @fri');
    });

    patrolWidgetTest('dates a subtask too', ($) async {
      final harness = makeHarness();
      final parent = aTask(
        'p1',
        project: 'inbox',
        title: 'Trip',
        due: const LocalDate(2026, 11, 28),
      );
      when(() => harness.api.tasks(any())).thenAnswer((call) async {
        final filter = call.positionalArguments.first as TaskFilter;
        return filter.parentId == null ? [parent] : <Task>[];
      });
      when(() => harness.api.task(any())).thenAnswer((_) async => parent);
      await harness.pump($);
      await $('Trip').tap();
      await openAdder($);

      await $(field).enterText('Book flight @+3d');
      await $(send).tap();

      final task = sent(harness);
      expect(task.parentId, const TaskId('p1'));
      expect(task.title, 'Book flight');
      expect(task.dueDate, const LocalDate(2026, 12, 1));
    });
  });
}
