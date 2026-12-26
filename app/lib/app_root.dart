import 'dart:async';

import 'package:flutter/widgets.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:nudo/app.dart';
import 'package:nudo/domain/providers/app_restart.dart';
import 'package:nudo/domain/providers/app_settings_provider.dart';
import 'package:nudo/domain/providers/app_startup_provider.dart';
import 'package:nudo/presentation/l10n/app_language.dart';

/// The app over its providers, which it can throw away: when asked to start again (see
/// [AppRestart]) it builds new ones and a new [NudoApp] over them, so that no data, filter,
/// draft or screen of the server left behind survives.
class AppRoot extends StatefulWidget {
  const AppRoot({super.key, this.container, this.newContainer = ProviderContainer.new});

  /// The providers of the first run, if they are built already.
  final ProviderContainer? container;

  /// Builds the providers of a run.
  final ProviderContainer Function() newContainer;

  @override
  State<AppRoot> createState() => _AppRootState();
}

class _AppRootState extends State<AppRoot> {
  late ProviderContainer _container;
  var _run = 0;

  @override
  void initState() {
    super.initState();
    _take(widget.container ?? widget.newContainer());
  }

  void _take(ProviderContainer container) {
    _container = container;
    container.listen(appRestartProvider, (_, _) => unawaited(_restart()));
  }

  Future<void> _restart() async {
    // Read before showing them, as at startup: no blank frame in another theme.
    final next = await startContainer(widget.newContainer);
    await next.read(appStartupProvider.future);
    if (!mounted) return next.dispose();
    final old = _container;
    setState(() {
      _run++;
      _take(next);
    });
    // Once its widgets are gone.
    WidgetsBinding.instance.addPostFrameCallback((_) => old.dispose());
  }

  @override
  void dispose() {
    _container.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) =>
      UncontrolledProviderScope(key: ValueKey(_run), container: _container, child: const NudoApp());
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
