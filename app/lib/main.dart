import 'package:flutter/widgets.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:intl/date_symbol_data_local.dart';
import 'package:nudo/app.dart';
import 'package:nudo/domain/providers/app_settings_provider.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/l10n/app_language.dart';

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();
  await initializeDateFormatting();
  final container = await startContainer();
  runApp(
    TranslationProvider(
      child: UncontrolledProviderScope(container: container, child: const NudoApp()),
    ),
  );
}

/// The providers of the app with its settings already read, so that the first frame has the
/// chosen theme and language.
Future<ProviderContainer> startContainer([
  ProviderContainer Function() create = ProviderContainer.new,
]) async {
  final container = create();
  final settings = await container.read(appSettingsControllerProvider.future);
  await applyLanguage(settings.language);
  return container;
}
