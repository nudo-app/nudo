import 'dart:async';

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

  group('several tasks', () {
    const due = LocalDate(2026, 11, 28);

    /// Today's tasks: `t1` with `bug` and `urgent`, `t2` with `urgent`, `t3` with none and
    /// `x` in another project. Edits change [tasks], but those that [failing] refuses.
    ({AppHarness harness, List<Task> tasks, List<(String, TaskPatch)> sent}) several({
      Object? Function(String id, TaskPatch patch)? failing,
      Future<void>? held,
    }) {
      registerFallbackValue(const TaskPatch());
      final tasks = [
        aTask('t1', project: 'inbox', due: due, labels: [label('bug'), label('urgent')]),
        aTask('t2', project: 'inbox', due: due, labels: [label('urgent')]),
        aTask('t3', project: 'inbox', due: due),
        aTask('x', project: 'p2', due: due),
      ];
      final sent = <(String, TaskPatch)>[];
      final harness = AppHarness(
        projects: [
          aProject('inbox', kind: ProjectKind.inbox),
          aProject('p2'),
        ],
      );
      when(() => harness.api.tasks(any())).thenAnswer((_) async => [...tasks]);
      when(() => harness.api.labels(any()))
          .thenAnswer((_) async => [summary('docs', 1), summary('bug', 1), summary('urgent', 4)]);
      when(() => harness.api.editTask(any(), any())).thenAnswer((invocation) async {
        final id = invocation.positionalArguments[0] as String;
        final patch = invocation.positionalArguments[1] as TaskPatch;
        sent.add((id, patch));
        await held;
        if (failing?.call(id, patch) case final error?) throw error;
        final at = tasks.indexWhere((task) => task.id.value == id);
        final task = tasks[at];
        return tasks[at] = task.copyWith(
          labels: [
            for (final has in task.labels)
              if (!patch.removeLabels.contains(has.name)) has,
            for (final name in patch.addLabels)
              if (!task.labels.any((has) => has.name == name)) label(name),
          ],
        );
      });
      return (harness: harness, tasks: tasks, sent: sent);
    }

    Future<void> open(PatrolTester $, AppHarness harness, List<String> ids) async {
      await harness.pump($);
      await $(const Key('select')).tap();
      for (final id in ids) {
        await $(Key('task-$id')).tap();
      }
      await $(const Key('selection-labels')).tap();
    }

    Future<void> close(PatrolTester $) async {
      await $.tester.binding.handlePopRoute();
      await $.pumpAndSettle();
    }

    bool dashed(String name) => find
        .descendant(of: find.byKey(Key('label-$name')), matching: find.byIcon(Icons.remove))
        .evaluate()
        .isNotEmpty;

    Map<String, List<String>> labelsOf(List<Task> tasks) => {
      for (final task in tasks) task.id.value: [for (final l in task.labels) l.name]..sort(),
    };

    patrolWidgetTest('a label that only some have shows a dash and says so', ($) async {
      final semantics = $.tester.ensureSemantics();
      final (:harness, tasks: _, :sent) = several();
      await open($, harness, ['t1', 't2']);

      expect(checked($, 'urgent'), isTrue);
      expect(dashed('bug'), isTrue);
      expect(checked($, 'bug'), isFalse);
      expect(
        $.tester.getSemantics(find.byKey(const Key('label-bug'))),
        matchesSemantics(
          label: 'bug',
          hint: 'on some of them',
          hasCheckedState: true,
          isCheckStateMixed: true,
          isButton: false,
          isFocusable: true,
          hasTapAction: true,
          hasFocusAction: true,
        ),
      );
      await close($);
      expect(sent, isEmpty);
      expect($('Undo').exists, isFalse);
      expect($('2 selected'), findsOneWidget);
      semantics.dispose();
    });

    patrolWidgetTest('a partial label goes to all, then off all; undo is the net', ($) async {
      final (:harness, :tasks, :sent) = several();
      final before = labelsOf(tasks);
      await open($, harness, ['t1', 't2', 't3']);

      await $(const Key('label-bug')).tap();
      expect([for (final (id, _) in sent) id], ['t2', 't3']);
      expect(checked($, 'bug'), isTrue);
      sent.clear();
      await $(const Key('label-bug')).tap();
      expect([for (final (id, _) in sent) id], ['t1', 't2', 't3']);
      await close($);

      expect($('Labels changed'), findsOneWidget);
      expect($(const Key('selection-labels')).exists, isFalse);
      sent.clear();
      await $('Undo').tap();
      // Only the task that had it gets it back.
      expect([for (final (id, _) in sent) id], ['t1']);
      expect(labelsOf(tasks), before);
    });

    patrolWidgetTest('going back to how it was leaves no notice and the mode on', ($) async {
      final (:harness, tasks: _, :sent) = several();
      await open($, harness, ['t1', 't2']);

      await $(const Key('label-docs')).tap();
      await $(const Key('label-docs')).tap();
      await close($);

      expect(sent, hasLength(4));
      expect($('Labels changed').exists, isFalse);
      expect($('2 selected'), findsOneWidget);
    });

    patrolWidgetTest('a partial failure shows in the sheet and in the notice', ($) async {
      var fail = true;
      final (:harness, :tasks, :sent) = several(
        failing: (id, _) =>
            fail && id == 't2' ? apiFailure(NudoApiExceptionKind.unreachable) : null,
      );
      final before = labelsOf(tasks);
      await open($, harness, ['t1', 't2', 't3']);

      await $(const Key('label-docs')).tap();
      expect($(const Key('label-failure')).text, startsWith('1 of 3: '));
      expect(dashed('docs'), isTrue);
      await close($);

      expect($(RegExp('^1 of 3: ')), findsOneWidget);
      expect($('3 selected'), findsOneWidget);
      fail = false;
      sent.clear();
      await $('Undo').tap();
      expect([for (final (id, _) in sent) id], ['t1']);
      expect(labelsOf(tasks), before);
    });

    patrolWidgetTest('a label deleted meanwhile does not keep the rest from undoing', ($) async {
      var deleted = false;
      final (:harness, :tasks, sent: _) = several(
        failing: (_, patch) => deleted && patch.removeLabels.contains('docs')
            ? apiFailure(
                NudoApiExceptionKind.notFound,
                body: const ErrorBody(
                  code: 'not_found',
                  error: 'not found',
                  entity: 'label',
                  reference: 'docs',
                ),
              )
            : null,
      );
      await open($, harness, ['t2', 't3']);
      await $(const Key('label-docs')).tap();
      await $(const Key('label-bug')).tap();
      await close($);

      deleted = true;
      await $('Undo').tap();

      expect($("Undone, except: Label not found: 'docs'"), findsOneWidget);
      expect($('Undo').exists, isFalse);
      expect(tasks[1].labels.map((l) => l.name), isNot(contains('bug')));
      expect(tasks[2].labels.map((l) => l.name), isNot(contains('bug')));
    });

    patrolWidgetTest('closing the sheet with a write under way waits for it', ($) async {
      final held = Completer<void>();
      final (:harness, tasks: _, :sent) = several(held: held.future);
      await open($, harness, ['t2', 't3']);
      await $(const Key('label-docs')).tap(settlePolicy: SettlePolicy.noSettle);

      await $.tester.binding.handlePopRoute();
      await $.pump(const Duration(seconds: 1));
      expect($('Labels changed').exists, isFalse);
      held.complete();
      await $.pumpAndSettle();

      expect(sent, hasLength(2));
      expect($('Labels changed'), findsOneWidget);
    });

    patrolWidgetTest('a task deleted while the sheet is open is not written', ($) async {
      final (:harness, :tasks, :sent) = several();
      await open($, harness, ['t2', 't3']);

      tasks.removeWhere((task) => task.id.value == 't3');
      harness.events.add(const LiveChanged());
      // Past the debounce of the reloads.
      await $.pump(const Duration(seconds: 1));
      await $.pumpAndSettle();
      await $(const Key('label-docs')).tap();

      expect([for (final (id, _) in sent) id], ['t2']);
    });

    patrolWidgetTest('tasks of several projects have no labels to share', ($) async {
      final (:harness, tasks: _, sent: _) = several();
      await open($, harness, ['t1', 'x']);

      expect($('Labels belong to a project: select tasks of only one'), findsOneWidget);
      expect($(const Key('label-search')).exists, isFalse);
    });
  });
}
