import 'dart:convert';
import 'dart:io';

import 'package:flutter_test/flutter_test.dart';
import 'package:nudo/domain/app_news.dart';
import 'package:nudo/domain/providers/app_news_provider.dart';
import 'package:nudo/i18n/strings.g.dart';

import '../support/fakes.dart';

/// Out of order on purpose, with a release without notes and one not yet out.
const _releases = [
  AppRelease('1.9.0', ['v1_9_0.a']),
  AppRelease('2.0.0', ['v2_0_0.a']),
  AppRelease('1.10.0', ['v1_10_0.a', 'v1_10_0.b']),
  AppRelease('1.9.5', []),
  AppRelease('1.8.0', ['v1_8_0.a']),
];

List<String> _versions(List<AppRelease> releases) => [for (final r in releases) r.version];

/// The `language: key` of each note of [releases] without a text in [texts].
List<String> _missingTexts(List<AppRelease> releases, Map<String, Map<String, dynamic>> texts) => [
  for (final MapEntry(key: language, value: json) in texts.entries)
    for (final release in releases)
      for (final note in release.notes)
        if (note
                .split('.')
                .fold<Object?>(
                  json,
                  (node, part) => node is Map<String, dynamic> ? node[part] : null,
                )
            case final text when text is! String || text.isEmpty)
          '$language: $note',
];

void main() {
  group('the releases to tell', () {
    test('after skipping several versions are all of them, newest first by number', () {
      expect(_versions(releasesUpTo(_releases, '1.10.0', after: '1.7.3')), [
        '1.10.0',
        '1.9.0',
        '1.8.0',
      ]);
    });

    test('are those after the last one seen, ignoring the build numbers', () {
      expect(_versions(releasesUpTo(_releases, '1.10.0+7', after: '1.9.0+99')), ['1.10.0']);
    });

    test('are none between two versions without notes', () {
      expect(releasesUpTo(_releases, '1.9.5', after: '1.9.0'), isEmpty);
    });

    test('are all up to this version to read them again', () {
      expect(_versions(releasesUpTo(_releases, '1.9.0')), ['1.9.0', '1.8.0']);
    });

    test('are none with a version that cannot be read', () {
      expect(releasesUpTo(_releases, '1.10.0', after: 'next'), isEmpty);
      expect(releasesUpTo(_releases, 'next'), isEmpty);
    });
  });

  group('the news at start', () {
    late FakeStorage storage;

    setUp(() => storage = FakeStorage());

    NewsAtStart news({bool opensByItself = true, String current = '1.10.0'}) => NewsAtStart(
      AppNews(releases: _releases, current: current, opensByItself: opensByItself),
      storage,
    );

    test('on a first run tell nothing and remember this version', () async {
      expect(await news().take(), isEmpty);
      expect(storage.newsSeen, '1.10.0');
    });

    test('take a saved value that cannot be read as a first run', () async {
      storage.newsSeen = 'yesterday';

      expect(await news().take(), isEmpty);
      expect(storage.newsSeen, '1.10.0');
    });

    test('remember the version once they have been seen, and are told once', () async {
      storage.newsSeen = '1.8.0';
      final atStart = news();

      expect(_versions(await atStart.take()), ['1.10.0', '1.9.0']);
      expect(storage.newsSeen, '1.8.0');
      expect(await atStart.take(), isEmpty);

      await atStart.seen();
      expect(storage.newsSeen, '1.10.0');
    });

    test('without notes in between remember this version right away', () async {
      storage.newsSeen = '1.9.0';

      expect(await news(current: '1.9.5').take(), isEmpty);
      expect(storage.newsSeen, '1.9.5');
    });

    test('tell nothing to an older app, which keeps the newer version', () async {
      storage.newsSeen = '1.10.0';

      expect(await news(current: '1.9.0').take(), isEmpty);
      expect(storage.newsSeen, '1.10.0');
    });

    test('do not open by themselves in a debug build', () async {
      storage.newsSeen = '1.8.0';

      expect(await news(opensByItself: false).take(), isEmpty);
      expect(storage.newsSeen, '1.8.0');
    });

    test('tell nothing while the preferences fail', () async {
      storage.newsDelay = Future<void>.error(StateError('no preferences'))..ignore();

      expect(await news().take(), isEmpty);
      expect(storage.newsSeen, isNull);
    });
  });

  group('the texts of the news', () {
    Map<String, Map<String, dynamic>> texts() => {
      for (final locale in AppLocale.values)
        locale.languageCode: jsonDecode(
          File('assets/i18n/news_${locale.languageCode}.i18n.json').readAsStringSync(),
        ) as Map<String, dynamic>,
    };

    test('are there in every language for every release of the table', () {
      expect(texts().keys, containsAll(['en', 'es']));
      expect(_missingTexts(appReleases, texts()), isEmpty);
      // And every version can be read.
      expect(releasesUpTo(appReleases, '999999999.0.0'), hasLength(appReleases.length));
    });

    test('are reported when a language lacks one', () {
      const releases = [
        AppRelease('1.1.0', ['v1_1_0.search']),
      ];

      expect(
        _missingTexts(releases, {
          'en': {
            'v1_1_0': {'search': 'Search your tasks'},
          },
          'es': {},
        }),
        ['es: v1_1_0.search'],
      );
    });
  });
}
