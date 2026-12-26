import 'dart:async';

import 'package:auto_route/auto_route.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/app_settings.dart';
import 'package:nudo/domain/providers/app_news_provider.dart';
import 'package:nudo/domain/providers/app_settings_provider.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/news/news_sheet.dart';
import 'package:nudo/presentation/features/settings/choice_section.dart';
import 'package:nudo/presentation/features/settings/comment_name_section.dart';
import 'package:nudo/presentation/features/settings/server_section.dart';
import 'package:nudo/presentation/features/settings/servers_section.dart';
import 'package:nudo/presentation/features/settings/unpair_section.dart';

/// The settings of this device: how it looks, how it signs, the server it is on, the others
/// it is paired with and unpairing.
@RoutePage()
class SettingsPage extends ConsumerWidget {
  const SettingsPage({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final t = context.t.settings;
    return Scaffold(
      appBar: AppBar(title: Text(t.title)),
      // All of them built at once: the server is asked as the page opens, wherever its
      // section is.
      body: const SafeArea(
        child: SingleChildScrollView(
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              _ThemeSection(),
              _LanguageSection(),
              _DensitySection(),
              CommentNameSection(),
              _NewsRow(),
              ServerSection(),
              ServersSection(),
              UnpairSection(),
            ],
          ),
        ),
      ),
    );
  }
}

/// Reads the news of the app again. Hidden while there are none to read.
class _NewsRow extends ConsumerWidget {
  const _NewsRow();

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final releases = ref.watch(appNewsProvider).all;
    if (releases.isEmpty) return const SizedBox.shrink();
    return ListTile(
      key: const Key('whats-new'),
      leading: const Icon(Icons.new_releases_outlined),
      title: Text(context.t.news.title),
      onTap: () => unawaited(showNewsSheet(context, releases)),
    );
  }
}

class _ThemeSection extends ConsumerWidget {
  const _ThemeSection();

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final t = context.t.settings;
    return ChoiceSection<ThemeChoice>(
      title: t.theme,
      values: ThemeChoice.values,
      selected: _settings(ref).theme,
      keyPrefix: 'theme', // i18n-ignore: part of a widget key
      label: (choice) => switch (choice) {
        ThemeChoice.system => t.themeSystem,
        ThemeChoice.light => t.themeLight,
        ThemeChoice.dark => t.themeDark,
      },
      onSelected: ref.read(appSettingsControllerProvider.notifier).setTheme,
    );
  }
}

class _LanguageSection extends ConsumerWidget {
  const _LanguageSection();

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final t = context.t.settings;
    return ChoiceSection<AppLanguage>(
      title: t.language,
      values: AppLanguage.values,
      selected: _settings(ref).language,
      keyPrefix: 'language', // i18n-ignore: part of a widget key
      // Each language is named in itself, whatever the app is in.
      label: (language) => switch (language) {
        AppLanguage.system => t.languageSystem,
        AppLanguage.en => 'English', // i18n-ignore: the name of a language
        AppLanguage.es => 'Español', // i18n-ignore: the name of a language
      },
      onSelected: ref.read(appSettingsControllerProvider.notifier).setLanguage,
    );
  }
}

class _DensitySection extends ConsumerWidget {
  const _DensitySection();

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final t = context.t.settings;
    return ChoiceSection<AppDensity>(
      title: t.density,
      values: AppDensity.values,
      selected: _settings(ref).density,
      keyPrefix: 'density', // i18n-ignore: part of a widget key
      label: (density) => switch (density) {
        AppDensity.comfortable => t.densityComfortable,
        AppDensity.compact => t.densityCompact,
      },
      onSelected: ref.read(appSettingsControllerProvider.notifier).setDensity,
    );
  }
}

AppSettings _settings(WidgetRef ref) =>
    ref.watch(appSettingsControllerProvider).value ?? const AppSettings();
