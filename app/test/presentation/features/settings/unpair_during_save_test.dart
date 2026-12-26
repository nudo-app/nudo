import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo/app.dart';
import 'package:nudo/domain/app_settings.dart';
import 'package:nudo/domain/pairing.dart';
import 'package:nudo/domain/providers/app_startup_provider.dart';
import 'package:nudo/presentation/features/pairing/pair_page.dart';
import 'package:nudo/presentation/features/tasks/detail/notes_drafts.dart';
import 'package:nudo/presentation/features/tasks/detail/title_drafts.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;
import 'package:patrol_finders/patrol_finders.dart';

import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';

/// What is written in a comment.
enum CommentWrite { comment, answer, edit, deletion }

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

  /// Makes the change [write] to the comments of a task, leaves it while it waits for
  /// [answer], and unpairs.
  Future<void> unpairWhileCommenting(
    PatrolTester $,
    Completer<Comment> answer,
    CommentWrite write,
  ) async {
    registerFallbackValue(const AddComment());
    registerFallbackValue(const EditComment());
    registerFallbackValue(const CommentId('x'));
    final mine = aComment('a').copyWith(createdBy: 'u-Diego');
    final task =
        aTask(
          't1',
          project: 'inbox',
          title: 'Buy milk',
          due: const LocalDate(2026, 11, 28),
        ).copyWith(
          comments: [
            mine,
            aComment('q', options: ['Yes', 'No']),
          ],
        );
    final harness = AppHarness(
      projects: [aProject('inbox', kind: ProjectKind.inbox, role: Role.owner)],
      tasks: [task],
    );
    when(() => harness.api.task(any())).thenAnswer((_) async => task);
    when(() => harness.api.addComment(any(), any())).thenAnswer((_) => answer.future);
    when(() => harness.api.editComment(any(), any())).thenAnswer((_) => answer.future);
    when(() => harness.api.deleteComment(any())).thenAnswer((_) => answer.future);
    when(() => harness.api.devices()).thenAnswer((_) async => [aDevice('mine', current: true)]);
    when(() => harness.api.revokeDevice(any())).thenAnswer((_) async {});

    // Tall enough for the whole task: the list only builds what is in sight.
    $.tester.view.devicePixelRatio = 1;
    $.tester.view.physicalSize = const Size(500, 2000);
    addTearDown($.tester.view.reset);
    await harness.pump($);
    await $('Buy milk').tap();
    await $.pumpAndSettle();

    Future<void> tap(String key) async {
      await $.tester.tap(find.byKey(Key(key)));
      await $.pumpAndSettle();
    }

    /// Writes in the sheet, sends and closes it. Its button spins until the answer, so there
    /// is no settling until it is gone.
    Future<void> send() async {
      await $.tester.enterText(find.byKey(const Key('comment-text')), 'On its way');
      await $.pump();
      await $.tester.tap(find.byKey(const Key('comment-send')));
      await $.pump();
      await $.tester.tapAt(const Offset(10, 10));
      await $.pump(const Duration(seconds: 1));
    }

    switch (write) {
      case CommentWrite.comment:
        await tap('comment-add');
        await send();
      case CommentWrite.answer:
        await tap('option-q-0');
        await tap('question-send-q');
      case CommentWrite.edit:
        await tap('comment-menu-a');
        await tap('comment-edit');
        await send();
      case CommentWrite.deletion:
        await tap('comment-menu-a');
        await tap('comment-delete');
        await tap('comment-delete-confirm');
    }
    await back($);
    await back($);
    await $(const Key('settings')).tap();
    await $.pumpAndSettle();
    await $(const Key('unpair')).scrollTo().tap();
    await $.pumpAndSettle();
    await $(const Key('confirm-unpair')).tap();
    await $.pumpAndSettle();
    expect($(PairPage), findsOneWidget);
    switch (write) {
      case CommentWrite.comment || CommentWrite.answer:
        verify(() => harness.api.addComment(any(), any())).called(1);
      case CommentWrite.edit:
        verify(() => harness.api.editComment(any(), any())).called(1);
      case CommentWrite.deletion:
        verify(() => harness.api.deleteComment(any())).called(1);
    }
  }

  for (final write in CommentWrite.values) {
    for (final accepted in [true, false]) {
      patrolWidgetTest(
        'the ${write.name} of a comment that ${accepted ? 'succeeds' : 'fails'} after '
        'unpairing says nothing',
        ($) async {
          final answer = Completer<Comment>();
          await unpairWhileCommenting($, answer, write);

          if (accepted) {
            answer.complete(aComment('new'));
          } else {
            answer.completeError(apiFailure(NudoApiExceptionKind.unreachable));
          }
          await $.pumpAndSettle();

          expect($.tester.takeException(), isNull);
          expect($(SnackBar), findsNothing);
        },
      );
    }
  }

  patrolWidgetTest('unpairing keeps the language, the density and the name of this device', (
    $,
  ) async {
    const looks = AppSettings(
      language: AppLanguage.es,
      density: AppDensity.compact,
      commentName: 'Ana Ruiz',
    );
    final harness = AppHarness()..storage.looks = looks;
    when(() => harness.api.devices()).thenAnswer((_) async => [aDevice('mine', current: true)]);
    when(() => harness.api.revokeDevice(any())).thenAnswer((_) async {});
    await harness.pump($);
    await back($);
    await $(const Key('settings')).tap();
    await $.pumpAndSettle();
    await $(const Key('unpair')).scrollTo().tap();
    await $.pumpAndSettle();
    await $(const Key('confirm-unpair')).tap();
    await $.pumpAndSettle();

    expect($(PairPage), findsOneWidget);
    expect(harness.storage.looks, looks);
  });
}
