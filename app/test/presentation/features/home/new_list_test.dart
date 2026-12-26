import 'dart:async';

import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo/presentation/features/home/home_page.dart';
import 'package:nudo/presentation/features/tasks/project_page.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;
import 'package:patrol_finders/patrol_finders.dart';

import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';

final _row = find.byKey(const Key('new-list'));
final _name = find.byKey(const Key('project-name'));
final _confirm = find.byKey(const Key('confirm'));
final _error = find.byKey(const Key('new-list-error'));

/// The Home of an app whose server creates what `POST /projects` asks for.
Future<AppHarness> _home(PatrolTester $, {int apiVersion = apiVersionCreateProject}) async {
  var projects = [aProject('inbox', kind: ProjectKind.inbox)];
  final harness = AppHarness(apiVersion: apiVersion);
  registerFallbackValue(const ProjectId('p'));
  when(() => harness.api.projects(any())).thenAnswer((_) async => projects);
  when(() => harness.api.createProject(any(), any())).thenAnswer((invocation) async {
    final id = invocation.positionalArguments[0] as ProjectId;
    final name = invocation.positionalArguments[1] as String;
    projects = [...projects, aProject(id.value, name: name)];
    return Project(
      id: id,
      key: 'project:${id.value}',
      name: name,
      kind: ProjectKind.dir,
      createdAt: testNow,
      updatedAt: testNow,
    );
  });
  await harness.pump($);
  if (!$(HomePage).visible) {
    await $.tester.pageBack();
    await $.pumpAndSettle();
  }
  return harness;
}

/// Makes every send fail with [kind].
void _failWith(AppHarness harness, NudoApiExceptionKind kind) {
  when(() => harness.api.createProject(any(), any())).thenThrow(apiFailure(kind));
}

Future<void> _send(PatrolTester $, String name) async {
  await $(_name).enterText(name);
  await $(_confirm).tap();
}

/// The ids and names sent so far, in order.
List<(ProjectId, String)> _sent(AppHarness harness) {
  final captured = verify(() => harness.api.createProject(captureAny(), captureAny())).captured;
  return [
    for (var i = 0; i < captured.length; i += 2)
      (captured[i] as ProjectId, captured[i + 1] as String),
  ];
}

void main() {
  patrolWidgetTest('it creates a list with a UUID v7 and opens it', ($) async {
    final harness = await _home($);

    await $(_row).tap();
    await _send($, '  Groceries ');

    final (id, name) = _sent(harness).single;
    expect(name, 'Groceries');
    expect(id.value[14], '7');
    expect($(ProjectPage), findsOneWidget);
    expect($('Groceries'), findsOneWidget);
    expect(_name, findsNothing);
  });

  patrolWidgetTest('an empty name is not sent', ($) async {
    final harness = await _home($);

    await $(_row).tap();
    await $(_name).enterText('   ');
    expect($.tester.widget<FilledButton>(_confirm).onPressed, isNull);
    await $.tester.testTextInput.receiveAction(TextInputAction.done);
    await $.pumpAndSettle();

    verifyNever(() => harness.api.createProject(any(), any()));
    expect(_name, findsOneWidget);
  });

  patrolWidgetTest('without an answer the error stays and the same name repeats the id', ($) async {
    final harness = await _home($);
    _failWith(harness, NudoApiExceptionKind.timeout);

    await $(_row).tap();
    await _send($, 'Groceries');
    expect(_error, findsOneWidget);
    expect(_name, findsOneWidget);
    await $(_confirm).tap();

    final sent = _sent(harness);
    expect(sent, hasLength(2));
    expect(sent[1], sent[0]);
  });

  patrolWidgetTest('a changed name is sent with another id', ($) async {
    final harness = await _home($);
    _failWith(harness, NudoApiExceptionKind.timeout);

    await $(_row).tap();
    await _send($, 'Groceries');
    await $(_name).enterText('Garden');
    expect(_error, findsNothing);
    await $(_confirm).tap();

    final sent = _sent(harness);
    expect(sent[1].$2, 'Garden');
    expect(sent[1].$1, isNot(sent[0].$1));
  });

  patrolWidgetTest('after a deleted id the next attempt uses another', ($) async {
    final harness = await _home($);
    _failWith(harness, NudoApiExceptionKind.notFound);

    await $(_row).tap();
    await _send($, 'Groceries');
    expect($('That list has been deleted. Create it again to make a new one.'), findsOneWidget);
    await $(_confirm).tap();

    final sent = _sent(harness);
    expect(sent[1].$2, sent[0].$2);
    expect(sent[1].$1, isNot(sent[0].$1));
  });

  patrolWidgetTest('closing after no answer shows the list that was made anyway', ($) async {
    final harness = await _home($);
    var projects = [aProject('inbox', kind: ProjectKind.inbox)];
    when(() => harness.api.projects(any())).thenAnswer((_) async => projects);
    when(() => harness.api.createProject(any(), any())).thenAnswer((_) async {
      projects = [...projects, aProject('p1', name: 'Groceries')];
      throw apiFailure(NudoApiExceptionKind.timeout);
    });

    await $(_row).tap();
    await _send($, 'Groceries');
    await $('Cancel').tap();

    expect(_name, findsNothing);
    expect($('Groceries'), findsOneWidget);
  });

  patrolWidgetTest('closing without a lost send reloads nothing', ($) async {
    final harness = await _home($);
    _failWith(harness, NudoApiExceptionKind.invalid);
    clearInteractions(harness.api);

    await $(_row).tap();
    await $('Cancel').tap();
    await $(_row).tap();
    await _send($, 'Groceries');
    await $('Cancel').tap();

    verifyNever(() => harness.api.projects(any()));
  });

  patrolWidgetTest('no dialog over a project opened while the level was checked', ($) async {
    final harness = await _home($);
    final level = harness.client.pendingLevel = Completer<void>();

    await $(_row).tap();
    await $(const ValueKey('inbox')).tap();
    level.complete();
    await $.pumpAndSettle();

    expect($(ProjectPage), findsOneWidget);
    expect(_name, findsNothing);
  });

  patrolWidgetTest('two taps while it sends make one request, and it cannot be closed', ($) async {
    final harness = await _home($);
    final answer = Completer<Project>();
    when(() => harness.api.createProject(any(), any())).thenAnswer((_) => answer.future);

    await $(_row).tap();
    await $(_name).enterText('Groceries');
    await $.tester.tap(_confirm);
    await $.tester.tap(_confirm);
    await $.pump();
    await $.tester.testTextInput.receiveAction(TextInputAction.done);
    await $.tester.tapAt(const Offset(5, 5));
    await $.tester.binding.handlePopRoute();
    await $.pumpAndSettle();

    expect(_name, findsOneWidget);
    expect(_sent(harness), hasLength(1));
  });

  patrolWidgetTest('two taps on the row open one dialog', ($) async {
    await _home($);

    await $.tester.tap(_row);
    await $.tester.tap(_row, warnIfMissed: false);
    await $.pumpAndSettle();

    expect(_name, findsOneWidget);
  });

  patrolWidgetTest('it stays on the projects if the new list cannot be loaded', ($) async {
    final harness = await _home($);
    await $(_row).tap();
    when(() => harness.api.projects(any())).thenThrow(apiFailure(NudoApiExceptionKind.timeout));
    await _send($, 'Groceries');

    expect(_name, findsNothing);
    expect($(HomePage), findsOneWidget);
    expect($(ProjectPage), findsNothing);
  });

  patrolWidgetTest('an older server is said before asking for the name', ($) async {
    final harness = await _home($, apiVersion: apiVersionCreateProject - 1);

    await $(_row).tap();

    expect($(SnackBar), findsOneWidget);
    expect(_name, findsNothing);
    verifyNever(() => harness.api.createProject(any(), any()));
  });
}
