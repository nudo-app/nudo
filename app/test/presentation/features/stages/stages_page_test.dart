import 'dart:async';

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
    when(() => harness.api.projects(any())).thenAnswer(
      (_) async => [
        aProject('inbox', kind: ProjectKind.inbox),
        aProject('p1', name: 'Home', role: role, stages: this.stages),
      ],
    );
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
}
