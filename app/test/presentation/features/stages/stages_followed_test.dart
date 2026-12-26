import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo/domain/last_view.dart';
import 'package:nudo/domain/stage_list.dart';
import 'package:nudo/domain/view_settings.dart';
import 'package:nudo_api/nudo_api.dart';
import 'package:patrol_finders/patrol_finders.dart';

import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';

/// What is open when the stages of its project change elsewhere.
void main() {
  final template = withTemplate(mandatoryStages);
  var stages = template;
  var tasks = <Task>[];

  Future<AppHarness> pump(PatrolTester $) async {
    stages = template;
    tasks = [
      aTask('a', title: 'Write it', stage: 'ready'),
      aTask('b', title: 'Read it', stage: 'planning'),
    ];
    final harness = AppHarness(lastView: const ProjectView(ProjectId('p1')));
    harness.storage.settings = const ViewSettings(factory: true);
    when(() => harness.api.projects(any())).thenAnswer(
      (_) async => [aProject('inbox', kind: ProjectKind.inbox), aProject('p1', stages: stages)],
    );
    when(() => harness.api.tasks(any())).thenAnswer((_) async => tasks);
    registerFallbackValue(const TaskId('t'));
    when(() => harness.api.task(any())).thenAnswer((_) async => tasks.first);
    await harness.pump($);
    return harness;
  }

  Future<void> change(
    PatrolTester $,
    AppHarness harness,
    List<StageDef> next, [
    List<Task>? moved,
  ]) async {
    stages = next;
    tasks = moved ?? tasks;
    harness.events.add(const LiveChanged());
    // Past the debounce of the reloads.
    await $.pump(const Duration(seconds: 1));
    await $.pumpAndSettle();
  }

  double top(PatrolTester $, String stage) =>
      $.tester.getTopLeft(find.byKey(Key('section-stage-$stage'))).dy;

  patrolWidgetTest('the stage view follows a rename, a new order and a deletion', ($) async {
    final harness = await pump($);
    expect(top($, 'planning'), lessThan(top($, 'ready')));

    await change(
      $,
      harness,
      movedAfter(edited(template, 'ready', (stage) => stage.copyWith(name: 'Go')), 'ready', 'open'),
    );

    expect($('Go'), findsWidgets);
    expect(top($, 'ready'), lessThan(top($, 'planning')));

    await change($, harness, without(stages, 'ready'), [
      aTask('a', title: 'Write it', stage: 'open'),
      aTask('b', title: 'Read it', stage: 'planning'),
    ]);

    expect($(const Key('section-stage-ready')).exists, isFalse);
    expect($(const Key('section-stage-open')), findsOneWidget);
    expect($.tester.takeException(), isNull);
  });

  patrolWidgetTest('an open task follows its stage, renamed and then deleted', ($) async {
    final harness = await pump($);
    await $('Write it').tap();
    String? shown() => $.tester.widget<Text>(find.byKey(const Key('task-stage'))).data;
    expect(shown(), 'ready');

    await change($, harness, edited(template, 'ready', (stage) => stage.copyWith(name: 'Go')));

    expect(shown(), 'Go');

    await change($, harness, without(template, 'ready'), [aTask('a', title: 'Write it')]);

    expect($(const Key('task-stage')).exists, isFalse);
    expect($(const Key('task-hand-over')), findsOneWidget);
    expect($.tester.takeException(), isNull);
  });
}
