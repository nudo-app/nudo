import 'dart:async';

import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo/domain/last_view.dart';
import 'package:nudo/domain/stats.dart';
import 'package:nudo/presentation/features/stats/heat_map.dart';
import 'package:nudo/presentation/features/stats/stats_page.dart';
import 'package:nudo/presentation/features/tasks/today_page.dart';
import 'package:nudo/presentation/theme/app_theme.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;
import 'package:patrol_finders/patrol_finders.dart';

import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';

const _project = ProjectId('p1');
final _map = find.byKey(const Key('heat-map'));
final _day = find.byKey(const Key('heat-day'));

CompletionSlot _slot(int month, int day, int count) =>
    CompletionSlot(start: DateTime(2026, month, day, 9).toUtc(), count: count);

// The test clock is Saturday 28 November 2026.
final _history = CompletionHistory(
  slots: [_slot(10, 31, 5), _slot(11, 2, 1), _slot(11, 23, 3), _slot(11, 27, 1), _slot(11, 28, 2)],
);

/// The local midnight of the Monday 52 weeks before the test clock's week.
final _since = DateTime(2025, 11, 24).toUtc();

AppHarness _harness({
  LastView lastView = const AllView(),
  int apiVersion = apiVersionUsers,
  CompletionHistory? history,
}) {
  final harness = AppHarness(
    lastView: lastView,
    apiVersion: apiVersion,
    projects: [
      aProject('inbox', kind: ProjectKind.inbox, open: 2),
      aProject('p1', name: 'Home', role: Role.editor, shared: true, open: 3, overdue: 1),
    ],
  );
  registerFallbackValue(_project);
  when(() => harness.api.allCompletions(since: any(named: 'since')))
      .thenAnswer((_) async => history ?? _history);
  when(() => harness.api.completions(any(), since: any(named: 'since')))
      .thenAnswer((_) async => history ?? _history);
  return harness;
}

Future<void> _openAll(PatrolTester $, AppHarness harness) async {
  await harness.pump($);
  await $(const Key('stats')).tap();
  expect($(StatsPage), findsOneWidget);
}

Future<void> _openProject(PatrolTester $, AppHarness harness) async {
  await harness.pump($);
  await $(const Key('project-menu')).tap();
  await $(const ValueKey('project-stats')).tap();
  expect($(ProjectStatsPage), findsOneWidget);
}

void _expectCard(String id, String value) => expect(
  find.descendant(of: find.byKey(ValueKey('stat-$id')), matching: find.text(value)),
  findsOneWidget,
  reason: id,
);

/// Taps the day of the heat map in the column [week] and the row [weekday], Monday being 0.
Future<void> _tapDay(PatrolTester $, int week, int weekday) async {
  await $.tester.ensureVisible(_map);
  await $.pumpAndSettle();
  const step = heatCell + heatGap;
  await $.tester.tapAt(
    $.tester.getTopLeft(_map) +
        Offset(week * step + heatCell / 2, heatHeader + weekday * step + heatCell / 2),
  );
  await $.pumpAndSettle();
}

void main() {
  patrolWidgetTest('the bar of All opens the figures of every project', ($) async {
    final harness = _harness();
    await _openAll($, harness);

    _expectCard('today', '2');
    _expectCard('open', '5');
    _expectCard('open', '1 overdue');
    _expectCard('week', '6');
    _expectCard('month', '7');
    _expectCard('active', '4/28');
    _expectCard('streak', '2');
    expect($('No tasks completed yet'), findsNothing);
    verify(() => harness.api.allCompletions(since: _since)).called(1);
    verifyNever(() => harness.api.completions(any(), since: any(named: 'since')));
    expect(
      $.tester.getSemantics(find.byKey(const Key('heat-summary'))).label,
      'Last 53 weeks: 12 tasks completed on 5 days',
    );
  });

  patrolWidgetTest('the menu of a project opens its figures, also for an editor', ($) async {
    // A server from before the history of every project has that of one.
    final harness = _harness(lastView: const ProjectView(_project), apiVersion: 16);
    await _openProject($, harness);

    expect($('Home'), findsOneWidget);
    _expectCard('open', '3');
    _expectCard('open', '1 overdue');
    _expectCard('today', '2');
    verify(() => harness.api.completions(_project, since: _since)).called(1);
  });

  patrolWidgetTest('the inbox has them too', ($) async {
    final harness = _harness(lastView: const ProjectView(ProjectId('inbox')));
    await _openProject($, harness);

    _expectCard('open', '2');
    expect($('1 overdue'), findsNothing);
  });

  patrolWidgetTest('a server below level 17 has no figures of every project', ($) async {
    final harness = _harness(apiVersion: 16);
    await _openAll($, harness);

    expect($('The server has no stats; update nudod'), findsOneWidget);
    expect(_map, findsNothing);
    verifyNever(() => harness.api.allCompletions(since: any(named: 'since')));
  });

  patrolWidgetTest('with nothing completed it shows the cards and an empty map', ($) async {
    await _openAll($, _harness(history: const CompletionHistory()));

    _expectCard('today', '0');
    _expectCard('streak', '0');
    expect(_map, findsOneWidget);
    expect($('No tasks completed yet'), findsOneWidget);
  });

  patrolWidgetTest('a failure offers to try again', ($) async {
    final harness = _harness();
    var fail = true;
    when(() => harness.api.allCompletions(since: any(named: 'since'))).thenAnswer((_) async {
      if (fail) throw apiFailure(NudoApiExceptionKind.unreachable);
      return _history;
    });
    await _openAll($, harness);
    expect(_map, findsNothing);

    fail = false;
    await $('Try again').tap();

    _expectCard('today', '2');
  });

  patrolWidgetTest('a reload reads again without clearing what is shown', ($) async {
    final harness = _harness();
    await _openAll($, harness);
    final next = Completer<CompletionHistory>();
    when(() => harness.api.allCompletions(since: any(named: 'since')))
        .thenAnswer((_) => next.future);

    harness.events.add(const LiveChanged());
    await $.tester.pump(const Duration(seconds: 1));
    await $.tester.pump();

    _expectCard('today', '2');
    expect(find.byType(CircularProgressIndicator), findsNothing);
    next.complete(CompletionHistory(slots: [_slot(11, 28, 9)]));
    await $.pumpAndSettle();
    _expectCard('today', '9');
    verify(() => harness.api.allCompletions(since: _since)).called(2);
  });

  patrolWidgetTest('a tapped day says its date and its number', ($) async {
    await _openAll($, _harness());
    expect(_day, findsNothing);

    await _tapDay($, heatWeeks - 1, 4);
    expect($.tester.widget<Text>(_day).data, 'Fri, Nov 27, 2026: 1 task completed');

    // A day to come is not there to be tapped.
    await _tapDay($, heatWeeks - 1, 6);
    expect($.tester.widget<Text>(_day).data, 'Fri, Nov 27, 2026: 1 task completed');

    await _tapDay($, heatWeeks - 2, 0);
    expect($.tester.widget<Text>(_day).data, 'Mon, Nov 16, 2026: 0 tasks completed');
  });

  patrolWidgetTest('nothing of them stays once the page is left', ($) async {
    final harness = _harness();
    await _openAll($, harness);
    await $.tester.pageBack();
    await $.pumpAndSettle();

    final next = Completer<CompletionHistory>();
    when(() => harness.api.allCompletions(since: any(named: 'since')))
        .thenAnswer((_) => next.future);
    await $(const Key('stats')).tap(settlePolicy: SettlePolicy.noSettle);
    await $.tester.pump(const Duration(seconds: 1));

    // The figures read before are not there to be shown while the new ones come.
    expect(find.byKey(const ValueKey('stat-today')), findsNothing);
    expect(find.byType(CircularProgressIndicator), findsOneWidget);
    next.complete(const CompletionHistory());
    await $.pumpAndSettle();
    _expectCard('today', '0');
  });

  patrolWidgetTest('it closes when the project is gone', ($) async {
    final harness = _harness(lastView: const ProjectView(_project));
    await _openProject($, harness);
    when(() => harness.api.projects(any()))
        .thenAnswer((_) async => [aProject('inbox', kind: ProjectKind.inbox)]);

    harness.events.add(const LiveChanged());
    await $.tester.pump(const Duration(seconds: 1));
    await $.pumpAndSettle();

    expect($(ProjectStatsPage), findsNothing);
    expect($(TodayPage), findsOneWidget);
  });

  test('the levels of the heat map are told apart in both themes', () {
    for (final theme in [nudoLightTheme, nudoDarkTheme]) {
      final luminances = [
        for (final color in heatColors(theme.colorScheme)) color.computeLuminance(),
      ];
      // Each level goes further from the empty day, with a contrast of at least 1.4 (WCAG)
      // with the one below.
      final dark = theme.brightness == Brightness.dark;
      for (var i = 1; i < luminances.length; i++) {
        final (below, above) = (luminances[i - 1], luminances[i]);
        final (low, high) = dark ? (below, above) : (above, below);
        expect((high + 0.05) / (low + 0.05), greaterThan(1.4), reason: '${theme.brightness} $i');
      }
    }
  });
}
