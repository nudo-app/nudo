import 'package:flutter/widgets.dart';
import 'package:intl/date_symbol_data_local.dart';
import 'package:nudo/app_root.dart';
import 'package:nudo/i18n/strings.g.dart';

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();
  await initializeDateFormatting();
  final container = await startContainer();
  runApp(TranslationProvider(child: AppRoot(container: container)));
}
