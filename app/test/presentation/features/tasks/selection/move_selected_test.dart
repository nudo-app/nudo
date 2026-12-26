import 'dart:async';

import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;
import 'package:patrol_finders/patrol_finders.dart';

import '../../../../support/app_harness.dart';
import '../../../../support/fakes.dart';

const today = LocalDate(2026, 11, 28);

NudoApiException notFound(String entity) => apiFailure(
  NudoApiExceptionKind.notFound,
  body: ErrorBody(code: 'not_found', error: 'not found', entity: entity),
);

void main() {
  setUpAll(() {
    registerFallbackValue(const TaskPatch());
    registerFallbackValue(const TaskId(''));
  });

  /// Today's tasks of the inbox, `a` with the subtask `b`, `c` and `d` apart, and the project
  /// `p2`. Edits change [tasks], which a reload brings, but those that [failing] refuses.
  ({AppHarness harness, List<Task> tasks, List<(String, TaskPatch)> sent}) movable({
    List<Task>? of,
    List<ProjectSummary>? projects,
    Object? Function(String id, TaskPatch patch)? failing,
    Future<void>? held,
  }) {
    final tasks =
        of ??
        [
          aTask('a', project: 'inbox', title: 'Alpha', due: today),
          aTask('b', project: 'inbox', title: 'Beta', parent: 'a'),
          aTask('c', project: 'inbox', title: 'Gamma', due: today),
          aTask('d', project: 'inbox', title: 'Delta', due: today),
        ];
    final sent = <(String, TaskPatch)>[];
    final harness = AppHarness(
      projects: projects ?? [aProject('inbox', kind: ProjectKind.inbox), aProject('p2')],
    );
    when(() => harness.api.tasks(any())).thenAnswer((_) async => [...tasks]);
    when(() => harness.api.editTask(any(), any())).thenAnswer((invocation) async {
      final id = invocation.positionalArguments[0] as String;
      final patch = invocation.positionalArguments[1] as TaskPatch;
      sent.add((id, patch));
      await held;
      if (failing?.call(id, patch) case final error?) throw error;
      final at = tasks.indexWhere((task) => task.id.value == id);
      var task = tasks[at];
      if (patch.projectId case final project?) task = task.copyWith(projectId: project);
      task = switch (patch.parentId) {
        SetValue(:final value) => task.copyWith(parentId: value),
        Clear() => task.copyWith(parentId: null),
        _ => task,
      };
      return tasks[at] = task;
    });
    return (harness: harness, tasks: tasks, sent: sent);
  }

  Future<void> select(PatrolTester $, List<String> ids) async {
    await $(const Key('select')).tap();
    for (final id in ids) {
      await $(Key('task-$id')).tap();
    }
  }

  Future<void> moveTo(PatrolTester $, String key) async {
    await $(const Key('selection-move')).tap();
    await $(Key(key)).tap();
  }

  List<String> ids(List<(String, TaskPatch)> sent) => [for (final (id, _) in sent) id];

  patrolWidgetTest('moves the roots in order, and undo puts them back', ($) async {
    final (:harness, :tasks, :sent) = movable();
    await harness.pump($);
    await select($, ['a', 'b', 'c']);

    await moveTo($, 'move-project-p2');

    expect(ids(sent), ['a', 'c']);
    expect($('3 tasks moved'), findsOneWidget);
    expect($(const Key('selection-move')).exists, isFalse);

    sent.clear();
    await $('Undo').tap();
    expect(ids(sent), ['a', 'c']);
    expect(tasks.map((task) => task.projectId.value).toSet(), {'inbox'});
  });

  patrolWidgetTest('those already at the destination are not sent', ($) async {
    final (:harness, tasks: _, :sent) = movable(
      of: [
        aTask('a', project: 'inbox', title: 'Alpha', due: today),
        aTask('b', project: 'inbox', title: 'Beta', parent: 'a', due: today),
        aTask('c', project: 'inbox', title: 'Gamma', due: today),
        aTask('d', project: 'inbox', title: 'Delta', parent: 'c', due: today),
      ],
    );
    await harness.pump($);
    await select($, ['b', 'd']);

    await moveTo($, 'move-task-a');

    expect(ids(sent), ['d']);
    expect($('1 task moved'), findsOneWidget);
  });

  patrolWidgetTest('a failure says how many moved and undoes those', ($) async {
    var fail = true;
    final (:harness, tasks: _, :sent) = movable(
      failing: (id, _) => fail && id == 'c' ? apiFailure(NudoApiExceptionKind.unreachable) : null,
    );
    await harness.pump($);
    await select($, ['a', 'c', 'd']);

    await moveTo($, 'move-project-p2');

    expect(ids(sent), ['a', 'c']);
    expect($(RegExp('^1 of 3: ')), findsOneWidget);
    expect($('2 selected'), findsOneWidget);

    fail = false;
    sent.clear();
    await $('Undo').tap();
    expect(ids(sent), ['a']);
  });

  patrolWidgetTest('an undo whose old parent is gone does not say the task is', ($) async {
    var gone = false;
    final (:harness, tasks: _, :sent) = movable(
      of: [
        aTask('p', project: 'inbox', title: 'Parent'),
        aTask('a', project: 'inbox', title: 'Alpha', parent: 'p', due: today),
        aTask('c', project: 'inbox', title: 'Gamma', parent: 'p', due: today),
      ],
      failing: (_, _) => gone ? notFound('task') : null,
    );
    when(() => harness.api.task(any())).thenAnswer((i) async => aTask('a', project: 'inbox'));
    await harness.pump($);
    await select($, ['a', 'c']);
    await moveTo($, 'move-top-level');

    gone = true;
    sent.clear();
    await $('Undo').tap();

    expect(ids(sent), ['a', 'c']);
    expect($('0 of 2 undone: The place it was in no longer exists'), findsOneWidget);
    expect($('Undo').exists, isFalse);
  });

  patrolWidgetTest('with nowhere to move them it only says so', ($) async {
    final (:harness, tasks: _, sent: _) = movable(
      projects: [aProject('inbox', kind: ProjectKind.inbox)],
      of: [
        aTask('a', project: 'inbox', title: 'Alpha', due: today),
        aTask('c', project: 'inbox', title: 'Gamma', due: today),
      ],
    );
    await harness.pump($);
    await select($, ['a', 'c']);

    await $(const Key('selection-move')).tap();

    expect($('There is nowhere to move them'), findsOneWidget);
    expect($(const Key('move-search')).exists, isFalse);
    expect($('2 selected'), findsOneWidget);
  });

  patrolWidgetTest('a task deleted while the sheet is open is not moved', ($) async {
    final (:harness, :tasks, :sent) = movable();
    await harness.pump($);
    await select($, ['a', 'c']);
    await $(const Key('selection-move')).tap();

    tasks.removeWhere((task) => task.id.value == 'c');
    harness.events.add(const LiveChanged());
    // Past the debounce of the reloads.
    await $.pump(const Duration(seconds: 1));
    await $.pumpAndSettle();
    await $(const Key('move-project-p2')).tap();

    expect(ids(sent), ['a']);
  });

  patrolWidgetTest('closing the mode meanwhile keeps the notice with Undo', ($) async {
    final held = Completer<void>();
    final (:harness, tasks: _, :sent) = movable(held: held.future);
    await harness.pump($);
    await select($, ['a', 'c']);
    await $(const Key('selection-move')).tap();
    await $(const Key('move-project-p2')).tap(settlePolicy: SettlePolicy.noSettle);
    await $.pump(const Duration(seconds: 1));

    await $(const Key('selection-close')).tap(settlePolicy: SettlePolicy.noSettle);
    held.complete();
    await $.pumpAndSettle();

    expect(ids(sent), ['a', 'c']);
    expect($('2 tasks moved'), findsOneWidget);
    expect($('Undo'), findsOneWidget);
  });

  patrolWidgetTest('the bar fits large text on a narrow screen', ($) async {
    final (:harness, tasks: _, sent: _) = movable();
    $.tester.view.physicalSize = const Size(320, 640);
    $.tester.view.devicePixelRatio = 1;
    $.tester.platformDispatcher.textScaleFactorTestValue = 2;
    addTearDown($.tester.view.reset);
    addTearDown($.tester.platformDispatcher.clearAllTestValues);
    await harness.pump($);
    await select($, []);

    expect($.tester.takeException(), isNull);
    for (final key in ['move', 'labels', 'delete', 'hand-over']) {
      expect($(Key('selection-$key')).hitTestable(), findsOneWidget);
    }
  });
}
