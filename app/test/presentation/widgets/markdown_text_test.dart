import 'package:flutter/gestures.dart';
// The one `flutter_markdown_plus` builds, which is not that of `material_ui`.
// ignore: deprecated_member_use
import 'package:flutter/material.dart' as flutter show SelectableText;
import 'package:flutter_markdown_plus/flutter_markdown_plus.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo/app.dart';
import 'package:nudo/domain/providers/tasks_snapshot.dart';
import 'package:nudo/services/link_opener.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;
import 'package:patrol_finders/patrol_finders.dart';

import '../../support/app_harness.dart';
import '../../support/fakes.dart';

void main() {
  final opened = <Uri>[];

  setUp(opened.clear);

  Task milk({String notes = '', List<Comment> comments = const []}) => aTask(
    't1',
    project: 'inbox',
    title: 'Buy milk',
    due: const LocalDate(2026, 11, 28),
  ).copyWith(notesMd: notes, comments: comments);

  final bread = aTask('abc123', project: 'inbox', title: 'Buy bread');

  /// The detail of `t1`, with [shown] as its server has it and [loaded] in the lists.
  Future<AppHarness> open(PatrolTester $, Task shown, {List<Task>? loaded}) async {
    final harness = AppHarness(
      projects: [aProject('inbox', kind: ProjectKind.inbox)],
      tasks: [
        milk(),
        ...loaded ?? [bread],
      ],
      overrides: [
        linkOpenerProvider.overrideWithValue((uri) async {
          opened.add(uri);
          return true;
        }),
      ],
    );
    when(() => harness.api.task(any()))
        .thenAnswer((call) async => call.positionalArguments.single == shown.id ? shown : bread);
    await harness.pump($);
    await $('Buy milk').tap();
    await $.pumpAndSettle();
    return harness;
  }

  /// The pieces of the texts on screen that can be tapped, in order.
  List<TextSpan> links(PatrolTester $) {
    final found = <TextSpan>[];
    for (final text in $.tester.widgetList<flutter.SelectableText>(
      find.descendant(of: find.byType(MarkdownBody), matching: find.byType(flutter.SelectableText)),
    )) {
      text.textSpan!.visitChildren((span) {
        if (span is TextSpan && span.recognizer != null) found.add(span);
        return true;
      });
    }
    return found;
  }

  List<String?> linked(PatrolTester $) => [for (final link in links($)) link.text];

  Future<void> tap(PatrolTester $, TextSpan link) async {
    (link.recognizer! as TapGestureRecognizer).onTap!();
    await $.pumpAndSettle();
  }

  patrolWidgetTest('a short id in the notes opens its task, and Back returns', ($) async {
    await open($, milk(notes: 'After abc123.'));

    await tap($, links($).single);
    expect($('Buy bread'), findsOneWidget);

    await $(BackButton).tap();
    await $.pumpAndSettle();
    expect(linked($), ['abc123']);
  });

  patrolWidgetTest('it also links in comments, questions and answers', ($) async {
    await open(
      $,
      milk(
        comments: [
          aComment('c1', body: 'Note on abc123'),
          aComment('c2', body: 'Is abc123 done?', options: ['Yes']),
          aComment('c3', body: 'Yes, abc123 is', replyTo: 'c2'),
        ],
      ),
    );
    await $(const Key('comment-reply-c3')).scrollTo();
    await $.pumpAndSettle();

    expect(linked($), ['abc123', 'abc123', 'abc123']);
  });

  patrolWidgetTest('inline code links, in the font of code', ($) async {
    await open($, milk(notes: 'Run `abc123` or ``nudo done abc123 now``'));

    expect(linked($), ['abc123', 'abc123']);
    final scheme = Theme.of($.tester.element(find.byType(MarkdownBody))).colorScheme;
    for (final link in links($)) {
      expect(link.style!.fontFamily, 'monospace');
      expect(link.style!.color, scheme.primary);
    }
    expect(find.textContaining('nudo done abc123 now', findRichText: true), findsOneWidget);
  });

  patrolWidgetTest('code blocks and URLs are not links to a task', ($) async {
    await open(
      $,
      milk(
        notes:
            '```\nabc123\n```\n\n'
            'https://example.com/abc123 and "https://example.com/abc123"\n\n'
            '`https://example.com/abc123`',
      ),
    );

    // Only the bare URL is a link, to the browser.
    expect(linked($), ['https://example.com/abc123']);
    await tap($, links($).single);
    expect(opened, [Uri.parse('https://example.com/abc123')]);
  });

  patrolWidgetTest('a link already written wins over a short id inside it', ($) async {
    await open($, milk(notes: '[see **abc123** and `abc123`](https://x.org) then abc123'));

    final found = links($);
    expect(found.map((link) => link.text).join(), 'see abc123 and abc123abc123');
    await tap($, found[found.length - 2]);
    expect(opened, [Uri.parse('https://x.org')]);
    await tap($, found.last);
    expect(opened, hasLength(1));
    expect($('Buy bread'), findsOneWidget);
  });

  patrolWidgetTest('a short id right after a written link is a link', ($) async {
    await open($, milk(notes: '[a](https://x.org)abc123'));

    expect(linked($), ['a', 'abc123']);
    await tap($, links($).last);
    expect($('Buy bread'), findsOneWidget);
  });

  patrolWidgetTest('a task link written by hand opens no task the text does not name', ($) async {
    final rye = aTask('t9', project: 'inbox', title: 'Buy rye').copyWith(shortId: '44862a');
    await open($, milk(notes: '[rye](nudo-task:t9) and abc123'), loaded: [bread, rye]);

    await tap($, links($).first);
    // Left to the opener, which only opens web and mail addresses.
    expect(opened, [Uri.parse('nudo-task:t9')]);
    expect(find.widgetWithText(TextField, 'Buy milk'), findsOneWidget);
  });

  patrolWidgetTest('a task that appears later turns its short id into a link', ($) async {
    final harness = await open($, milk(notes: 'After abc123'), loaded: []);
    expect(linked($), isEmpty);

    when(() => harness.api.tasks(any())).thenAnswer((_) async => [milk(), bread]);
    final container = ProviderScope.containerOf($.tester.element(find.byType(NudoApp)));
    await container.read(tasksSnapshotProvider.notifier).reloadTasks();
    await $.pumpAndSettle();

    expect(linked($), ['abc123']);
  });

  patrolWidgetTest('a change that leaves the links alone does not parse again', ($) async {
    final harness = await open($, milk(notes: 'After abc123'));
    final before = links($).single.recognizer;

    when(() => harness.api.tasks(any()))
        .thenAnswer((_) async => [milk(), bread.copyWith(title: 'Buy rye bread')]);
    final container = ProviderScope.containerOf($.tester.element(find.byType(NudoApp)));
    await container.read(tasksSnapshotProvider.notifier).reloadTasks();
    await $.pumpAndSettle();

    expect(links($).single.recognizer, same(before));
  });
}
