import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/navigation/app_router.dart';

/// Root widget: the theme, the language and the router, which is a provider.
/// It must sit under a [TranslationProvider].
class NudoApp extends ConsumerWidget {
  const NudoApp({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final router = ref.watch(appRouterProvider);
    return MaterialApp.router(
      title: 'nudo',
      theme: ThemeData(colorScheme: ColorScheme.fromSeed(seedColor: Colors.indigo)),
      locale: TranslationProvider.of(context).flutterLocale,
      supportedLocales: AppLocaleUtils.supportedLocales,
      localizationsDelegates: GlobalMaterialLocalizations.delegates,
      routerConfig: router.config(),
    );
  }
}
