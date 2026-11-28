import 'package:flutter/widgets.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:intl/date_symbol_data_local.dart';
import 'package:nudo/app.dart';
import 'package:nudo/i18n/strings.g.dart';

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();
  // The language is the system's: there is no setting in the app.
  await LocaleSettings.useDeviceLocale();
  await initializeDateFormatting();
  runApp(TranslationProvider(child: const ProviderScope(child: NudoApp())));
}
