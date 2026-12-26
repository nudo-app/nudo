import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo/app.dart';
import 'package:nudo/domain/pairing.dart';
import 'package:nudo/domain/providers/app_startup_provider.dart';
import 'package:nudo/presentation/features/pairing/pair_page.dart';
import 'package:nudo/presentation/features/tasks/detail/notes_drafts.dart';
import 'package:nudo/presentation/features/tasks/detail/title_drafts.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;
import 'package:patrol_finders/patrol_finders.dart';

import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';

/// Saves of a task still on their way when the device unpairs.
void main() {
  const titleKey = Key('task-title');
  const notesKey = Key('task-notes');
  const other = Pairing(server: 'https://other.example', token: 'new', device: 'phone');

  ProviderContainer containerOf(PatrolTester $) =>
      ProviderScope.containerOf($.tester.element(find.byType(NudoApp)));

  Future<void> back(PatrolTester $) async {
    await $(BackButton).tap();
    await $.pumpAndSettle();
  }

  /// Types [text] in [field] of a task, leaves the page while the save waits for [answer],
  /// and unpairs.
  Future<AppHarness> unpairWhileSaving(
    PatrolTester $,
    Completer<Task> answer,
    Key field,
    String text,
  ) async {
    registerFallbackValue(const TaskPatch());
    final task = aTask(
      't1',
      project: 'inbox',
      title: 'Buy milk',
      due: const LocalDate(2026, 11, 28),
    );
    final harness = AppHarness(
      apiVersion: apiVersionContinuedNotes,
      projects: [aProject('inbox', kind: ProjectKind.inbox)],
      tasks: [task],
    );
    when(() => harness.api.task(any())).thenAnswer((_) async => task);
    when(() => harness.api.editTask(any(), any())).thenAnswer((_) => answer.future);
    when(() => harness.api.devices()).thenAnswer((_) async => [aDevice('mine', current: true)]);
    when(() => harness.api.revokeDevice(any())).thenAnswer((_) async {});

    await harness.pump($);
    await $('Buy milk').tap();
    await $.pumpAndSettle();
    if (field == notesKey) await $(const Key('notes-edit')).tap();
    await $.tester.enterText(find.byKey(field), text);
    await $.pump();
    await back($);
    await back($);
    await $(const Key('settings')).tap();
    await $.pumpAndSettle();
    await $(const Key('unpair')).scrollTo().tap();
    await $.pumpAndSettle();
    await $(const Key('confirm-unpair')).tap();
    await $.pumpAndSettle();
    expect($(PairPage), findsOneWidget);
    verify(() => harness.api.editTask(any(), any())).called(1);
    return harness;
  }

  void expectNothingLeft(PatrolTester $) {
    expect($.tester.takeException(), isNull);
    expect($(SnackBar), findsNothing);
    expect(containerOf($).read(titleDraftsProvider), isEmpty);
    expect(containerOf($).read(notesDraftsProvider), isEmpty);
  }

  for (final (name, field) in [('title', titleKey), ('notes', notesKey)]) {
    for (final accepted in [true, false]) {
      patrolWidgetTest(
        'a $name save that ${accepted ? 'succeeds' : 'fails'} after unpairing leaves nothing',
        ($) async {
          final answer = Completer<Task>();
          await unpairWhileSaving($, answer, field, 'Old server text');
          // Read, so that the drafts are those of after unpairing.
          expectNothingLeft($);

          if (accepted) {
            answer.complete(aTask('t1', project: 'inbox', title: 'Old server text'));
          } else {
            answer.completeError(apiFailure(NudoApiExceptionKind.unreachable));
          }
          await $.pumpAndSettle();

          expectNothingLeft($);
        },
      );
    }

    patrolWidgetTest('a $name save that fails after pairing another server does not touch it', (
      $,
    ) async {
      final answer = Completer<Task>();
      final harness = await unpairWhileSaving($, answer, field, 'Old server text');
      await containerOf($).read(appStartupProvider.notifier).pair(other);
      await $.pumpAndSettle();

      answer.completeError(apiFailure(NudoApiExceptionKind.unreachable));
      await $.pumpAndSettle();

      expectNothingLeft($);
      verifyNever(() => harness.api.editTask(any(), any()));
    });
  }
}
