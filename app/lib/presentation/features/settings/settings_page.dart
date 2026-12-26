import 'dart:async';

import 'package:auto_route/auto_route.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/app_settings.dart';
import 'package:nudo/domain/providers/app_settings_provider.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/settings/section_title.dart';
import 'package:nudo/presentation/features/settings/server_section.dart';
import 'package:nudo/presentation/features/settings/unpair_section.dart';

/// The settings of this device: its theme, the server it is paired with and unpairing.
@RoutePage()
class SettingsPage extends ConsumerWidget {
  const SettingsPage({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final t = context.t.settings;
    return Scaffold(
      appBar: AppBar(title: Text(t.title)),
      body: SafeArea(
        child: ListView(children: const [_ThemeSection(), ServerSection(), UnpairSection()]),
      ),
    );
  }
}

class _ThemeSection extends ConsumerWidget {
  const _ThemeSection();

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final t = context.t.settings;
    final settings = ref.watch(appSettingsControllerProvider).value ?? const AppSettings();
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        SectionTitle(t.theme),
        RadioGroup<ThemeChoice>(
          groupValue: settings.theme,
          onChanged: (choice) {
            if (choice == null) return;
            unawaited(ref.read(appSettingsControllerProvider.notifier).setTheme(choice));
          },
          child: Column(
            children: [
              for (final choice in ThemeChoice.values)
                RadioListTile<ThemeChoice>(
                  key: Key('theme-${choice.name}'),
                  value: choice,
                  title: Text(switch (choice) {
                    ThemeChoice.system => t.themeSystem,
                    ThemeChoice.light => t.themeLight,
                    ThemeChoice.dark => t.themeDark,
                  }),
                ),
            ],
          ),
        ),
      ],
    );
  }
}
