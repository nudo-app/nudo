import 'dart:async';

import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo/presentation/widgets/task_marks.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;
import 'package:patrol_finders/patrol_finders.dart';

import '../../../../support/app_harness.dart';
import '../../../../support/fakes.dart';

const _factory = [
  StageDef(id: 'open', color: '#112233'),
  StageDef(id: 'needs-input', color: '#445566'),
  StageDef(id: 'ready', color: '#778899'),
  StageDef(id: 'shipping', color: 'not a colour', name: 'Shipping'),
];

void main() {
  const button = Key('task-hand-over');
  const stageText = Key('task-stage');

  setUp(() => registerFallbackValue(const TaskPatch()));

  AppHarness setup(Task task, {List<StageDef> stages = _factory}) {
    final shown = task.copyWith(dueDate: const LocalDate(2026, 11, 28));
    final harness = AppHarness(
      projects: [aProject('inbox', kind: ProjectKind.inbox).copyWith(stages: stages)],
      tasks: [shown],
    );
    when(() => harness.api.task(any())).thenAnswer((_) async => shown);
    when(() => harness.api.editTask(any(), any())).thenAnswer((_) async => shown);
    return harness;
  }

  Task task({String? stage, DateTime? completedAt}) =>
      aTask('t1', project: 'inbox', title: 'Buy milk', stage: stage, completedAt: completedAt);

  /// The list, with the completed section open, which starts collapsed.
  Future<void> list(PatrolTester $, AppHarness harness) async {
    await harness.pump($);
    final completed = $(const Key('section-completedToday'));
    if (completed.exists) await completed.tap();
  }

  Future<void> open(PatrolTester $, AppHarness harness) async {
    await list($, harness);
    await $('Buy milk').tap();
    await $.pumpAndSettle();
  }

  for (final (from, label, to, notice) in <(String?, String, String?, String)>[
    (null, 'Hand over to the agents', 'open', 'Handed to agents (open)'),
    ('open', 'Take back from the agents', null, 'Taken back from agents'),
    ('needs-input', 'Take back from the agents', null, 'Taken back from agents'),
    ('ready', 'Hand over to the agents', 'open', 'Handed to agents (open)'),
  ]) {
    patrolWidgetTest('from ${from ?? 'no stage'} the button sends ${to ?? 'no stage'}', ($) async {
      final harness = setup(task(stage: from));
      await open($, harness);

      expect($(label), findsOneWidget);
      await $(button).tap();

      final patch = TaskPatch(stage: to == null ? const Patch.clear() : Patch.set(to));
      verify(() => harness.api.editTask('t1', patch)).called(1);
      expect($(notice), findsOneWidget);
    });
  }

  for (final (name, refused, notice) in [
    ('another stage', task(stage: 'shipping'), 'Its stage is “Shipping”'),
    (
      'a completed task',
      task(stage: 'open', completedAt: testNow.toUtc()),
      "A completed task can't be opened for agents",
    ),
  ]) {
    patrolWidgetTest('$name warns and writes nothing', ($) async {
      final harness = setup(refused);
      await open($, harness);

      await $(button).tap();

      verifyNever(() => harness.api.editTask(any(), any()));
      expect(find.textContaining(notice), findsOneWidget);
    });
  }

  patrolWidgetTest('the button is inactive while the write is pending', ($) async {
    final harness = setup(task());
    final answer = Completer<Task>();
    when(() => harness.api.editTask(any(), any())).thenAnswer((_) => answer.future);
    await open($, harness);

    await $(button).tap(settlePolicy: SettlePolicy.noSettle);
    await $.pump();

    expect($.tester.widget<OutlinedButton>(find.byKey(button)).onPressed, isNull);
    answer.complete(task());
    await $.pumpAndSettle();
  });

  patrolWidgetTest('without a factory or a stage there is no section', ($) async {
    await open($, setup(task(), stages: _factory.sublist(0, 2)));

    expect($(button), findsNothing);
  });

  patrolWidgetTest('a completed task shows no stage', ($) async {
    await open($, setup(task(stage: 'open', completedAt: testNow.toUtc())));

    expect($(stageText), findsNothing);
    expect($(button), findsOneWidget);
  });

  for (final (stage, name, color) in [
    ('shipping', 'Shipping', null),
    ('needs-input', 'needs input', const Color(0xFF445566)),
    ('mystery', 'mystery', null),
  ]) {
    patrolWidgetTest('the row shows the stage $name', ($) async {
      await setup(task(stage: stage)).pump($);

      final text = $.tester.widget<Text>(
        find.descendant(of: find.byType(TaskMarks), matching: find.text(name)),
      );
      final muted = Theme.of($.tester.element(find.byType(TaskMarks))).colorScheme.onSurfaceVariant;
      expect(text.style?.color, color ?? muted);
    });
  }

  for (final (what, hidden) in [
    ('a completed task', task(stage: 'ready', completedAt: testNow.toUtc())),
    ('an unknown stage', task(stage: 'unknown')),
  ]) {
    patrolWidgetTest('the row of $what has no mark', ($) async {
      await list($, setup(hidden));

      expect($('Buy milk'), findsOneWidget);
      expect(find.byType(TaskMark), findsNothing);
    });
  }
}
