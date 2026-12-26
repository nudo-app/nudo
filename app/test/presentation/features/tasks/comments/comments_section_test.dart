import 'dart:async';

import 'package:flutter/widgets.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo/app.dart';
import 'package:nudo/domain/providers/tasks_snapshot.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;
import 'package:patrol_finders/patrol_finders.dart';

import '../../../../support/app_harness.dart';
import '../../../../support/fakes.dart';

void main() {
  const add = Key('comment-add');
  const text = Key('comment-text');
  const send = Key('comment-send');

  /// A paired app whose server has the task `t1` with `stored` as its comments.
  late List<Comment> stored;
  late String? stage;

  setUp(() {
    stored = [];
    stage = null;
  });

  Task task() =>
      aTask('t1', project: 'inbox', title: 'Buy milk', stage: stage).copyWith(comments: stored);

  AppHarness setup({User? me}) {
    registerFallbackValue(const AddComment());
    final harness = AppHarness(
      projects: [aProject('inbox', kind: ProjectKind.inbox)],
      tasks: [aTask('t1', project: 'inbox', title: 'Buy milk', due: const LocalDate(2026, 11, 28))],
      me: me,
    );
    when(() => harness.api.task(any())).thenAnswer((_) async => task());
    when(() => harness.api.addComment(any(), any())).thenAnswer((call) async {
      final added = call.positionalArguments[1] as AddComment;
      return aComment('new', body: added.bodyMd, replyTo: added.replyTo);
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

  /// The comments sent, in order.
  List<AddComment> sent(AppHarness harness) =>
      verify(() => harness.api.addComment('t1', captureAny())).captured.cast<AddComment>();

  Future<void> tap(PatrolTester $, Key key) async {
    await $.tester.tap(find.byKey(key));
    await $.pumpAndSettle();
  }

  Future<void> write(PatrolTester $, String value) async {
    await $.tester.enterText(find.byKey(text), value);
    await $.pump();
  }

  /// Closes the sheet, as a tap outside it does.
  Future<void> closeSheet(PatrolTester $) async {
    await $.tester.tapAt(const Offset(10, 10));
    await $.pumpAndSettle();
  }

  String written(PatrolTester $) => $.tester.widget<TextField>(find.byKey(text)).controller!.text;

  bool enabled(PatrolTester $, Key key) =>
      $.tester.widget<FilledButton>(find.byKey(key)).onPressed != null;

  patrolWidgetTest('comments are listed oldest first, with replies indented under theirs', (
    $,
  ) async {
    stored = [aComment('a'), aComment('b', author: ''), aComment('r', author: 'Bo', replyTo: 'a')];
    await open($, setup());

    Offset at(String body) => $.tester.getTopLeft(find.text(body, findRichText: true));
    expect(at('Comment a').dy, lessThan(at('Comment r').dy));
    expect(at('Comment r').dy, lessThan(at('Comment b').dy));
    expect(at('Comment r').dx, at('Comment a').dx + 24);
    expect(find.textContaining('replying to Ana'), findsOneWidget);
    expect(find.textContaining('Bo · '), findsOneWidget);
    expect(find.text('Comments 3'), findsOneWidget);
  });

  patrolWidgetTest('an image in a comment is not loaded', ($) async {
    stored = [aComment('a', body: '![a cat](https://example.com/cat.png)')];
    await open($, setup());

    expect(find.byKey(const Key('markdown-image')), findsOneWidget);
    expect(find.text('a cat'), findsOneWidget);
    expect(find.byType(Image), findsNothing);
  });

  patrolWidgetTest('marking an option writes nothing until Send, which replies with it', ($) async {
    stage = 'needs-input';
    stored = [
      aComment('q', options: ['Yes', 'No']),
    ];
    final harness = setup();
    await open($, harness);
    const sendOption = Key('question-send-q');

    expect(enabled($, sendOption), isFalse);
    await tap($, const Key('option-q-1'));
    verifyNever(() => harness.api.addComment(any(), any()));

    await tap($, sendOption);

    final comment = sent(harness).single;
    expect(comment.replyTo, 'q');
    expect(comment.bodyMd, 'No');
    expect(comment.author, 'Diego');
    expect(find.text('Reply sent: no questions left, the task goes back to open'), findsOneWidget);
  });

  patrolWidgetTest('a failed option keeps the mark and can be sent again', ($) async {
    stored = [
      aComment('q', options: ['Yes', 'No']),
    ];
    final harness = setup();
    when(() => harness.api.addComment(any(), any()))
        .thenThrow(apiFailure(NudoApiExceptionKind.unreachable));
    await open($, harness);

    await tap($, const Key('option-q-0'));
    await tap($, const Key('question-send-q'));

    expect(find.byType(SnackBar), findsOneWidget);
    expect(enabled($, const Key('question-send-q')), isTrue);
  });

  patrolWidgetTest('a question shows whether it is answered or withdrawn', ($) async {
    stored = [
      aComment('q', options: ['Yes', 'No']),
      aComment('r', body: 'No', replyTo: 'q'),
      aComment('w', question: true, withdrawnAt: DateTime.utc(2026, 11, 2)),
    ];
    await open($, setup());

    expect(find.text('answered'), findsOneWidget);
    expect(find.text('withdrawn'), findsOneWidget);
    expect(find.byKey(const Key('question-send-q')), findsNothing);
    expect(
      find.descendant(
        of: find.byKey(const Key('option-q-1')),
        matching: find.byIcon(Icons.radio_button_checked),
      ),
      findsOneWidget,
    );
  });

  patrolWidgetTest('a reply is sent with what it answers, and the sheet closes', ($) async {
    stored = [aComment('a')];
    final harness = setup(me: aUser(name: 'admin', isAdmin: true));
    await open($, harness);

    await tap($, const Key('comment-reply-a'));
    expect(find.text('Reply to Ana'), findsOneWidget);
    expect(enabled($, send), isFalse);
    await write($, 'On it');
    await tap($, send);

    final comment = sent(harness).single;
    expect(comment.replyTo, 'a');
    expect(comment.bodyMd, 'On it');
    expect(comment.author, '');
    expect(find.byKey(text), findsNothing);
    expect(find.text('Comment added'), findsOneWidget);
  });

  patrolWidgetTest('a failure keeps the sheet with the text, also after closing it', ($) async {
    final harness = setup();
    when(() => harness.api.addComment(any(), any()))
        .thenThrow(apiFailure(NudoApiExceptionKind.unreachable));
    await open($, harness);

    await tap($, add);
    await write($, 'Do not lose me');
    await tap($, send);
    expect(find.byKey(const Key('comment-failure')), findsOneWidget);
    expect(written($), 'Do not lose me');

    await closeSheet($);
    await tap($, add);
    expect(written($), 'Do not lose me');
  });

  patrolWidgetTest('what was written outlives the page', ($) async {
    stored = [aComment('a')];
    await open($, setup());

    await tap($, const Key('comment-reply-a'));
    await write($, 'Half a reply');
    await closeSheet($);
    await $.tester.pageBack();
    await $.pumpAndSettle();
    await $('Buy milk').tap();
    await $.pumpAndSettle();

    await tap($, add);
    expect(written($), '');
    await closeSheet($);
    await tap($, const Key('comment-reply-a'));
    expect(written($), 'Half a reply');
  });

  patrolWidgetTest('a sheet closed while sending cannot send twice, and a failure keeps the text', (
    $,
  ) async {
    final harness = setup();
    var answer = Completer<Comment>();
    when(() => harness.api.addComment(any(), any())).thenAnswer((_) => answer.future);
    await open($, harness);

    await tap($, add);
    await write($, 'Slow');
    await $.tester.tap(find.byKey(send));
    await $.pump();
    await closeSheet($);
    await tap($, add);
    expect(written($), 'Slow');
    expect(enabled($, send), isFalse);
    await closeSheet($);
    answer.completeError(apiFailure(NudoApiExceptionKind.unreachable));
    await $.pumpAndSettle();
    expect(find.byType(SnackBar), findsOneWidget);

    await tap($, add);
    expect(written($), 'Slow');
    answer = Completer<Comment>();
    await $.tester.tap(find.byKey(send));
    await $.pump();
    await closeSheet($);
    await tap($, add);
    answer.complete(aComment('new'));
    await $.pumpAndSettle();

    // The reopened sheet closes too, and nothing is left to send.
    expect(find.byKey(text), findsNothing);
    await tap($, add);
    expect(written($), '');
    verify(() => harness.api.addComment(any(), any())).called(2);
  });

  patrolWidgetTest('a comment edited elsewhere is shown, and the reply being written stays', (
    $,
  ) async {
    stored = [aComment('a')];
    await open($, setup());
    await tap($, const Key('comment-reply-a'));
    await write($, 'My answer');

    stored = [aComment('a', body: 'Changed elsewhere')];
    await reload($);

    expect(find.text('Changed elsewhere', findRichText: true), findsOneWidget);
    expect(written($), 'My answer');
  });

  patrolWidgetTest('a reply to a comment deleted elsewhere is found under Comment', ($) async {
    stored = [aComment('a')];
    final harness = setup();
    await open($, harness);
    await tap($, const Key('comment-reply-a'));
    await write($, 'My answer');
    await closeSheet($);

    stored = [];
    await reload($);
    await tap($, add);

    expect(written($), 'My answer');
    await tap($, send);
    expect(sent(harness).single.replyTo, isNull);
  });

  patrolWidgetTest('a row marks a task with an open question, until it is answered', ($) async {
    final question = aComment('q', question: true);
    Task listed(String id, List<Comment> comments) => aTask(
      id,
      project: 'inbox',
      due: const LocalDate(2026, 11, 28),
    ).copyWith(comments: comments);
    final harness = AppHarness(
      tasks: [
        listed('t1', [question]),
        listed('t2', [question, aComment('r', replyTo: 'q')]),
      ],
    );
    await harness.pump($);

    expect(find.byIcon(Icons.help_outline), findsOneWidget);
  });
}
