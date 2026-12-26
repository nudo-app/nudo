import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo/app.dart';
import 'package:nudo/domain/providers/tasks_snapshot.dart';
import 'package:nudo/presentation/features/tasks/detail/notes_drafts.dart';
import 'package:nudo/presentation/features/tasks/detail/title_drafts.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;
import 'package:patrol_finders/patrol_finders.dart';

import '../../../../support/app_harness.dart';
import '../../../../support/fakes.dart';

/// Stands for the server's hash: what matters is that it follows the notes.
String hashOf(String notes) => 'hash of $notes';

NudoApiException failure(String code, {String error = 'failed'}) => NudoApiException(
  requestOptions: RequestOptions(path: '/'),
  kind: NudoApiExceptionKind.invalid,
  body: ErrorBody(error: error, code: code),
);

/// A server with the task `t1`, which applies the patches it is sent.
class Server {
  Server({int apiVersion = apiVersionContinuedNotes}) {
    registerFallbackValue(const TaskPatch());
    harness = AppHarness(
      apiVersion: apiVersion,
      projects: [aProject('inbox', kind: ProjectKind.inbox)],
      tasks: [aTask('t1', project: 'inbox', title: 'Buy milk', due: const LocalDate(2026, 11, 28))],
    );
    when(() => harness.api.task(any())).thenAnswer((_) async => task);
    when(() => harness.api.editTask(any(), any())).thenAnswer((call) async {
      final patch = call.positionalArguments[1] as TaskPatch;
      patches.add(patch);
      await held?.future;
      if (error case final error?) throw error;
      return apply(patch);
    });
  }

  late final AppHarness harness;
  var title = 'Buy milk';
  var notes = 'Old';

  /// The patches received, and whether they are kept waiting or refused.
  final patches = <TaskPatch>[];
  Completer<void>? held;
  NudoApiException? error;

  Task get task => aTask(
    't1',
    project: 'inbox',
    title: title,
  ).copyWith(notesMd: notes, notesHash: hashOf(notes));

  Task apply(TaskPatch patch) {
    if (patch.ifNotesHash case final hash? when hash != hashOf(notes)) {
      throw failure('notes_changed');
    }
    title = patch.title ?? title;
    notes = patch.notesMd ?? notes;
    return task;
  }
}

void main() {
  const titleKey = Key('task-title');
  const notesKey = Key('task-notes');
  const pause = Duration(seconds: 2);

  Future<void> open(PatrolTester $, Server server) async {
    await server.harness.pump($);
    await $('Buy milk').tap();
    await $.pumpAndSettle();
  }

  TextEditingController controller(PatrolTester $, Key key) =>
      $.tester.widget<TextField>(find.byKey(key)).controller!;

  bool focused(PatrolTester $, Key key) =>
      $.tester.widget<TextField>(find.byKey(key)).focusNode!.hasFocus;

  ProviderContainer container(PatrolTester $) =>
      ProviderScope.containerOf($.tester.element(find.byType(NudoApp)));

  /// Types into the field, which keeps the focus.
  Future<void> type(PatrolTester $, Key key, String text) async {
    await $.tester.enterText(find.byKey(key), text);
    await $.pump();
  }

  Future<void> wait(PatrolTester $, [Duration time = pause]) async {
    await $.pump(time);
    await $.pumpAndSettle();
  }

  Future<void> leaveField(PatrolTester $) async {
    FocusManager.instance.primaryFocus?.unfocus();
    await $.pumpAndSettle();
  }

  Future<void> editNotes(PatrolTester $, String text) async {
    await $(const Key('notes-edit')).tap();
    await type($, notesKey, text);
  }

  Future<void> background(PatrolTester $) async {
    for (final state in [AppLifecycleState.inactive, AppLifecycleState.hidden]) {
      $.tester.binding.handleAppLifecycleStateChanged(state);
    }
    await $.pumpAndSettle();
    for (final state in [AppLifecycleState.inactive, AppLifecycleState.resumed]) {
      $.tester.binding.handleAppLifecycleStateChanged(state);
    }
    await $.pumpAndSettle();
  }

  Future<void> back(PatrolTester $) async {
    await $(BackButton).tap();
    await $.pumpAndSettle();
  }

  patrolWidgetTest('the title is saved when typing pauses, and stays in edit', ($) async {
    final server = Server();
    await open($, server);

    await type($, titleKey, 'Buy oat milk');
    await $.pump(const Duration(milliseconds: 1900));
    expect(server.patches, isEmpty);
    await wait($, const Duration(milliseconds: 100));

    expect(server.patches.single.title, 'Buy oat milk');
    expect(focused($, titleKey), isTrue);
    expect(controller($, titleKey).text, 'Buy oat milk');
    await leaveField($);
    expect(server.patches, hasLength(1));
  });

  patrolWidgetTest('typing that does not pause is saved every 15 seconds', ($) async {
    final server = Server();
    await open($, server);

    for (var second = 1; second <= 15; second++) {
      await type($, titleKey, 'Buy ${'very ' * second}good milk');
      await $.pump(const Duration(seconds: 1));
    }

    expect(server.patches, hasLength(1));
  });

  patrolWidgetTest('one save at a time, and what was typed meanwhile follows it', ($) async {
    final server = Server();
    await open($, server);
    server.held = Completer<void>();

    await type($, titleKey, 'Buy oat');
    await wait($);
    await type($, titleKey, 'Buy oat milk');
    controller($, titleKey).selection = const TextSelection.collapsed(offset: 3);
    await wait($);
    expect(server.patches, hasLength(1));
    server.held!.complete();
    await $.pumpAndSettle();

    expect(server.patches.map((patch) => patch.title), ['Buy oat', 'Buy oat milk']);
    expect(focused($, titleKey), isTrue);
    expect(controller($, titleKey).selection.baseOffset, 3);
  });

  patrolWidgetTest('leaving waits for the save in flight and sends the rest', ($) async {
    final server = Server();
    await open($, server);
    server.held = Completer<void>();

    await editNotes($, 'One');
    await wait($);
    await type($, notesKey, 'One, two');
    await $(BackButton).tap();
    await $.pump(const Duration(seconds: 1));
    expect(server.patches, hasLength(1));
    server.held!.complete();
    await $.pumpAndSettle();

    expect(server.notes, 'One, two');
    expect(server.patches.last.ifNotesHash, hashOf('One'));
    expect(container($).read(notesDraftsProvider), isEmpty);
  });

  patrolWidgetTest('the notes are saved on a pause, each save over the previous one', ($) async {
    final server = Server();
    await open($, server);

    await editNotes($, 'One');
    await wait($);
    await type($, notesKey, 'One, two');
    await wait($);

    expect(server.patches.map((patch) => patch.ifNotesHash), [hashOf('Old'), hashOf('One')]);
    expect(server.patches.map((patch) => patch.continuesEdit), [false, true]);
    expect(focused($, notesKey), isTrue);
    expect(find.byKey(const Key('notes-done')), findsOneWidget);
  });

  patrolWidgetTest('a save that changes nothing is not continued', ($) async {
    final server = Server();
    await open($, server);
    // The first answer has the notes the server had.
    final answer = server.harness.api;
    when(() => answer.editTask(any(), any())).thenAnswer((call) async {
      final patch = call.positionalArguments[1] as TaskPatch;
      server.patches.add(patch);
      return server.patches.length == 1 ? server.task : server.apply(patch);
    });

    await editNotes($, 'Old ');
    await wait($);
    await type($, notesKey, 'One');
    await wait($);
    await type($, notesKey, 'One, two');
    await wait($);

    expect(server.patches.map((patch) => patch.continuesEdit), [false, false, true]);
  });

  patrolWidgetTest('with an older server the notes wait until leaving', ($) async {
    final server = Server(apiVersion: apiVersionContinuedNotes - 1);
    await open($, server);

    await type($, titleKey, 'Buy oat milk');
    await wait($);
    expect(server.patches.single.title, 'Buy oat milk');

    await editNotes($, 'One');
    await wait($, const Duration(seconds: 20));
    expect(server.patches, hasLength(1));
    await background($);
    expect(server.patches.last.notesMd, 'One');
    await type($, notesKey, 'One, two');
    await leaveField($);

    expect(server.patches.last.notesMd, 'One, two');
    expect(server.patches.map((patch) => patch.continuesEdit), everyElement(isFalse));
  });

  patrolWidgetTest('going to the background saves without leaving the field', ($) async {
    final server = Server();
    await open($, server);

    await type($, titleKey, 'Buy oat milk');
    await background($);
    expect(server.patches.single.title, 'Buy oat milk');
    await editNotes($, 'One');
    await background($);

    expect(server.patches.last.notesMd, 'One');
    expect(focused($, notesKey), isTrue);
  });

  patrolWidgetTest('a title that failed to save is there on coming back', ($) async {
    final server = Server();
    await open($, server);
    server.error = failure('invalid');

    await type($, titleKey, 'Buy oat milk');
    await back($);
    await $('Buy milk').tap();
    await $.pumpAndSettle();
    expect(controller($, titleKey).text, 'Buy oat milk');
    // A reload does not overwrite it.
    server.title = 'Renamed';
    await container($).read(tasksSnapshotProvider.notifier).reloadTasks();
    await $.pumpAndSettle();
    expect(controller($, titleKey).text, 'Buy oat milk');

    server.error = null;
    await $(titleKey).tap();
    await leaveField($);

    expect(server.title, 'Buy oat milk');
    expect(container($).read(titleDraftsProvider), isEmpty);
  });

  patrolWidgetTest('an empty title is not saved, and the last one saved comes back', ($) async {
    final server = Server();
    await open($, server);

    await type($, titleKey, 'Buy oat milk');
    await wait($);
    await type($, titleKey, ' ');
    await wait($);
    expect(server.patches, hasLength(1));
    await leaveField($);

    expect(server.patches, hasLength(1));
    expect(controller($, titleKey).text, 'Buy oat milk');
  });

  patrolWidgetTest('a failure is shown once until a save works, without retrying', ($) async {
    final server = Server();
    await open($, server);
    server.error = failure('title_too_long');
    final messenger = ScaffoldMessenger.of($.tester.element(find.byKey(titleKey)));

    await type($, titleKey, 'Buy oat');
    await wait($);
    expect(find.byType(SnackBar), findsOneWidget);
    messenger.removeCurrentSnackBar();
    await wait($, const Duration(seconds: 30));
    expect(server.patches, hasLength(1));

    await type($, titleKey, 'Buy oat milk');
    await wait($);
    expect(server.patches, hasLength(2));
    expect(find.byType(SnackBar), findsNothing);
    server.error = null;
    await type($, titleKey, 'Buy oat milk!');
    await wait($);
    server.error = failure('title_too_long');
    await type($, titleKey, 'Buy oat milk!!');
    await wait($);

    expect(find.byType(SnackBar), findsOneWidget);
  });

  patrolWidgetTest('a conflict stops the autosave until it is solved', ($) async {
    final server = Server();
    await open($, server);

    await editNotes($, 'One');
    await wait($);
    server.notes = 'Theirs';
    await type($, notesKey, 'Mine');
    await wait($);
    expect(find.byKey(const Key('notes-conflict')), findsOneWidget);
    expect(focused($, notesKey), isTrue);
    await type($, notesKey, 'Mine, merged');
    await wait($);
    await background($);
    expect(server.patches, hasLength(2));

    await $(const Key('notes-keep-mine')).tap();
    await $.pumpAndSettle();

    expect(server.notes, 'Mine, merged');
    expect(server.patches.last.continuesEdit, isFalse);
  });

  patrolWidgetTest('notes the server already has count as saved', ($) async {
    final server = Server();
    await open($, server);
    await editNotes($, 'One');
    // The server applied an earlier save whose answer was lost.
    server.notes = 'One';

    await wait($);
    expect(find.byKey(const Key('notes-conflict')), findsNothing);
    expect(find.byType(SnackBar), findsNothing);
    await type($, notesKey, 'One, two');
    await wait($);

    expect(server.patches.last.ifNotesHash, hashOf('One'));
    expect(server.patches.last.continuesEdit, isFalse);
  });

  /// Keeps the read that follows the first save waiting until the answer is completed, with
  /// what it found when it was asked.
  Completer<void> holdFirstRead(Server server) {
    final read = Completer<void>();
    var reads = 0;
    when(() => server.harness.api.task(any())).thenAnswer((_) async {
      final found = server.task;
      if (++reads == 1) await read.future;
      return found;
    });
    return read;
  }

  /// With the second save of a field waiting behind the first one: lets both answer, and the
  /// read of the first one while the second is on its way or, if [late], after it. No read
  /// that follows the second save answers.
  Future<void> answerOutOfOrder(
    PatrolTester $,
    Server server,
    Completer<void> read, {
    required bool late,
  }) async {
    final first = server.held!;
    server.held = Completer<void>();
    first.complete();
    await $.pumpAndSettle();
    if (!late) read.complete();
    await $.pumpAndSettle();
    when(() => server.harness.api.task(any())).thenAnswer((_) => Completer<Task>().future);
    server.held!.complete();
    await $.pumpAndSettle();
    if (late) read.complete();
    await $.pumpAndSettle();
  }

  for (final late in [false, true]) {
    final moment = late ? 'after' : 'while';
    patrolWidgetTest('the read of a title save that lands $moment the next one travels', ($) async {
      final server = Server();
      await open($, server);
      final read = holdFirstRead(server);
      server.held = Completer<void>();

      await type($, titleKey, 'Buy oat');
      await $.pump(pause);
      await type($, titleKey, 'Buy oat milk');
      await leaveField($);
      await answerOutOfOrder($, server, read, late: late);

      expect(controller($, titleKey).text, 'Buy oat milk');
    });

    patrolWidgetTest('the read of a notes save that lands $moment the next one travels', ($) async {
      final server = Server();
      await open($, server);
      final read = holdFirstRead(server);
      server.held = Completer<void>();

      await editNotes($, 'One');
      await $.pump(pause);
      await type($, notesKey, 'One, two');
      await leaveField($);
      await answerOutOfOrder($, server, read, late: late);

      expect(find.text('One, two', findRichText: true), findsOneWidget);
    });
  }

  /// Makes the server apply the next patch and lose its answer.
  void loseAnswer(Server server) {
    var lost = false;
    when(() => server.harness.api.editTask(any(), any())).thenAnswer((call) async {
      final patch = call.positionalArguments[1] as TaskPatch;
      server.patches.add(patch);
      final task = server.apply(patch);
      if (!lost) {
        lost = true;
        throw NudoApiException(
          requestOptions: RequestOptions(path: '/'),
          kind: NudoApiExceptionKind.timeout,
        );
      }
      return task;
    });
  }

  patrolWidgetTest('typing back the title after a lost answer sends it again', ($) async {
    final server = Server();
    await open($, server);
    loseAnswer(server);

    await type($, titleKey, 'Buy oat milk');
    await wait($);
    await type($, titleKey, 'Buy milk');
    await leaveField($);

    expect(server.title, 'Buy milk');
    expect(container($).read(titleDraftsProvider), isEmpty);
  });

  for (final text in ['Old', 'One, two']) {
    patrolWidgetTest('notes typed as "$text" after a lost answer are not a conflict', ($) async {
      final server = Server();
      await open($, server);
      loseAnswer(server);

      await editNotes($, 'One');
      await wait($);
      await type($, notesKey, text);
      await leaveField($);

      expect(server.notes, text);
      expect(find.byKey(const Key('notes-conflict')), findsNothing);
      expect(container($).read(notesDraftsProvider), isEmpty);
    });
  }

  for (final deleted in [true, false]) {
    final name = deleted ? 'saves nothing' : 'that fails leaves the save pending';
    patrolWidgetTest('a deletion $name', ($) async {
      final server = Server();
      await open($, server);
      final deletion = Completer<void>();
      when(() => server.harness.api.deleteTask(any())).thenAnswer((_) => deletion.future);

      await type($, titleKey, 'Buy oat milk');
      await $(const Key('task-delete')).tap();
      await $.pump(const Duration(seconds: 20));
      expect(server.patches, isEmpty);
      if (deleted) {
        deletion.complete();
      } else {
        deletion.completeError(failure('invalid'));
      }
      await $.pumpAndSettle();
      await wait($);

      expect(server.patches, hasLength(deleted ? 0 : 1));
      expect(container($).read(titleDraftsProvider), isEmpty);
    });
  }
}
