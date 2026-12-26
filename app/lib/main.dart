import 'package:flutter/widgets.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:intl/date_symbol_data_local.dart';
import 'package:nudo/app.dart';
import 'package:nudo/domain/providers/app_settings_provider.dart';
import 'package:nudo/i18n/strings.g.dart';

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();
  // The language is the system's: there is no setting in the app.
  await LocaleSettings.useDeviceLocale();
  await initializeDateFormatting();
  final container = await startContainer();
  runApp(
    TranslationProvider(
      child: UncontrolledProviderScope(container: container, child: const NudoApp()),
    ),
  );
}

/// The providers of the app with its settings already read, so that the first frame has the
/// chosen theme.
Future<ProviderContainer> startContainer([
  ProviderContainer Function() create = ProviderContainer.new,
]) async {
  final container = create();
  await container.read(appSettingsControllerProvider.future);
  return container;
}
