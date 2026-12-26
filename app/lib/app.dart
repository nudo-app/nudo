import 'dart:async';

import 'package:auto_route/auto_route.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/app_settings.dart';
import 'package:nudo/domain/providers/app_settings_provider.dart';
import 'package:nudo/domain/providers/app_startup_provider.dart';
import 'package:nudo/domain/providers/live_sync.dart';
import 'package:nudo/domain/providers/me_provider.dart';
import 'package:nudo/domain/providers/members_provider.dart';
import 'package:nudo/domain/providers/server_health_provider.dart';
import 'package:nudo/domain/providers/today_provider.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/l10n/app_language.dart';
import 'package:nudo/presentation/navigation/app_router.dart';
import 'package:nudo/presentation/theme/app_theme.dart';

/// Root widget: the theme, the language and the router, which is a provider.
/// It must sit under a [TranslationProvider].
///
/// The app starts by reading the stored pairing (the first screen is blank for that moment):
/// it opens the last list shown (Today by default) over the home page when there is a pairing and the pairing page when there is none. Then
/// the session leads: pairing enters the home page, and losing the session goes back to
/// pairing with the reason.
class NudoApp extends ConsumerStatefulWidget {
  const NudoApp({super.key});

  @override
  ConsumerState<NudoApp> createState() => _NudoAppState();
}

class _NudoAppState extends ConsumerState<NudoApp> {
  late final AppLifecycleListener _lifecycle;

  @override
  void initState() {
    super.initState();
    // The live stream is closed in the background and resumed on return, which reloads only
    // if something changed. Today may have changed meanwhile, as a timer does not run
    // suspended.
    _lifecycle = AppLifecycleListener(
      onPause: () => ref.read(liveActiveProvider.notifier).set(false),
      onResume: () {
        ref.invalidate(todayProvider);
        ref.read(liveActiveProvider.notifier).set(true);
      },
    );
  }

  @override
  void dispose() {
    _lifecycle.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final router = ref.watch(appRouterProvider);
    final locale = TranslationProvider.of(context).flutterLocale;
    final settings = ref.watch(appSettingsControllerProvider).value ?? const AppSettings();
    final themeMode = switch (settings.theme) {
      ThemeChoice.system => ThemeMode.system,
      ThemeChoice.light => ThemeMode.light,
      ThemeChoice.dark => ThemeMode.dark,
    };
    final light = withDensity(nudoLightTheme, settings.density);
    final dark = withDensity(nudoDarkTheme, settings.density);
    // The one stored is applied at startup; this follows the changes made in the settings.
    ref.listen(appSettingsControllerProvider.select((s) => s.value?.language), (_, language) {
      if (language != null) unawaited(applyLanguage(language));
    });
    // Keeps the live stream following: it reloads the snapshot when the server changes.
    ref.listen(connectionStateProvider, (_, _) {});
    // Asks the server its version at startup and on reconnecting. What depends on its level
    // is asked again when it changes.
    ref.listen(serverHealthProvider, (previous, next) {
      final before = previous?.value?.apiVersion;
      final now = next.value?.apiVersion;
      if (before == null || now == null || before == now) return;
      ref.invalidate(meProvider);
      ref.invalidate(invitationsProvider);
    });

    ref.listen(appStartupProvider, (previous, next) {
      final before = previous?.value;
      final now = next.value;
      if (before == null || now == null) return;
      if (before.pairing == null && now.pairing != null) {
        router.replaceAll(_signedIn);
      } else if (before.pairing != null && now.pairing == null) {
        router.replaceAll([PairRoute(reason: now.loss)]);
      }
    });

    final session = ref.watch(appStartupProvider).value;
    if (session == null) {
      return MaterialApp(
        title: 'nudo',
        theme: light,
        darkTheme: dark,
        themeMode: themeMode,
        home: const Scaffold(),
      );
    }
    return MaterialApp.router(
      title: 'nudo',
      theme: light,
      darkTheme: dark,
      themeMode: themeMode,
      locale: locale,
      supportedLocales: AppLocaleUtils.supportedLocales,
      localizationsDelegates: GlobalMaterialLocalizations.delegates,
      routerConfig: router.config(
        // Built once, with the first session: later changes go through the listener above.
        deepLinkBuilder: (_) => session.pairing == null
            ? DeepLink([PairRoute()])
            : DeepLink([const HomeRoute(), routeFor(session.lastView)]),
      ),
    );
  }
}

/// The stack of a signed-in app: Today on top of the list of lists.
const List<PageRouteInfo> _signedIn = [HomeRoute(), TodayRoute()];
