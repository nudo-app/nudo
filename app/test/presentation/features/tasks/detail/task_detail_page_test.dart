import 'package:flutter/services.dart';

import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo/app.dart';
import 'package:nudo/domain/providers/tasks_snapshot.dart';
import 'package:nudo/presentation/features/tasks/detail/notes_drafts.dart';
import 'package:nudo/services/link_opener.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;
import 'package:patrol_finders/patrol_finders.dart';

import '../../../../support/app_harness.dart';
import '../../../../support/fakes.dart';

/// Stands for the server's hash: what matters is that it follows the notes.
String hashOf(String notes) => 'hash of $notes';

Task withNotes(String notes, {String title = 'Buy milk'}) =>
    aTask('t1', project: 'inbox', title: title).copyWith(notesMd: notes, notesHash: hashOf(notes));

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
    when(() => harness.api.editTask(any(), any())).thenAnswer((call) async {
      final patch = call.positionalArguments[1] as TaskPatch;
      return withNotes(patch.notesMd ?? stored);
    });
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

  patrolWidgetTest('shows the short id at the end, and a tap copies it', ($) async {
    final harness = setup();
    when(() => harness.api.task(any()))
        .thenAnswer((_) async => withNotes('Notes').copyWith(shortId: 'k3x9qd'));
    final copied = <Object?>[];
    $.tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(SystemChannels.platform, (
      call,
    ) async {
      if (call.method == 'Clipboard.setData') copied.add(call.arguments);
      return null;
    });
    addTearDown(
      () => $.tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(
        SystemChannels.platform,
        null,
      ),
    );
    await open($, harness);

    await $(const Key('copy-id')).scrollTo().tap();

    expect($('ID k3x9qd'), findsOneWidget);
    expect(copied, [
      {'text': 'k3x9qd'},
    ]);
    expect($('Copied'), findsOneWidget);
  });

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

  patrolWidgetTest('an image of the notes is a link and is not loaded', ($) async {
    await open($, setup(stored: '![a map](https://x.org/a.png)\n\n![](file:///etc/hosts)'));

    expect(find.byType(Image), findsNothing);
    expect($('file:///etc/hosts'), findsOneWidget);
    expect(opened, isEmpty);
    await $('a map').tap();
    expect(opened, [Uri.parse('https://x.org/a.png')]);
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

  /// The server has [theirs] now, and refuses a patch whose condition is on other notes.
  void changeOnServer(AppHarness harness, String theirs) {
    when(() => harness.api.task(any())).thenAnswer((_) async => withNotes(theirs));
    when(() => harness.api.editTask(any(), any())).thenAnswer((call) async {
      final patch = call.positionalArguments[1] as TaskPatch;
      if (patch.ifNotesHash != hashOf(theirs)) {
        throw failure(const ErrorBody(error: 'notes changed', code: 'notes_changed'));
      }
      return withNotes(patch.notesMd!);
    });
  }

  List<TaskPatch> sentPatches(AppHarness harness) =>
      verify(() => harness.api.editTask('t1', captureAny())).captured.cast<TaskPatch>();

  Future<void> writeNotes(PatrolTester $, String text) async {
    await $(const Key('notes-edit')).tap();
    await type($, notes, text);
  }

  Future<void> done(PatrolTester $) async {
    await $(const Key('notes-done')).tap();
    await $.pumpAndSettle();
  }

  Future<void> reload(PatrolTester $) async {
    await container($).read(tasksSnapshotProvider.notifier).reloadTasks();
    await $.pumpAndSettle();
  }

  Future<void> leaveAndComeBack(PatrolTester $) async {
    await $(BackButton).tap();
    await $.pumpAndSettle();
    await $('Buy milk').tap();
    await $.pumpAndSettle();
  }

  for (final reloaded in [false, true]) {
    final name = reloaded ? 'with a reload during the edit' : 'without a reload';
    patrolWidgetTest('notes changed elsewhere are not overwritten, $name', ($) async {
      final harness = setup();
      await open($, harness);
      clearInteractions(harness.api);

      await writeNotes($, 'Mine');
      changeOnServer(harness, 'Theirs');
      if (reloaded) await reload($);
      await done($);

      final patch = sentPatches(harness).single;
      expect(patch.notesMd, 'Mine');
      expect(patch.ifNotesHash, hashOf('Some **notes**'));
      expect(field($, notes).controller!.text, 'Mine');
      expect(find.byKey(const Key('notes-conflict')), findsOneWidget);
      expect(find.text('Theirs', findRichText: true), findsOneWidget);
      expect(find.byKey(const Key('notes-done')), findsNothing);
    });
  }

  patrolWidgetTest('losing the focus during a conflict does not save', ($) async {
    final harness = setup();
    await open($, harness);
    await writeNotes($, 'Mine');
    changeOnServer(harness, 'Theirs');
    await done($);
    clearInteractions(harness.api);

    await $(const Key('task-notes')).tap();
    await type($, notes, 'Mine, merged');
    await leaveField($);

    verifyNever(() => harness.api.editTask(any(), any()));
    expect(field($, notes).controller!.text, 'Mine, merged');
  });

  patrolWidgetTest('"Save mine" sends the hash of the notes shown', ($) async {
    final harness = setup();
    await open($, harness);
    await writeNotes($, 'Mine');
    changeOnServer(harness, 'Theirs');
    await done($);
    clearInteractions(harness.api);

    await $(const Key('notes-keep-mine')).tap();
    await $.pumpAndSettle();

    final patch = sentPatches(harness).single;
    expect(patch.notesMd, 'Mine');
    expect(patch.ifNotesHash, hashOf('Theirs'));
    expect(find.byKey(const Key('notes-conflict')), findsNothing);
    expect(find.byKey(const Key('task-notes')), findsNothing);
  });

  patrolWidgetTest('"Use the server\'s" sends nothing and closes the edit', ($) async {
    final harness = setup();
    await open($, harness);
    await writeNotes($, 'Mine');
    changeOnServer(harness, 'Theirs');
    await done($);
    clearInteractions(harness.api);

    await $(const Key('notes-use-theirs')).tap();
    await $.pumpAndSettle();

    verifyNever(() => harness.api.editTask(any(), any()));
    expect(find.byKey(const Key('task-notes')), findsNothing);
    expect(find.text('Theirs', findRichText: true), findsOneWidget);

    await leaveAndComeBack($);
    expect(find.byKey(const Key('task-notes')), findsNothing);
  });

  patrolWidgetTest('leaving with a conflict and coming back recovers the text', ($) async {
    final harness = setup();
    await open($, harness);
    await writeNotes($, 'Mine');
    changeOnServer(harness, 'Theirs');

    // The save ends once the page is closed.
    await leaveAndComeBack($);

    expect(field($, notes).controller!.text, 'Mine');
    expect(find.byKey(const Key('notes-conflict')), findsOneWidget);
    expect(find.text('Theirs', findRichText: true), findsOneWidget);
  });

  patrolWidgetTest('a save that fails after the page is closed keeps the text', ($) async {
    final harness = setup();
    await open($, harness);
    final answer = Completer<Task>();
    when(() => harness.api.editTask(any(), any())).thenAnswer((_) => answer.future);
    await writeNotes($, 'Mine');

    await leaveAndComeBack($);
    // On its way: shown, and not editable until it ends.
    expect(find.text('Mine', findRichText: true), findsOneWidget);
    expect(find.byKey(const Key('task-notes')), findsNothing);

    answer.completeError(failure(const ErrorBody(error: 'server broke', code: 'internal')));
    await $.pumpAndSettle();

    expect(field($, notes).controller!.text, 'Mine');
    expect($('server broke'), findsOneWidget);
  });

  patrolWidgetTest('a failed save keeps the text, and "Done" retries', ($) async {
    final harness = setup();
    await open($, harness);
    when(() => harness.api.editTask(any(), any()))
        .thenThrow(failure(const ErrorBody(error: 'server broke', code: 'internal')));
    await writeNotes($, 'Mine');
    await done($);

    expect($('server broke'), findsOneWidget);
    expect(field($, notes).controller!.text, 'Mine');
    expect(find.byKey(const Key('notes-conflict')), findsNothing);

    clearInteractions(harness.api);
    when(() => harness.api.editTask(any(), any())).thenAnswer((_) async => withNotes('Mine'));
    await done($);

    expect(sentPatches(harness).single.ifNotesHash, hashOf('Some **notes**'));
    expect(find.byKey(const Key('task-notes')), findsNothing);
    expect(find.text('Mine', findRichText: true), findsOneWidget);
  });

  patrolWidgetTest('a second save uses the hash the first one answered with', ($) async {
    final harness = setup();
    await open($, harness);
    clearInteractions(harness.api);

    // The task read again still has the old notes.
    await writeNotes($, 'First');
    await done($);
    await writeNotes($, 'Second');
    await done($);

    expect(sentPatches(harness).map((patch) => patch.ifNotesHash), [
      hashOf('Some **notes**'),
      hashOf('First'),
    ]);
  });

  patrolWidgetTest('deleting the task leaves no draft', ($) async {
    final harness = setup();
    when(() => harness.api.deleteTask(any())).thenAnswer((_) async {});
    await open($, harness);
    await writeNotes($, 'Mine');
    changeOnServer(harness, 'Theirs');
    await done($);

    await $(const Key('task-delete')).tap();
    await $.pumpAndSettle();

    expect(container($).read(notesDraftsProvider), isEmpty);
  });

  group('undo', () {
    const date = LocalDate(2026, 11, 28);
    const tomorrow = LocalDate(2026, 11, 29);
    final milk = aTask(
      't1',
      project: 'inbox',
      title: 'Buy milk',
      due: date,
      time: const LocalTime(9, 0),
    );

    /// The server has [milk] and answers each patch with it, changed as asked.
    AppHarness server() {
      registerFallbackValue(const TaskPatch());
      final harness = AppHarness(
        projects: [
          aProject('inbox', kind: ProjectKind.inbox),
          aProject('p2', name: 'Home'),
        ],
        tasks: [milk],
      );
      var task = milk;
      when(() => harness.api.task(any())).thenAnswer((_) async => task);
      when(() => harness.api.labels(any())).thenAnswer((_) async => const []);
      when(() => harness.api.editTask(any(), any())).thenAnswer((call) async {
        final patch = call.positionalArguments[1] as TaskPatch;
        return task = task.copyWith(
          dueDate: switch (patch.dueDate) {
            SetValue(:final value) => value,
            Clear() => null,
            _ => task.dueDate,
          },
          projectId: patch.projectId ?? task.projectId,
          labels: [
            for (final label in task.labels)
              if (!patch.removeLabels.contains(label.name)) label,
            for (final name in patch.addLabels) aLabel(name, project: 'inbox'),
          ],
        );
      });
      return harness;
    }

    List<TaskPatch> patches(AppHarness harness) =>
        verify(() => harness.api.editTask('t1', captureAny())).captured.cast<TaskPatch>();

    Future<void> postpone(PatrolTester $) async {
      await $(const Key('due-quick-postpone')).tap();
      await $.pumpAndSettle();
    }

    Future<void> tapUndo(PatrolTester $) async {
      await $('Undo').tap();
      await $.pumpAndSettle();
    }

    /// Checks or unchecks a label of the open sheet, creating it the first time.
    Future<void> toggle(PatrolTester $, String name) async {
      final chip = find.byKey(Key('label-$name'));
      if (chip.evaluate().isEmpty) {
        await $.tester.enterText(find.byKey(const Key('label-search')), name);
        await $.pumpAndSettle();
        await $(const Key('label-create')).tap();
      } else {
        await $.tester.tap(chip);
      }
      await $.pumpAndSettle();
    }

    Future<void> openLabels(PatrolTester $) async {
      await $(const Key('labels-empty')).tap();
      await $.pumpAndSettle();
    }

    Future<void> closeSheet(PatrolTester $) async {
      await $.tester.tapAt(const Offset(10, 10));
      await $.pumpAndSettle();
    }

    patrolWidgetTest('a date change is undone with the date and the time', ($) async {
      final harness = server();
      await open($, harness);
      await postpone($);
      expect(find.text('Due Tomorrow, 09:00'), findsOneWidget);

      await tapUndo($);

      expect(patches(harness), [
        const TaskPatch(dueDate: Patch.set(tomorrow)),
        const TaskPatch(dueDate: Patch.set(date), dueTime: Patch.set(LocalTime(9, 0))),
      ]);
    });

    patrolWidgetTest('a date removed from the sheet is undone too', ($) async {
      final harness = server();
      await open($, harness);
      await $(const Key('task-due')).tap();
      await $.pumpAndSettle();
      await $('No date').tap();
      await $.pumpAndSettle();
      expect(find.text('Date removed'), findsOneWidget);

      await tapUndo($);

      expect(
        patches(harness).last,
        const TaskPatch(dueDate: Patch.set(date), dueTime: Patch.set(LocalTime(9, 0))),
      );
    });

    patrolWidgetTest('a move is undone after its page was closed', ($) async {
      final harness = server();
      await open($, harness);
      await $(const Key('task-move')).tap();
      await $.pumpAndSettle();
      await $(const Key('move-project-p2')).tap();
      await $.pumpAndSettle();
      expect(find.text('Moved to Home'), findsOneWidget);
      await $(BackButton).tap();
      await $.pumpAndSettle();
      expect(find.byKey(title), findsNothing);

      await tapUndo($);

      expect(patches(harness).last, const TaskPatch(projectId: ProjectId('inbox')));
    });

    patrolWidgetTest('the labels give one notice on closing, with the net change', ($) async {
      final harness = server();
      await open($, harness);
      await openLabels($);
      await toggle($, 'docs');
      await toggle($, 'bug');
      await toggle($, 'bug');
      expect(find.text('Labels changed'), findsNothing);
      await closeSheet($);
      expect(find.text('Labels changed'), findsOneWidget);

      await tapUndo($);

      expect(patches(harness).last, const TaskPatch(removeLabels: ['docs']));
    });

    patrolWidgetTest('labels left as they were give no notice', ($) async {
      final harness = server();
      await open($, harness);
      await openLabels($);
      await toggle($, 'docs');
      await toggle($, 'docs');
      await closeSheet($);

      expect(find.byType(SnackBar), findsNothing);
    });

    patrolWidgetTest('a label still being written when the sheet closes counts', ($) async {
      final harness = server();
      final answer = Completer<Task>();
      when(() => harness.api.editTask(any(), any())).thenAnswer((_) => answer.future);
      await open($, harness);
      await openLabels($);
      await $.tester.enterText(find.byKey(const Key('label-search')), 'docs');
      await $.tester.pump();
      await $.tester.tap(find.byKey(const Key('label-create')));
      await closeSheet($);

      answer.complete(milk.copyWith(labels: [aLabel('docs', project: 'inbox')]));
      await $.pumpAndSettle();

      expect(find.text('Labels changed'), findsOneWidget);
    });

    patrolWidgetTest('a failed undo says why and offers it again', ($) async {
      final harness = server();
      await open($, harness);
      await postpone($);
      when(() => harness.api.editTask(any(), any()))
          .thenAnswer((_) async => throw apiFailure(NudoApiExceptionKind.unreachable));
      await tapUndo($);
      expect(find.text('Due Tomorrow, 09:00'), findsNothing);
      expect(find.text('Undo'), findsOneWidget);

      when(() => harness.api.editTask(any(), any())).thenAnswer((_) async => milk);
      await tapUndo($);

      expect(patches(harness), hasLength(3));
      expect(find.byType(SnackBar), findsNothing);
    });

    patrolWidgetTest('an undo of a task that is gone is not offered again', ($) async {
      final harness = server();
      await open($, harness);
      await postpone($);
      when(() => harness.api.editTask(any(), any())).thenAnswer(
        (_) async => throw apiFailure(
          NudoApiExceptionKind.notFound,
          body: const ErrorBody(code: 'not_found', error: 'no such task'),
        ),
      );

      await tapUndo($);

      expect(find.byType(SnackBar), findsOneWidget);
      expect(find.text('Undo'), findsNothing);
    });
  });
}
