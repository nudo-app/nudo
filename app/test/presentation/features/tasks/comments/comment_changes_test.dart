import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo/app.dart';
import 'package:nudo/domain/app_settings.dart';
import 'package:nudo/domain/providers/tasks_snapshot.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;
import 'package:patrol_finders/patrol_finders.dart';

import '../../../../support/app_harness.dart';
import '../../../../support/fakes.dart';

/// Editing and deleting comments.
void main() {
  const field = Key('comment-text');
  const send = Key('comment-send');
  const warning = Key('comment-warning');
  const edit = Key('comment-edit');
  const delete = Key('comment-delete');
  const confirm = Key('comment-delete-confirm');
  const cancel = Key('comment-delete-cancel');
  Key menu(String id) => Key('comment-menu-$id');

  /// The comments of the task `t1` on the server, and its stage. The user is `u-Diego`.
  late List<Comment> stored;
  late String? stage;

  Comment mine(String id, {String? replyTo}) =>
      aComment(id, replyTo: replyTo).copyWith(createdBy: 'u-Diego');
  Comment theirs(String id) => aComment(id).copyWith(createdBy: 'u-Ana');

  setUp(() {
    stored = [mine('a')];
    stage = null;
  });

  AppHarness setup({Role role = Role.owner}) {
    registerFallbackValue(const AddComment());
    registerFallbackValue(const EditComment());
    registerFallbackValue(const CommentId('x'));
    final harness = AppHarness(
      projects: [aProject('inbox', kind: ProjectKind.inbox, role: role)],
      tasks: [aTask('t1', project: 'inbox', title: 'Buy milk', due: const LocalDate(2026, 11, 28))],
    );
    when(() => harness.api.task(any())).thenAnswer(
      (_) async =>
          aTask('t1', project: 'inbox', title: 'Buy milk', stage: stage).copyWith(comments: stored),
    );
    when(() => harness.api.editComment(any(), any())).thenAnswer((call) async {
      final id = call.positionalArguments[0] as CommentId;
      final body = (call.positionalArguments[1] as EditComment).bodyMd;
      stored = [for (final c in stored) c.id == id ? c.copyWith(bodyMd: body) : c];
      return stored.firstWhere((c) => c.id == id);
    });
    when(() => harness.api.deleteComment(any())).thenAnswer((call) async {
      final id = call.positionalArguments.single as CommentId;
      stored = [
        for (final c in stored)
          if (c.id != id) c,
      ];
    });
    return harness;
  }

  Future<void> open(PatrolTester $, AppHarness harness) async {
    // Tall enough for the whole page: the list only builds what is in sight.
    $.tester.view.devicePixelRatio = 1;
    $.tester.view.physicalSize = const Size(500, 2000);
    addTearDown($.tester.view.reset);
    await harness.pump($);
    await $('Buy milk').tap();
    await $.pumpAndSettle();
  }

  Future<void> reload(PatrolTester $) async {
    final container = ProviderScope.containerOf($.tester.element(find.byType(NudoApp)));
    await container.read(tasksSnapshotProvider.notifier).reloadTasks();
    await $.pumpAndSettle();
  }

  Future<void> tap(PatrolTester $, Key key) async {
    await $.tester.tap(find.byKey(key));
    await $.pumpAndSettle();
  }

  Future<void> choose(PatrolTester $, String comment, Key action) async {
    await tap($, menu(comment));
    await tap($, action);
  }

  Future<void> write(PatrolTester $, String value) async {
    await $.tester.enterText(find.byKey(field), value);
    await $.pump();
  }

  /// Closes the sheet, as a tap outside it does.
  Future<void> closeSheet(PatrolTester $) async {
    await $.tester.tapAt(const Offset(10, 10));
    await $.pumpAndSettle();
  }

  String written(PatrolTester $) => $.tester.widget<TextField>(find.byKey(field)).controller!.text;

  bool canSend(PatrolTester $) => $.tester.widget<FilledButton>(find.byKey(send)).enabled;

  patrolWidgetTest('a member is offered nothing on the comments of others', ($) async {
    stored = [mine('a'), theirs('b')];
    await open($, setup(role: Role.editor));

    expect(find.byKey(menu('b')), findsNothing);
    await tap($, menu('a'));
    expect(find.byKey(edit), findsOneWidget);
    expect(find.byKey(delete), findsOneWidget);
  });

  patrolWidgetTest('the owner is offered to delete the comment of another, not to edit it', (
    $,
  ) async {
    stored = [theirs('b')];
    await open($, setup());

    await tap($, menu('b'));
    expect(find.byKey(edit), findsNothing);
    expect(find.byKey(delete), findsOneWidget);
  });

  patrolWidgetTest('an edit with a name in comments set signs nothing', ($) async {
    final harness = setup();
    harness.storage.looks = const AppSettings(commentName: 'Someone else');
    await open($, harness);

    await choose($, 'a', edit);
    await write($, 'Better');
    await tap($, send);

    final sent =
        verify(() => harness.api.editComment(const CommentId('a'), captureAny())).captured.single
            as EditComment;
    expect(sent.toJson(), {'body_md': 'Better'});
    verifyNever(() => harness.api.addComment(any(), any()));
    expect(stored.single.author, 'Ana');
  });

  patrolWidgetTest('editing saves the new text', ($) async {
    final harness = setup();
    await open($, harness);

    await choose($, 'a', edit);
    expect(written($), 'Comment a');
    expect(canSend($), isFalse);
    await write($, 'Better');
    await tap($, send);

    final sent =
        verify(() => harness.api.editComment(const CommentId('a'), captureAny())).captured.single
            as EditComment;
    expect(sent.bodyMd, 'Better');
    expect(find.byKey(field), findsNothing);
    expect($('Comment edited'), findsOneWidget);
    expect($('Better'), findsOneWidget);
    verifyNever(() => harness.api.addComment(any(), any()));
  });

  patrolWidgetTest('a failed save keeps the text, apart from a new comment and a reply', ($) async {
    final harness = setup();
    when(() => harness.api.editComment(any(), any()))
        .thenThrow(apiFailure(NudoApiExceptionKind.unreachable));
    await open($, harness);

    await choose($, 'a', edit);
    await write($, 'Edited');
    await tap($, send);
    expect(find.byKey(const Key('comment-failure')), findsOneWidget);
    expect(written($), 'Edited');
    await closeSheet($);

    await tap($, const Key('comment-add'));
    expect(written($), isEmpty);
    await closeSheet($);
    await tap($, const Key('comment-reply-a'));
    expect(written($), isEmpty);
    await closeSheet($);
    await choose($, 'a', edit);
    expect(written($), 'Edited');
  });

  patrolWidgetTest('a save whose answer was lost is not taken for a change made elsewhere', (
    $,
  ) async {
    final harness = setup();
    when(() => harness.api.editComment(any(), any())).thenAnswer((_) async {
      stored = [mine('a').copyWith(bodyMd: 'Edited')];
      throw apiFailure(NudoApiExceptionKind.timeout);
    });
    await open($, harness);
    await choose($, 'a', edit);
    await write($, 'Edited');
    await tap($, send);

    await reload($);
    await write($, 'Edited again');

    expect(find.byKey(warning), findsNothing);
    stored = [mine('a').copyWith(bodyMd: 'Theirs')];
    await reload($);
    expect(find.byKey(warning), findsOneWidget);
  });

  patrolWidgetTest('a field not touched follows a comment edited elsewhere', ($) async {
    await open($, setup());
    await choose($, 'a', edit);

    stored = [mine('a').copyWith(bodyMd: 'Theirs')];
    await reload($);

    expect(written($), 'Theirs');
    expect(find.byKey(warning), findsNothing);
    expect(canSend($), isFalse);
  });

  patrolWidgetTest('a comment edited elsewhere while being edited keeps the text and says so', (
    $,
  ) async {
    await open($, setup());
    await choose($, 'a', edit);
    await write($, 'Mine');

    stored = [mine('a').copyWith(bodyMd: 'Theirs')];
    await reload($);

    expect(written($), 'Mine');
    expect($('This comment changed elsewhere. Saving replaces it with your text'), findsOneWidget);
    expect(canSend($), isTrue);
  });

  patrolWidgetTest('the text of an edit of a comment deleted elsewhere is not lost', ($) async {
    final harness = setup();
    await open($, harness);
    await choose($, 'a', edit);
    await write($, 'Mine');

    stored = [];
    await reload($);

    expect(written($), 'Mine');
    expect(find.byKey(warning), findsOneWidget);
    expect(canSend($), isFalse);
    await closeSheet($);
    await tap($, const Key('comment-add'));
    expect(written($), 'Mine');
    verifyNever(() => harness.api.editComment(any(), any()));
  });

  patrolWidgetTest('cancelling the deletion deletes nothing', ($) async {
    final harness = setup();
    await open($, harness);

    await choose($, 'a', delete);
    expect($('This can’t be undone.'), findsOneWidget);
    await tap($, cancel);

    verifyNever(() => harness.api.deleteComment(any()));
    expect($('Comment a'), findsOneWidget);
  });

  patrolWidgetTest('confirming the deletion deletes the comment', ($) async {
    final harness = setup();
    await open($, harness);

    await choose($, 'a', delete);
    await tap($, confirm);

    verify(() => harness.api.deleteComment(const CommentId('a'))).called(1);
    expect($('Comment deleted'), findsOneWidget);
    expect($('Comment a'), findsNothing);
  });

  patrolWidgetTest('a deletion that fails says why', ($) async {
    final harness = setup();
    when(() => harness.api.deleteComment(any())).thenThrow(
      apiFailure(
        NudoApiExceptionKind.forbidden,
        body: const ErrorBody(error: 'no', code: 'forbidden'),
      ),
    );
    await open($, harness);

    await choose($, 'a', delete);
    await tap($, confirm);

    expect($('Comment deleted'), findsNothing);
    expect($('You are not allowed to do this'), findsOneWidget);
    expect($('Comment a'), findsOneWidget);
  });

  patrolWidgetTest('deleting a comment that is already gone is done', ($) async {
    final harness = setup();
    when(() => harness.api.deleteComment(any())).thenAnswer((_) async {
      stored = [];
      throw apiFailure(
        NudoApiExceptionKind.notFound,
        body: const ErrorBody(error: 'gone', code: 'not_found', entity: 'comment'),
      );
    });
    await open($, harness);

    await choose($, 'a', delete);
    await tap($, confirm);

    expect($('Comment deleted'), findsOneWidget);
    expect($('Comment a'), findsNothing);
  });

  const reopens =
      'It answers a question: the question will be open again and the task goes back to needs input.';

  patrolWidgetTest('deleting the answer to a question warns, and shows the new stage', ($) async {
    stored = [aComment('q', question: true), mine('a', replyTo: 'q')];
    stage = 'open';
    final harness = setup();
    when(() => harness.api.deleteComment(any())).thenAnswer((_) async {
      stored = [stored.first];
      stage = 'needs-input';
    });
    await open($, harness);

    await choose($, 'a', delete);
    expect(find.textContaining(reopens), findsOneWidget);
    await tap($, confirm);

    expect($.tester.widget<Text>(find.byKey(const Key('task-stage'))).data, 'needs input');
  });

  patrolWidgetTest('the confirmation does not say that a completed task moves', ($) async {
    stored = [aComment('q', question: true), mine('a', replyTo: 'q')];
    final harness = setup();
    when(() => harness.api.task(any())).thenAnswer(
      (_) async => aTask(
        't1',
        project: 'inbox',
        title: 'Buy milk',
      ).copyWith(comments: stored, completedAt: testNow),
    );
    await open($, harness);

    await choose($, 'a', delete);

    expect(find.textContaining('the question will be open again.'), findsOneWidget);
    expect(find.textContaining('needs input'), findsNothing);
  });

  patrolWidgetTest('a question with another answer does not reopen', ($) async {
    stored = [aComment('q', question: true), mine('a', replyTo: 'q'), mine('b', replyTo: 'q')];
    await open($, setup());

    await choose($, 'a', delete);

    expect(find.textContaining(reopens), findsNothing);
  });

  patrolWidgetTest('the confirmation says that the comment changed elsewhere', ($) async {
    await open($, setup());
    await choose($, 'a', delete);

    stored = [mine('a').copyWith(bodyMd: 'Theirs')];
    await reload($);

    expect(find.textContaining('changed elsewhere'), findsOneWidget);
    expect(find.byKey(confirm), findsOneWidget);
  });

  patrolWidgetTest('the confirmation of a comment deleted elsewhere only closes', ($) async {
    final harness = setup();
    await open($, harness);
    await choose($, 'a', delete);

    stored = [];
    await reload($);

    expect($('This comment was already deleted.'), findsOneWidget);
    expect(find.byKey(confirm), findsNothing);
    await tap($, cancel);
    verifyNever(() => harness.api.deleteComment(any()));
  });

  patrolWidgetTest('the confirmation closes with the page of a task that is gone', ($) async {
    final harness = setup();
    await open($, harness);
    await choose($, 'a', delete);

    when(() => harness.api.task(any())).thenThrow(
      apiFailure(
        NudoApiExceptionKind.notFound,
        body: const ErrorBody(error: 'gone', code: 'not_found', entity: 'task'),
      ),
    );
    await reload($);

    expect(find.byKey(confirm), findsNothing);
    expect($('This task no longer exists'), findsOneWidget);
    verifyNever(() => harness.api.deleteComment(any()));
  });
}
