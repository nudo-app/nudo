import 'package:dio/dio.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;
import 'package:patrol_finders/patrol_finders.dart';

import '../../../../support/app_harness.dart';
import '../../../../support/fakes.dart';

void main() {
  const send = Key('quick-add-send');
  const field = Key('quick-add');
  const addButton = Key('add-task');

  final parent = aTask(
    'parent',
    project: 'inbox',
    title: 'Plan trip',
    due: const LocalDate(2026, 11, 28),
  );
  final first = aTask('s1', project: 'inbox', title: 'Book flight', parent: 'parent');
  final second = aTask(
    's2',
    project: 'inbox',
    title: 'Book hotel',
    parent: 'parent',
    completedAt: DateTime.utc(2026, 11, 28, 7),
  );

  /// A server with `parent` and its two subtasks; the subtask query answers with them.
  AppHarness setup() {
    registerFallbackValue(const NewTask(projectId: ProjectId('x'), title: 'x'));
    registerFallbackValue(const Completion());
    registerFallbackValue(const TaskId('x'));
    final harness = AppHarness(
      projects: [aProject('inbox', kind: ProjectKind.inbox)],
      tasks: [parent],
    );
    when(() => harness.api.tasks(any())).thenAnswer((call) async {
      final filter = call.positionalArguments.single as TaskFilter;
      return filter.parentId == null ? [parent] : [first, second];
    });
    when(() => harness.api.task(any())).thenAnswer((call) async {
      final id = call.positionalArguments.single as String;
      return [parent, first, second].firstWhere((task) => task.id.value == id);
    });
    when(() => harness.api.addTask(any())).thenAnswer((_) async => aTask('new'));
    when(() => harness.api.complete(any(), any())).thenAnswer((_) async => first);
    return harness;
  }

  Future<void> open(PatrolTester $, AppHarness harness, String title) async {
    await harness.pump($);
    await $(title).tap();
    await $.pumpAndSettle();
  }

  Finder checkboxOf(String title) => find.descendant(
    of: find.ancestor(of: find.text(title), matching: find.byType(Row)).first,
    matching: find.byType(InkResponse),
  );

  String fieldText(PatrolTester $) =>
      $.tester.widget<TextField>(find.byKey(field)).controller!.text;

  patrolWidgetTest('the detail lists the subtasks, open and completed', ($) async {
    final harness = setup();
    await open($, harness, 'Plan trip');

    expect($('Book flight'), findsOneWidget);
    expect($('Book hotel'), findsOneWidget);
    final filter = verify(() => harness.api.tasks(captureAny())).captured
        .cast<TaskFilter>()
        .firstWhere((filter) => filter.parentId != null);
    expect(filter.parentId, const TaskId('parent'));
    expect(filter.status, StatusFilter.all);
  });

  patrolWidgetTest('the add button of a task adds a subtask of it', ($) async {
    final harness = setup();
    await open($, harness, 'Plan trip');
    await $(addButton).tap();

    await $.tester.enterText(find.byKey(field), '  Pack bags ');
    await $.tester.tap(find.byKey(send));
    await $.pumpAndSettle();

    final sent = verify(() => harness.api.addTask(captureAny())).captured.single as NewTask;
    expect(sent.parentId, const TaskId('parent'));
    expect(sent.title, 'Pack bags');
    expect(sent.projectId, const ProjectId('inbox'));
    expect(sent.dueDate, isNull);
    expect(fieldText($), isEmpty);
  });

  patrolWidgetTest('tapping a subtask opens its detail, which has the add button too', ($) async {
    final harness = setup();
    await open($, harness, 'Plan trip');

    await $(const Key('subtask-s1')).tap();
    await $.pumpAndSettle();
    verify(() => harness.api.task('s1')).called(1);

    expect(find.byKey(addButton), findsOneWidget);
    expect(find.byKey(const Key('subtask-s2')), findsNothing);
  });

  patrolWidgetTest('a subtask shows three levels below it, with the marker', ($) async {
    final harness = setup();
    final deep = [
      aTask('l1', project: 'inbox', title: 'Level one', parent: 's1'),
      aTask('l2', project: 'inbox', title: 'Level two', parent: 'l1'),
      aTask('l3', project: 'inbox', title: 'Level three', parent: 'l2'),
      aTask('l4', project: 'inbox', title: 'Level four', parent: 'l3', stage: 'needs-input'),
    ];
    when(() => harness.api.tasks(any())).thenAnswer((call) async {
      final filter = call.positionalArguments.single as TaskFilter;
      return switch (filter.parentId?.value) {
        null => [parent],
        's1' => deep,
        _ => [first, ...deep],
      };
    });
    when(() => harness.api.task('s1')).thenAnswer((_) async => first);
    await open($, harness, 'Plan trip');

    await $(const Key('subtask-s1')).tap();
    await $.pumpAndSettle();

    expect($('Subtasks'), findsOneWidget);
    expect($(const Key('subtask-l3')), findsOneWidget);
    expect($(const Key('subtask-l4')), findsNothing);
    expect($('+1'), findsOneWidget);
    expect(find.byIcon(Icons.help_outline), findsOneWidget);
    expect(find.bySemanticsLabel(RegExp('1 more open subtask below')), findsOneWidget);
    expect(find.byKey(addButton), findsOneWidget);
  });

  patrolWidgetTest('a refused subtask shows the reason and keeps the text', ($) async {
    final harness = setup();
    when(() => harness.api.addTask(any())).thenThrow(
      NudoApiException(
        requestOptions: RequestOptions(path: '/'),
        kind: NudoApiExceptionKind.invalid,
        body: const ErrorBody(
          error: 'a subtask cannot have subtasks',
          code: 'invalid',
          reason: 'subtask_too_deep',
        ),
      ),
    );
    await open($, harness, 'Plan trip');
    await $(addButton).tap();
    clearInteractions(harness.api);

    await $.tester.enterText(find.byKey(field), 'Pack bags');
    await $.tester.tap(find.byKey(send));
    await $.pumpAndSettle();

    expect($('Only one level of subtasks is supported'), findsOneWidget);
    expect(fieldText($), 'Pack bags');
    verifyNever(() => harness.api.tasks(any()));
  });

  patrolWidgetTest('the checkbox of a subtask completes it and reloads', ($) async {
    final harness = setup();
    await open($, harness, 'Plan trip');
    clearInteractions(harness.api);

    await $.tester.tap(checkboxOf('Book flight'));
    await $.pumpAndSettle();

    verify(() => harness.api.complete(const TaskId('s1'), any())).called(1);
    verify(() => harness.api.tasks(any())).called(greaterThanOrEqualTo(1));
    expect($('Completed'), findsOneWidget);
  });
}
