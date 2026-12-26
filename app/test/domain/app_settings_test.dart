import 'package:flutter_test/flutter_test.dart';
import 'package:nudo/domain/app_settings.dart';

void main() {
  test('the theme is the system\'s until another is chosen', () {
    expect(AppSettings.decode(null).theme, ThemeChoice.system);
  });

  test('it reads back what it stores', () {
    for (final theme in ThemeChoice.values) {
      final settings = AppSettings(theme: theme);
      expect(AppSettings.decode(settings.encode()), settings);
    }
  });

  test('what is not ours gives the default', () {
    for (final raw in ['not json', '[]', '{}', '{"theme":"sepia"}', '{"theme":3}']) {
      expect(AppSettings.decode(raw), const AppSettings(), reason: raw);
    }
  });

  test('it reads back the language, the density and the name', () {
    for (final language in AppLanguage.values) {
      for (final density in AppDensity.values) {
        final settings = AppSettings(language: language, density: density, commentName: 'Ana');
        expect(AppSettings.decode(settings.encode()), settings);
      }
    }
  });

  test('a value that is not known does not lose the other settings', () {
    final settings = AppSettings.decode(
      '{"theme":"dark","language":"fr","density":[],"comment_name":"Ana"}',
    );
    expect(settings, const AppSettings(theme: ThemeChoice.dark, commentName: 'Ana'));
    expect(
      AppSettings.decode('{"language":"es","density":"compact","comment_name":7}'),
      const AppSettings(language: AppLanguage.es, density: AppDensity.compact),
    );
  });

  test('the name is one the server takes as an author', () {
    expect(cleanCommentName('  Ana\tR\u202euiz\n '), 'AnaRuiz');
    expect(cleanCommentName('   '), '');
    // The direction marks of right-to-left text stay, as the server takes them.
    expect(cleanCommentName('a\u061cb\u200ec\u200fd'), 'a\u061cb\u200ec\u200fd');
    // Code points, as the server counts: an emoji is not cut in two.
    expect(cleanCommentName('🙂' * 101), '🙂' * 100);
    expect(cleanCommentName('${'a' * 99} b'), 'a' * 99);
    expect(AppSettings.decode('{"comment_name":" ${'a' * 200} "}').commentName, 'a' * 100);
  });
}
