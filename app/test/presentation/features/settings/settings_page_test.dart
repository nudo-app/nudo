import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/app.dart';
import 'package:nudo/domain/app_settings.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/app_root.dart';
import 'package:nudo/presentation/features/settings/settings_page.dart';
import 'package:nudo/presentation/theme/app_theme.dart';
import 'package:nudo_api/nudo_api.dart';
import 'package:patrol_finders/patrol_finders.dart';

import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';

void main() {
  const gear = Key('settings');

  void system(PatrolTester $, Brightness brightness) {
    $.tester.platformDispatcher.platformBrightnessTestValue = brightness;
    addTearDown($.tester.platformDispatcher.clearPlatformBrightnessTestValue);
  }

  /// The theme that the widget [finder] is drawn with.
  ThemeData themeOf(PatrolTester $, Type finder) =>
      Theme.of($.tester.element(find.byType(finder).first));

  /// From Today, where the app opens, back to the home page and on to the settings.
  Future<void> openSettings(PatrolTester $) async {
    await $(BackButton).tap();
    await $(gear).tap();
    await $.pumpAndSettle();
  }

  for (final brightness in Brightness.values) {
    patrolWidgetTest('by default the theme is the system\'s, here ${brightness.name}', ($) async {
      system($, brightness);
      await AppHarness().pump($);
      await openSettings($);

      expect(themeOf($, SettingsPage).brightness, brightness);
    });
  }

  patrolWidgetTest('choosing a theme changes it at once and saves it', ($) async {
    system($, Brightness.dark);
    final harness = AppHarness();
    await harness.pump($);
    await openSettings($);

    await $(const Key('theme-light')).tap();
    await $.pumpAndSettle();

    expect(themeOf($, SettingsPage).colorScheme, nudoLightTheme.colorScheme);
    expect(harness.storage.looks, const AppSettings(theme: ThemeChoice.light));

    await $(const Key('theme-dark')).tap();
    await $.pumpAndSettle();

    expect(themeOf($, SettingsPage).colorScheme, nudoDarkTheme.colorScheme);
  });

  patrolWidgetTest('preferences that fail give the default, and a choice still applies', ($) async {
    system($, Brightness.dark);
    final harness = AppHarness();
    harness.storage.failLooksWith = Exception('broken');
    await harness.pump($);
    await openSettings($);

    expect(themeOf($, SettingsPage).brightness, Brightness.dark);

    await $(const Key('theme-light')).tap();
    await $.pumpAndSettle();

    expect(themeOf($, SettingsPage).brightness, Brightness.light);
  });

  patrolWidgetTest('the first frame already has the chosen theme', ($) async {
    system($, Brightness.light);
    final harness = AppHarness();
    harness.storage.looks = const AppSettings(theme: ThemeChoice.dark);
    final container = await startContainer(
      () => ProviderContainer.test(overrides: harness.providerOverrides),
    );

    await $.tester.pumpWidget(
      TranslationProvider(
        child: UncontrolledProviderScope(container: container, child: const NudoApp()),
      ),
    );

    expect(themeOf($, Scaffold).brightness, Brightness.dark);
    await $.pumpAndSettle();
  });

  for (final brightness in Brightness.values) {
    patrolWidgetTest('a stage takes its ${brightness.name} colour', ($) async {
      system($, brightness);
      final task = aTask(
        't1',
        project: 'inbox',
        title: 'Buy milk',
        stage: 'ready',
        due: const LocalDate(2026, 11, 28),
      );
      final harness = AppHarness(
        projects: [
          aProject('inbox', kind: ProjectKind.inbox).copyWith(
            stages: const [StageDef(id: 'ready', color: '#aabbcc', colorLight: '#112233')],
          ),
        ],
        tasks: [task],
      );
      await harness.pump($);

      final mark = $.tester.widget<Text>(find.text('ready'));

      expect(
        mark.style?.color,
        brightness == Brightness.light ? const Color(0xFF112233) : const Color(0xFFAABBCC),
      );
    });
  }
}
