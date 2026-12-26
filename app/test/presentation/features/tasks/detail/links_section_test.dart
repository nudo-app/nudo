import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo/presentation/features/tasks/detail/links_section.dart';
import 'package:nudo/presentation/theme/app_theme.dart';
import 'package:nudo/services/link_opener.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;
import 'package:patrol_finders/patrol_finders.dart';

import '../../../../support/app_harness.dart';
import '../../../../support/fakes.dart';

void main() {
  final opened = <Uri>[];

  setUp(opened.clear);

  /// The detail of a task with [links].
  Future<void> open(PatrolTester $, List<TaskLink> links, {DateTime? completedAt}) async {
    final task = aTask(
      't1',
      project: 'inbox',
      title: 'Buy milk',
      due: const LocalDate(2026, 11, 28),
      completedAt: completedAt,
    ).copyWith(links: links);
    final harness = AppHarness(
      projects: [aProject('inbox', kind: ProjectKind.inbox)],
      tasks: [task],
      overrides: [
        linkOpenerProvider.overrideWithValue((uri) async {
          opened.add(uri);
          return true;
        }),
      ],
    );
    when(() => harness.api.task(any())).thenAnswer((_) async => task);
    await harness.pump($);
    final completed = $(const Key('section-completedToday'));
    if (completed.exists) await completed.tap();
    await $('Buy milk').tap();
    await $.pumpAndSettle();
  }

  Finder line(String id) => find.byKey(Key('link-$id'));

  String textOf(PatrolTester $, String id) => $.tester
      .widget<RichText>(find.descendant(of: line(id), matching: find.byType(RichText)).first)
      .text
      .toPlainText();

  /// The colour of the state of the link [id].
  Color? stateColor(PatrolTester $, String id) {
    Color? color;
    $.tester
        .widget<RichText>(find.descendant(of: line(id), matching: find.byType(RichText)).first)
        .text
        .visitChildren((span) {
          if (span is TextSpan && (span.text?.startsWith(' · ') ?? false)) {
            color = span.style!.color;
          }
          return true;
        });
    return color;
  }

  ColorScheme scheme(PatrolTester $) =>
      Theme.of($.tester.element(find.byType(LinksSection))).colorScheme;

  Color warning(PatrolTester $) =>
      NudoColors.of($.tester.element(find.byType(LinksSection))).warning;

  patrolWidgetTest('a link shows its name, its number or its address, and its title', ($) async {
    await open($, [
      aLink('a', name: 'The design', title: 'Draw it'),
      aLink('b'),
      aLink('c', kind: LinkKind.pullRequest, remote: '12'),
      aLink('d', kind: LinkKind.link, remote: '', state: LinkState.unknown),
      aLink('e', kind: LinkKind.unknown, state: LinkState.unknown),
    ]);

    expect(textOf($, 'a'), 'The design · open');
    expect(find.descendant(of: line('a'), matching: find.text('Draw it')), findsOneWidget);
    expect(textOf($, 'b'), 'Issue #251 · open');
    expect(find.descendant(of: line('b'), matching: find.byType(Text)), findsOneWidget);
    expect(textOf($, 'c'), 'PR #12 · open');
    expect(textOf($, 'd'), 'https://example.com/d');
    expect(textOf($, 'e'), 'https://example.com/e');

    await $(line('b')).scrollTo().tap();
    expect(opened, [Uri.parse('https://example.com/b')]);
  });

  patrolWidgetTest('each state is named, and unknown is not', ($) async {
    await open($, [
      aLink('a'),
      aLink('b', state: LinkState.closed),
      aLink('c', state: LinkState.merged),
      aLink('d', state: LinkState.deleted),
      aLink('e', state: LinkState.unknown),
    ]);

    expect(textOf($, 'a'), 'Issue #251 · open');
    expect(textOf($, 'b'), 'Issue #251 · closed');
    expect(textOf($, 'c'), 'Issue #251 · merged');
    expect(textOf($, 'd'), 'Issue #251 · deleted');
    expect(textOf($, 'e'), 'Issue #251');
    // One is still open: nothing to say about the open task.
    expect(stateColor($, 'b'), scheme($).onSurfaceVariant);
  });

  patrolWidgetTest('an open task with everything closed or merged is warned', ($) async {
    await open($, [
      aLink('a', state: LinkState.closed),
      aLink('b', state: LinkState.merged),
      aLink('w', kind: LinkKind.link, state: LinkState.unknown),
    ]);

    expect(stateColor($, 'a'), warning($));
    expect(stateColor($, 'b'), warning($));
  });

  patrolWidgetTest('only deleted links warn of nothing', ($) async {
    await open($, [aLink('a', state: LinkState.deleted), aLink('b', state: LinkState.deleted)]);

    expect(stateColor($, 'a'), scheme($).onSurfaceVariant);
    expect(stateColor($, 'b'), scheme($).onSurfaceVariant);
  });

  patrolWidgetTest('a line is a link for a screen reader', ($) async {
    final semantics = $.tester.ensureSemantics();
    await open($, [aLink('a')]);

    expect($.tester.getSemantics(line('a')), isSemantics(isLink: true, hasTapAction: true));
    semantics.dispose();
  });

  patrolWidgetTest('an unknown state warns of nothing', ($) async {
    await open($, [
      aLink('a', state: LinkState.deleted),
      aLink('b', state: LinkState.closed),
      aLink('c', state: LinkState.unknown),
    ]);

    expect(stateColor($, 'b'), scheme($).onSurfaceVariant);
  });

  patrolWidgetTest('a completed task with an open link is warned', ($) async {
    await open($, [aLink('a'), aLink('b', state: LinkState.closed)], completedAt: testNow.toUtc());

    expect(stateColor($, 'a'), warning($));
    expect(stateColor($, 'b'), warning($));
  });

  patrolWidgetTest('a task without links has no section', ($) async {
    await open($, []);

    expect($('Links'), findsNothing);
  });
}
