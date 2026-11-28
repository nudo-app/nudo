import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo/app.dart';
import 'package:nudo/domain/providers/tasks_snapshot.dart';
import 'package:nudo/services/link_opener.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;
import 'package:patrol_finders/patrol_finders.dart';

import '../../../../support/app_harness.dart';
import '../../../../support/fakes.dart';

Task withNotes(String notes, {String title = 'Buy milk'}) =>
    aTask('t1', project: 'inbox', title: title).copyWith(notesMd: notes);

NudoApiException failure(ErrorBody body) => NudoApiException(
  requestOptions: RequestOptions(path: '/'),
  kind: NudoApiExceptionKind.invalid,
  body: body,
);

void main() {
  const title = Key('task-title');
  const notes = Key('task-notes');
  final opened = <Uri>[];

  setUp(opened.clear);

  /// A paired app whose server has the task `t1` with [stored] as its notes.
  AppHarness setup({String stored = 'Some **notes**'}) {
    registerFallbackValue(const TaskPatch());
    final harness = AppHarness(
      projects: [aProject('inbox', kind: ProjectKind.inbox)],
      tasks: [aTask('t1', project: 'inbox', title: 'Buy milk', due: const LocalDate(2026, 11, 28))],
      overrides: [
        linkOpenerProvider.overrideWithValue((uri) async {
          opened.add(uri);
          return true;
        }),
      ],
    );
    when(() => harness.api.task(any())).thenAnswer((_) async => withNotes(stored));
    when(() => harness.api.editTask(any(), any())).thenAnswer((_) async => aTask('t1'));
    return harness;
  }

  Future<void> open(PatrolTester $, AppHarness harness) async {
    await harness.pump($);
    await $('Buy milk').tap();
    await $.pumpAndSettle();
  }

  ProviderContainer container(PatrolTester $) =>
      ProviderScope.containerOf($.tester.element(find.byType(NudoApp)));

  TextField field(PatrolTester $, Key key) => $.tester.widget<TextField>(find.byKey(key));

  /// Types into the field, which keeps the focus (patrol's `enterText` closes the connection,
  /// and with it the focus, once it is done).
  Future<void> type(PatrolTester $, Key key, String text) async {
    await $.tester.enterText(find.byKey(key), text);
    await $.pump();
  }

  Future<void> leaveField(PatrolTester $) async {
    FocusManager.instance.primaryFocus?.unfocus();
    await $.pumpAndSettle();
  }

  TaskPatch sentPatch(AppHarness harness) =>
      verify(() => harness.api.editTask('t1', captureAny())).captured.single as TaskPatch;

  patrolWidgetTest('a task opens with its title and its notes rendered', ($) async {
    final harness = setup();
    await open($, harness);

    expect(field($, title).controller!.text, 'Buy milk');
    expect(find.byKey(const Key('notes-rendered')), findsOneWidget);
    expect(find.text('Some notes', findRichText: true), findsOneWidget);
    verify(() => harness.api.task('t1')).called(1);
  });

  patrolWidgetTest('leaving the title saves only the title', ($) async {
    final harness = setup();
    await open($, harness);
    clearInteractions(harness.api);

    await type($, title, '  Buy oat milk ');
    await leaveField($);

    final patch = sentPatch(harness);
    expect(patch.title, 'Buy oat milk');
    expect(patch.notesMd, isNull);
    // The subtask list reads again too; only the snapshot reload has no parent.
    final loads = verify(() => harness.api.tasks(captureAny())).captured.cast<TaskFilter>();
    expect(loads.where((filter) => filter.parentId == null), hasLength(1));
  });

  patrolWidgetTest('editing the notes saves only the notes, raw', ($) async {
    final harness = setup();
    await open($, harness);
    clearInteractions(harness.api);

    await $(const Key('notes-edit')).tap();
    expect(field($, notes).controller!.text, 'Some **notes**');
    await type($, notes, '# Plan');
    await $(const Key('notes-done')).tap();
    await $.pumpAndSettle();

    final patch = sentPatch(harness);
    expect(patch.notesMd, '# Plan');
    expect(patch.title, isNull);
    expect(find.byKey(const Key('notes-rendered')), findsOneWidget);
    expect(find.byKey(const Key('notes-done')), findsNothing);
  });

  patrolWidgetTest('nothing is sent when nothing changed', ($) async {
    final harness = setup();
    await open($, harness);
    clearInteractions(harness.api);

    await $(title).tap();
    await leaveField($);

    verifyNever(() => harness.api.editTask(any(), any()));
  });

  patrolWidgetTest('a reload does not overwrite the focused field', ($) async {
    final harness = setup();
    await open($, harness);

    await type($, title, 'Mine');
    when(() => harness.api.task(any()))
        .thenAnswer((_) async => withNotes('Changed elsewhere', title: 'Theirs'));
    await container($).read(tasksSnapshotProvider.notifier).reloadTasks();
    await $.pumpAndSettle();

    expect(field($, title).controller!.text, 'Mine');
    expect($('Changed elsewhere'), findsOneWidget);

    // Last writer wins: leaving the field sends what the person typed.
    clearInteractions(harness.api);
    await leaveField($);
    expect(sentPatch(harness).title, 'Mine');
  });

  patrolWidgetTest('focusing the title and leaving without typing sends nothing', ($) async {
    final harness = setup();
    await open($, harness);

    await $(title).tap();
    when(() => harness.api.task(any()))
        .thenAnswer((_) async => withNotes('Some **notes**', title: 'Theirs'));
    await container($).read(tasksSnapshotProvider.notifier).reloadTasks();
    await $.pumpAndSettle();
    clearInteractions(harness.api);
    await leaveField($);

    verifyNever(() => harness.api.editTask(any(), any()));
    expect(field($, title).controller!.text, 'Theirs');
  });

  patrolWidgetTest('opening the notes editor and leaving without typing sends nothing', ($) async {
    final harness = setup();
    await open($, harness);

    await $(const Key('notes-edit')).tap();
    when(() => harness.api.task(any())).thenAnswer((_) async => withNotes('Theirs'));
    await container($).read(tasksSnapshotProvider.notifier).reloadTasks();
    await $.pumpAndSettle();
    clearInteractions(harness.api);
    await $(const Key('notes-done')).tap();
    await $.pumpAndSettle();

    verifyNever(() => harness.api.editTask(any(), any()));
    expect(find.text('Theirs', findRichText: true), findsOneWidget);
  });

  patrolWidgetTest('what was saved stays while the task is read again', ($) async {
    final harness = setup();
    await open($, harness);
    final reading = Completer<Task>();
    when(() => harness.api.task(any())).thenAnswer((_) => reading.future);

    await type($, title, 'New title');
    await leaveField($);
    await $.pump();
    expect(field($, title).controller!.text, 'New title');

    await $(const Key('notes-edit')).tap();
    await type($, notes, 'New notes');
    await $(const Key('notes-done')).tap();
    await $.pump();
    expect(find.text('New notes', findRichText: true), findsOneWidget);

    reading.complete(withNotes('New notes', title: 'New title'));
    await $.pumpAndSettle();
    expect(field($, title).controller!.text, 'New title');
    expect(find.text('New notes', findRichText: true), findsOneWidget);
  });

  patrolWidgetTest('leaving the page saves the field being edited', ($) async {
    final harness = setup();
    await open($, harness);
    clearInteractions(harness.api);

    await type($, title, 'Saved on leaving');
    await $(BackButton).tap();
    await $.pumpAndSettle();

    expect(sentPatch(harness).title, 'Saved on leaving');
  });

  patrolWidgetTest('a link that cannot be opened shows a notice', ($) async {
    final harness = AppHarness(
      projects: [aProject('inbox', kind: ProjectKind.inbox)],
      tasks: [aTask('t1', project: 'inbox', title: 'Buy milk', due: const LocalDate(2026, 11, 28))],
      overrides: [linkOpenerProvider.overrideWithValue((uri) async => false)],
    );
    when(() => harness.api.task(any())).thenAnswer((_) async => withNotes('[docs](https://x.org)'));
    await open($, harness);

    await $('docs').tap();
    await $.pump();

    expect($('Something went wrong'), findsOneWidget);
  });

  patrolWidgetTest('a reload does not overwrite the notes being edited', ($) async {
    final harness = setup();
    await open($, harness);

    await $(const Key('notes-edit')).tap();
    await type($, notes, 'Mine');
    when(() => harness.api.task(any()))
        .thenAnswer((_) async => withNotes('Changed elsewhere', title: 'Theirs'));
    await container($).read(tasksSnapshotProvider.notifier).reloadTasks();
    await $.pumpAndSettle();

    expect(field($, notes).controller!.text, 'Mine');
    expect(field($, title).controller!.text, 'Theirs');
  });

  patrolWidgetTest('an empty title is not saved and the text comes back', ($) async {
    final harness = setup();
    await open($, harness);
    clearInteractions(harness.api);

    await type($, title, '   ');
    await leaveField($);

    verifyNever(() => harness.api.editTask(any(), any()));
    expect(field($, title).controller!.text, 'Buy milk');
  });

  patrolWidgetTest('title_too_long shows its message and keeps the text', ($) async {
    final harness = setup();
    when(() => harness.api.editTask(any(), any())).thenThrow(
      failure(
        const ErrorBody(
          error: 'x',
          code: 'invalid',
          reason: 'title_too_long',
          args: {'max': '230', 'chars': '231'},
        ),
      ),
    );
    await open($, harness);

    await type($, title, 'x' * 231);
    await leaveField($);

    expect(
      $(
        'A task title can have at most 230 characters (this one has 231); '
        'put the details in the notes',
      ),
      findsOneWidget,
    );
    expect(field($, title).controller!.text, 'x' * 231);
  });

  patrolWidgetTest('a link in the notes opens outside the app', ($) async {
    final harness = setup(stored: '[docs](https://example.com/docs)');
    await open($, harness);

    await $('docs').tap();

    expect(opened, [Uri.parse('https://example.com/docs')]);
  });

  patrolWidgetTest('the page closes with a notice when the task disappears', ($) async {
    final harness = setup();
    await open($, harness);

    when(() => harness.api.task(any())).thenThrow(
      failure(const ErrorBody(error: 'task not found', code: 'not_found', entity: 'task')),
    );
    await container($).read(tasksSnapshotProvider.notifier).reloadTasks();
    await $.pumpAndSettle();

    expect(find.byKey(title), findsNothing);
    expect($('This task no longer exists'), findsOneWidget);
  });
}
