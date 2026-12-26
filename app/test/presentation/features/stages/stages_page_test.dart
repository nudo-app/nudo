import 'dart:async';

import 'package:flutter/semantics.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo/domain/last_view.dart';
import 'package:nudo/domain/stage_list.dart';
import 'package:nudo/presentation/features/stages/stages_page.dart';
import 'package:nudo_api/nudo_api.dart';
import 'package:patrol_finders/patrol_finders.dart';

import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';

const _project = ProjectId('p1');

final _template = withTemplate(mandatoryStages);

Finder _row(String id) => find.byKey(ValueKey('stage-row-$id'));

Finder _handle(String id) => find.byKey(ValueKey('stage-handle-$id'));

final _name = find.byKey(const Key('stage-name'));
final _color = find.byKey(const Key('stage-color'));
final _save = find.byKey(const Key('stage-save'));
final _delete = find.byKey(const Key('stage-delete'));
final _add = find.byKey(const Key('stage-add'));
final _id = find.byKey(const Key('stage-id'));
final _addConfirm = find.byKey(const Key('stage-add-confirm'));
final _templateButton = find.byKey(const Key('stage-template'));
final _confirm = find.byKey(const Key('confirm'));

/// A server with one project, whose stages follow what is written.
class _Server {
  _Server({List<StageDef>? stages, this.tasks = const [], this.role = Role.owner})
    : stages = stages ?? _template {
    harness = AppHarness(lastView: const ProjectView(_project));
    registerFallbackValue(const ProjectId('p'));
    registerFallbackValue(const SetStages(stages: []));
    when(() => harness.api.projects(any())).thenAnswer((_) async {
      await holdRead?.future;
      if (readFailure case final failure?) throw failure;
      return [
        aProject('inbox', kind: ProjectKind.inbox),
        aProject('p1', name: 'Home', role: role, stages: this.stages),
      ];
    });
    when(() => harness.api.tasks(any())).thenAnswer((_) async => tasks);
    when(() => harness.api.setStages(any(), any())).thenAnswer((invocation) async {
      final sent = invocation.positionalArguments[1] as SetStages;
      await hold?.future;
      if (failure case final failure?) throw failure;
      this.stages = sent.stages;
      return aProject('p1').toProject(sent.stages);
    });
  }

  List<StageDef> stages;
  List<Task> tasks;
  final Role role;
  late final AppHarness harness;

  /// What a write waits for.
  Completer<void>? hold;
  NudoApiException? failure;

  /// What a read of the projects waits for, and why it fails.
  Completer<void>? holdRead;
  NudoApiException? readFailure;

  /// Every list sent since the last call.
  List<SetStages> sent() => [
    ...verify(() => harness.api.setStages(_project, captureAny())).captured.cast<SetStages>(),
  ];

  void verifyNothingSent() => verifyNever(() => harness.api.setStages(any(), any()));

  /// The reload that another client's change brings, past its debounce.
  Future<void> changedElsewhere(PatrolTester $) async {
    harness.events.add(const LiveChanged());
    await $.pump(const Duration(seconds: 1));
    await $.pumpAndSettle();
  }

  /// The project menu of the app.
  Future<void> openMenu(PatrolTester $) async {
    await harness.pump($);
    await $(const Key('project-menu')).tap();
  }

  Future<void> open(PatrolTester $) async {
    await openMenu($);
    await $(const ValueKey('project-stages')).tap();
    expect($(StagesPage), findsOneWidget);
  }
}

extension on ProjectSummary {
  Project toProject(List<StageDef> stages) => Project(
    id: id,
    key: key,
    name: name,
    kind: kind,
    createdAt: createdAt,
    updatedAt: updatedAt,
    stages: stages,
  );
}

List<String> _ids(List<StageDef> stages) => [for (final stage in stages) stage.id];

/// Takes the stage [id] by its handle to past the row of [to].
Future<void> _drag(PatrolTester $, String id, String to) async {
  final start = $.tester.getCenter(_handle(id));
  final end = Offset(start.dx, $.tester.getCenter(_row(to)).dy);
  final gesture = await $.tester.startGesture(start);
  final target = end + Offset(0, end.dy > start.dy ? 20 : -20);
  for (var step = 1; step <= 10; step++) {
    await gesture.moveTo(Offset.lerp(start, target, step / 10)!);
    await $.pump(const Duration(milliseconds: 100));
  }
  await gesture.up();
  await $.pumpAndSettle();
}

void main() {
  patrolWidgetTest('each stage shows its name, id and open tasks', ($) async {
    final server = _Server(
      tasks: [
        aTask('a', stage: 'ready'),
        aTask('b', stage: 'ready'),
        aTask('c', stage: 'ready', completedAt: testNow),
      ],
    );
    await server.open($);

    expect($(_row('ready')).$('2 open tasks'), findsOneWidget);
    expect($(_row('in-progress')).$('in progress'), findsOneWidget);
    expect($(_row('in-progress')).$('in-progress'), findsOneWidget);
    expect($(_templateButton).exists, isFalse);
  });

  for (final (description, role, stages) in [
    ('an editor is not offered the stages', Role.editor, _template),
    ('a server without stages is not offered them', Role.owner, const <StageDef>[]),
  ]) {
    patrolWidgetTest(description, ($) async {
      await _Server(role: role, stages: stages).openMenu($);

      expect($(const ValueKey('project-labels')), findsOneWidget);
      expect($(const ValueKey('project-stages')).exists, isFalse);
    });
  }

  patrolWidgetTest('dragging a handle reorders, and open stays first without one', ($) async {
    final server = _Server();
    await server.open($);
    expect(_handle('open'), findsNothing);

    await _drag($, 'ready', 'needs-input');

    expect(_ids(server.sent().single.stages).take(3), ['open', 'ready', 'needs-input']);

    await _drag($, 'on-review', 'open');

    expect(_ids(server.sent().single.stages).take(2), ['open', 'on-review']);
  });

  patrolWidgetTest('a stage is renamed and loses its name, keeping the blink', ($) async {
    final server = _Server();
    await server.open($);

    await $(_row('planning')).tap();
    await $(_name).enterText('  Plan  ');
    await $(_save).tap();

    final renamed = server.sent().single.stages[2];
    expect(renamed, _template[2].copyWith(name: 'Plan'));
    expect(renamed.blink, isTrue);
    expect($(_row('planning')).$('Plan'), findsOneWidget);

    await $(_row('planning')).tap();
    await $(_name).enterText('');
    await $(_save).tap();

    expect(server.sent().single.stages[2], _template[2]);
    expect($(_row('planning')).$('planning'), findsNWidgets(2));
  });

  patrolWidgetTest('a tone sends it with its pair and a fixed pair drops it', ($) async {
    final server = _Server();
    await server.open($);
    Finder swatch(String color) => find.byKey(ValueKey('color-$color'));

    await $(_row('ready')).tap();
    await $(_color).tap();
    // The theme of the tests is light: the swatches are the light colours.
    await $(swatch(toneColors[StageTone.orange]!.light)).tap();
    await $(_save).tap();

    expect(server.sent().single.stages[3], withTone(_template[3], StageTone.orange));

    await $(_row('ready')).tap();
    await $(_color).tap();
    await $(swatch(extraStageColors[1].light)).scrollTo().tap();
    expect($(const Key('color-hex')).exists, isFalse);
    await $(_save).tap();

    final paired = server.sent().single.stages[3];
    expect(paired.tone, isNull);
    expect((dark: paired.color, light: paired.colorLight), extraStageColors[1]);
  });

  patrolWidgetTest('choosing the colour it had keeps its role', ($) async {
    final server = _Server();
    await server.open($);

    await $(_row('planning')).tap();
    await $(_color).tap();
    await $(ValueKey('color-${_template[2].colorLight}')).tap();
    await $(_save).tap();

    server.verifyNothingSent();
  });

  patrolWidgetTest('a stage is added at the end; a bad or repeated id is not', ($) async {
    final server = _Server();
    await server.open($);
    await $(_add).scrollTo().tap();
    FilledButton button() => $.tester.widget<FilledButton>(_addConfirm);

    await $(_id).enterText('Q A');
    expect($('Invalid stage id'), findsNothing);
    expect(find.textContaining('Invalid stage id'), findsOneWidget);
    expect(button().onPressed, isNull);
    await $(_id).enterText('ready');
    expect($('The project already has a stage ready'), findsOneWidget);
    expect(button().onPressed, isNull);
    await $(_id).enterText('qa');
    await $(_addConfirm).tap();

    final stages = server.sent().single.stages;
    expect(stages.sublist(0, 6), _template);
    expect(stages.last, added(_template, 'qa')!.last);
  });

  patrolWidgetTest('no stage is added to a project with 32', ($) async {
    var stages = _template;
    for (var i = stages.length; i < maxStages; i++) {
      stages = added(stages, 's$i')!;
    }
    await _Server(stages: stages).open($);

    await $.tester.scrollUntilVisible(_add, 500, scrollable: find.byType(Scrollable).last);

    expect($.tester.widget<ButtonStyleButton>(_add).onPressed, isNull);
  });

  patrolWidgetTest('a mandatory stage cannot be deleted', ($) async {
    await _Server().open($);

    for (final id in ['open', 'needs-input']) {
      await $(_row(id)).tap();
      expect(_delete, findsNothing);
      await $.tester.tapAt(const Offset(10, 10));
      await $.pumpAndSettle();
    }
  });

  patrolWidgetTest('a stage without tasks is deleted after asking', ($) async {
    final server = _Server();
    await server.open($);

    await $(_row('ready')).tap();
    await $(_delete).tap();
    server.verifyNothingSent();
    await $(_confirm).tap();

    final sent = server.sent().single;
    expect(sent.stages, without(_template, 'ready'));
    expect(sent.moves, isEmpty);
    expect(_row('ready'), findsNothing);
    expect(_name, findsNothing);
  });

  for (final (destination, moved) in [('stage-to-open', 'open'), ('stage-to-none', null)]) {
    patrolWidgetTest('a stage with tasks is deleted asking where they go: $moved', ($) async {
      final server = _Server(tasks: [aTask('a', stage: 'ready')]);
      await server.open($);

      await $(_row('ready')).tap();
      await $(_delete).tap();
      expect($(const ValueKey('stage-to-ready')).exists, isFalse);
      await $(ValueKey(destination)).scrollTo().tap();

      final sent = server.sent().single;
      expect(sent.stages, without(_template, 'ready'));
      expect(sent.moves, {'ready': moved});
    });
  }

  patrolWidgetTest('a stage that got tasks meanwhile is said and nothing goes', ($) async {
    final server = _Server();
    await server.open($);
    server.failure = apiFailure(
      NudoApiExceptionKind.conflict,
      body: const ErrorBody(
        error: "stage 'ready' has 1 task(s): say where they go with a move",
        code: 'stage_in_use',
      ),
    );

    await $(_row('ready')).tap();
    await $(_delete).tap();
    await $(_confirm).tap();

    expect($('Stage ready still has tasks (1)'), findsOneWidget);
    expect(_row('ready'), findsOneWidget);
  });

  patrolWidgetTest('the template is applied at once without stages of its own', ($) async {
    final server = _Server(stages: mandatoryStages);
    await server.open($);

    await $(_templateButton).tap();

    final sent = server.sent().single;
    expect(sent.stages, _template);
    expect(sent.moves, isEmpty);
    expect($(_templateButton).exists, isFalse);
  });

  patrolWidgetTest('the template replaces the stages of its own after asking', ($) async {
    final server = _Server(stages: added(mandatoryStages, 'qa'));
    await server.open($);

    await $(_templateButton).tap();
    await $('Cancel').tap();
    server.verifyNothingSent();
    await $(_templateButton).tap();
    await $(_confirm).tap();

    final sent = server.sent().single;
    expect(sent.stages, _template);
    expect(sent.moves, {'qa': null});
  });

  patrolWidgetTest('a failed move goes back to the order there is and warns', ($) async {
    final server = _Server();
    await server.open($);
    server.failure = apiFailure(NudoApiExceptionKind.timeout);

    await _drag($, 'ready', 'needs-input');

    expect(
      $.tester.getTopLeft(_row('needs-input')).dy,
      lessThan($.tester.getTopLeft(_row('ready')).dy),
    );
    expect(find.byType(SnackBar), findsOneWidget);
  });

  patrolWidgetTest('nothing else is taken while a change is being written', ($) async {
    final server = _Server(stages: mandatoryStages);
    await server.open($);
    server.hold = Completer<void>();

    await $(_templateButton).tap(settlePolicy: SettlePolicy.noSettle);
    await $.pump();

    // What is being sent is shown already.
    expect(_row('ready'), findsOneWidget);
    expect($.tester.widget<ButtonStyleButton>(_add).onPressed, isNull);
    await $.tester.tap(_row('ready'));
    await $.pump(const Duration(seconds: 1));
    expect(_name, findsNothing);
    await _drag($, 'ready', 'needs-input');

    server.hold!.complete();
    await $.pumpAndSettle();

    expect(server.sent(), hasLength(1));
    expect($.tester.widget<ButtonStyleButton>(_add).onPressed, isNotNull);
  });

  patrolWidgetTest('a change starts from the latest reload, also in an open sheet', ($) async {
    final server = _Server();
    await server.open($);
    await $(_row('planning')).tap();

    // Someone else adds a stage and renames another while the sheet is open.
    server.stages = added(edited(_template, 'ready', (stage) => stage.copyWith(name: 'Go')), 'qa')!;
    await server.changedElsewhere($);
    await $(_name).enterText('Plan');
    await $(_save).tap();

    expect(
      server.sent().single.stages,
      edited(server.stages, 'planning', (stage) => stage.copyWith(name: 'Plan')),
    );
    expect(_ids(server.stages).last, 'qa');
    expect(server.stages[3].name, 'Go');
  });

  patrolWidgetTest('the sheet of a stage deleted elsewhere closes', ($) async {
    final server = _Server();
    await server.open($);
    await $(_row('ready')).tap();

    server.stages = without(_template, 'ready');
    await server.changedElsewhere($);

    expect(_name, findsNothing);
    expect(_row('ready'), findsNothing);
  });
  patrolWidgetTest('nothing else is taken while the stages are read before writing', ($) async {
    final server = _Server(stages: mandatoryStages);
    await server.open($);
    server.holdRead = Completer<void>();

    await $(_templateButton).tap(settlePolicy: SettlePolicy.noSettle);
    await $.pump();

    expect($.tester.widget<ButtonStyleButton>(_add).onPressed, isNull);
    server.verifyNothingSent();

    server.holdRead!.complete();
    await $.pumpAndSettle();

    expect(server.sent(), hasLength(1));
  });

  patrolWidgetTest('back from the background, a save keeps what changed meanwhile', ($) async {
    final server = _Server();
    await server.open($);
    await $(_row('planning')).tap();

    // Paused, the app hears of no change.
    for (final state in [
      AppLifecycleState.inactive,
      AppLifecycleState.hidden,
      AppLifecycleState.paused,
    ]) {
      $.tester.binding.handleAppLifecycleStateChanged(state);
    }
    server.stages = added(edited(_template, 'ready', (stage) => stage.copyWith(name: 'Go')), 'qa')!;
    for (final state in [
      AppLifecycleState.hidden,
      AppLifecycleState.inactive,
      AppLifecycleState.resumed,
    ]) {
      $.tester.binding.handleAppLifecycleStateChanged(state);
    }
    await $.pump();
    await $(_name).enterText('Plan');
    await $(_save).tap();

    final sent = server.sent().single.stages;
    expect(_ids(sent).last, 'qa');
    expect(sent[3].name, 'Go');
    expect(sent[2].name, 'Plan');
  });

  patrolWidgetTest('nothing is sent when the stages cannot be read', ($) async {
    final server = _Server();
    await server.open($);
    await $(_row('planning')).tap();
    server.readFailure = apiFailure(NudoApiExceptionKind.timeout);

    await $(_name).enterText('Plan');
    await $(_save).tap();

    server.verifyNothingSent();
    expect($(const Key('stage-failure')), findsOneWidget);
    expect(_name, findsOneWidget);
  });

  const changed = 'The stages had changed: nothing was saved';

  patrolWidgetTest('an id added elsewhere is not added again', ($) async {
    final server = _Server();
    await server.open($);
    await $(_add).scrollTo().tap();
    await $(_id).enterText('qa');
    server.stages = added(_template, 'qa')!;

    await $(_addConfirm).tap();

    server.verifyNothingSent();
    expect($(changed), findsOneWidget);
    expect($('The project already has a stage qa'), findsOneWidget);
  });

  patrolWidgetTest('a stage deleted elsewhere is not saved, and that is said', ($) async {
    final server = _Server();
    await server.open($);
    await $(_row('ready')).tap();
    await $(_name).enterText('Go');
    server.stages = without(_template, 'ready');

    await $(_save).tap();

    server.verifyNothingSent();
    expect(_name, findsNothing);
    expect($(changed), findsOneWidget);
    expect(_row('ready'), findsNothing);
  });

  patrolWidgetTest('tasks are not moved to a stage deleted elsewhere', ($) async {
    final server = _Server(tasks: [aTask('a', stage: 'ready')]);
    await server.open($);
    await $(_row('ready')).tap();
    await $(_delete).tap();
    server.stages = without(_template, 'planning');

    await $(const ValueKey('stage-to-planning')).tap();

    server.verifyNothingSent();
    expect($(changed), findsOneWidget);
  });

  patrolWidgetTest('a stage that is gone is not moved', ($) async {
    final server = _Server();
    await server.open($);
    server.stages = without(_template, 'ready');

    await _drag($, 'ready', 'needs-input');

    server.verifyNothingSent();
    expect($(changed), findsOneWidget);
    expect(_row('ready'), findsNothing);
  });

  patrolWidgetTest('the template does not replace stages it has not asked about', ($) async {
    final server = _Server(stages: mandatoryStages);
    await server.open($);
    server.stages = added(mandatoryStages, 'qa')!;

    await $(_templateButton).tap();

    server.verifyNothingSent();
    expect($(changed), findsOneWidget);
    expect(_row('qa'), findsOneWidget);
  });

  patrolWidgetTest('a stage dropped where it was sends nothing', ($) async {
    final server = _Server();
    await server.open($);

    // `open` is above it, and nothing goes before that one.
    await _drag($, 'needs-input', 'open');

    server.verifyNothingSent();
  });

  patrolWidgetTest('the actions to move a row work, and open has none', ($) async {
    final server = _Server();
    await server.open($);
    Map<CustomSemanticsAction, VoidCallback> actions(String id) => {
      for (final widget in $.tester.widgetList<Semantics>(
        find.ancestor(of: _row(id), matching: find.byType(Semantics)),
      ))
        ...?widget.properties.customSemanticsActions,
    };

    expect(actions('open'), isEmpty);
    expect(actions('needs-input').keys.map((action) => action.label), isNot(contains('Move up')));
    actions('needs-input')[const CustomSemanticsAction(label: 'Move down')]!();
    await $.pumpAndSettle();

    expect(_ids(server.sent().single.stages).take(3), ['open', 'planning', 'needs-input']);
  });

  patrolWidgetTest('with large text the name keeps its room and the count wraps', ($) async {
    $.tester.view
      ..physicalSize = const Size(360, 1600)
      ..devicePixelRatio = 1;
    $.tester.platformDispatcher.textScaleFactorTestValue = 3;
    addTearDown($.tester.view.reset);
    addTearDown($.tester.platformDispatcher.clearTextScaleFactorTestValue);
    final server = _Server(
      tasks: [for (var i = 0; i < 12; i++) aTask('t$i', stage: 'in-progress')],
    );
    // The section headers of the project page, under this one, do not fit at this scale:
    // only the errors of this page count.
    final errors = <String>[];
    final report = FlutterError.onError;
    FlutterError.onError = (details) => errors.add(details.toString());
    await server.open($);

    final row = _row('in-progress');
    await $.tester.scrollUntilVisible(row, 200, scrollable: find.byType(Scrollable).last);
    final name = find.descendant(of: row, matching: find.text('in progress'));
    final count = find.descendant(of: row, matching: find.text('12 open tasks'));

    expect($.tester.getSize(name).width, greaterThan(200));
    expect($.tester.getTopLeft(count).dy, greaterThan($.tester.getTopLeft(name).dy));
    // The test font is wider than a real one: every letter is a square.
    expect($.tester.getSize(row).height, lessThan(700));
    FlutterError.onError = report;
    expect(errors.where((error) => error.contains('features/stages/')), isEmpty);
  });
}
