import 'dart:async';

import 'package:auto_route/auto_route.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nudo/domain/providers/app_startup_provider.dart';
import 'package:nudo/domain/pairing.dart';
import 'package:nudo/app.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:nudo/domain/app_news.dart';
import 'package:nudo/domain/app_settings.dart';
import 'package:nudo/domain/providers/app_news_provider.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/news/news_sheet.dart';
import 'package:nudo/presentation/features/pairing/pair_page.dart';
import 'package:nudo/presentation/features/tasks/today_page.dart';
import 'package:nudo/presentation/navigation/app_router.dart';
import 'package:patrol_finders/patrol_finders.dart';

import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';

/// The notes are keys without a text, which show themselves, and one of the real ones.
const _releases = [
  AppRelease('1.3.0', ['newest']),
  AppRelease('1.2.0', ['title']),
  AppRelease('1.1.0', ['seen-already']),
];

AppHarness _app({String? seen, List<AppRelease> releases = _releases}) => AppHarness(
  overrides: [
    appNewsProvider.overrideWithValue(
      AppNews(releases: releases, current: '1.3.0', opensByItself: true),
    ),
  ],
)..storage.newsSeen = seen;

void main() {
  setUp(() async {
    // Loaded here: a test's fake clock never finishes loading a language.
    await AppLocale.es.build();
    await LocaleSettings.setLocale(AppLocale.en);
  });

  patrolWidgetTest('after an update a sheet over the list tells every skipped version, '
      'and closing it remembers this one', ($) async {
    final app = _app(seen: '1.1.0');

    await app.pump($);

    expect($(NewsSheet), findsOneWidget);
    expect($(TodayPage), findsOneWidget);
    expect($(const Key('news-newest')), findsOneWidget);
    expect($(const Key('news-title')), findsOneWidget);
    expect($(const Key('news-seen-already')), findsNothing);
    expect(app.storage.newsSeen, '1.1.0');

    await $.tester.tapAt(const Offset(10, 10));
    await $.pumpAndSettle();

    expect($(NewsSheet), findsNothing);
    expect(app.storage.newsSeen, '1.3.0');
  });

  patrolWidgetTest('the sheet is in the language of the app', ($) async {
    final app = _app(seen: '1.1.0')..storage.looks = const AppSettings(language: AppLanguage.es);

    await app.pump($);

    // Its heading, and the note whose key is that of the heading.
    expect($('Novedades'), findsNWidgets(2));
  });

  patrolWidgetTest('a first run opens nothing', ($) async {
    final app = _app();

    await app.pump($);

    expect($(NewsSheet), findsNothing);
    expect(app.storage.newsSeen, '1.3.0');
  });

  patrolWidgetTest('the sheet does not open over the pairing page', ($) async {
    final app = _app(seen: '1.1.0')..storage.pairing = null;

    await app.pump($);

    expect($(PairPage), findsOneWidget);
    expect($(NewsSheet), findsNothing);
    expect(app.storage.newsSeen, '1.1.0');
  });

  patrolWidgetTest('a session lost with the sheet open leaves the news unseen', ($) async {
    final app = _app(seen: '1.1.0');
    await app.pump($);
    expect($(NewsSheet), findsOneWidget);

    final container = ProviderScope.containerOf($.tester.element(find.byType(NudoApp)));
    await container
        .read(appStartupProvider.notifier)
        .lose(SessionLoss.revoked, token: aPairing.token);
    await $.pumpAndSettle();

    expect($(PairPage), findsOneWidget);
    expect($(NewsSheet), findsNothing);
    expect(app.storage.newsSeen, '1.1.0');
  });

  patrolWidgetTest('coming back from the background does not open it again', ($) async {
    await _app(seen: '1.1.0').pump($);
    await $.tester.tapAt(const Offset(10, 10));
    await $.pumpAndSettle();

    for (final state in [
      AppLifecycleState.inactive,
      AppLifecycleState.hidden,
      AppLifecycleState.paused,
      AppLifecycleState.hidden,
      AppLifecycleState.inactive,
      AppLifecycleState.resumed,
    ]) {
      $.tester.binding.handleAppLifecycleStateChanged(state);
    }
    await $.pumpAndSettle();

    expect($(NewsSheet), findsNothing);
  });

  patrolWidgetTest('it does not cover a page opened meanwhile', ($) async {
    final read = Completer<void>();
    final app = _app(seen: '1.1.0')..storage.newsDelay = read.future;
    await app.pump($);

    unawaited($.tester.element($(TodayPage)).router.push(const SettingsRoute()));
    await $.pumpAndSettle();
    read.complete();
    await $.pumpAndSettle();

    expect($(NewsSheet), findsNothing);
    expect(app.storage.newsSeen, '1.1.0');
  });

  patrolWidgetTest('the settings read the news again', ($) async {
    await _app(seen: '1.3.0').pump($);
    unawaited($.tester.element($(TodayPage)).router.push(const SettingsRoute()));
    await $.pumpAndSettle();

    await $(const Key('whats-new')).scrollTo().tap();

    expect($(const Key('news-newest')), findsOneWidget);
    expect($(const Key('news-seen-already')), findsOneWidget);
  });

  patrolWidgetTest('the settings have no row for the news while there are none', ($) async {
    await _app(releases: const []).pump($);
    unawaited($.tester.element($(TodayPage)).router.push(const SettingsRoute()));
    await $.pumpAndSettle();

    expect($(const Key('whats-new')), findsNothing);
  });
}
