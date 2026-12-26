import 'package:nudo/domain/app_settings.dart';
import 'package:nudo/i18n/strings.g.dart';

/// Puts the app in [language]. With [AppLanguage.system] it follows the system's from then
/// on, also when that one changes while the app is open.
Future<void> applyLanguage(AppLanguage language) => switch (language) {
  AppLanguage.system => LocaleSettings.useDeviceLocale(),
  AppLanguage.en => LocaleSettings.setLocale(AppLocale.en),
  AppLanguage.es => LocaleSettings.setLocale(AppLocale.es),
};
