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
}
