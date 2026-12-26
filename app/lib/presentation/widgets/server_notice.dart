import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/providers/server_health_provider.dart';
import 'package:nudo/domain/server_fit.dart';
import 'package:nudo/i18n/strings.g.dart';

/// Says that nudod has to be updated, when its level is below the one the app needs; nothing
/// otherwise.
class ServerTooOldNotice extends ConsumerWidget {
  const ServerTooOldNotice({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final level = ref.watch(serverHealthProvider).value?.apiVersion;
    if (level == null || ServerFit.of(level) != ServerFit.tooOld) return const SizedBox.shrink();
    final scheme = Theme.of(context).colorScheme;
    return Container(
      key: const Key('server-too-old'),
      width: double.infinity,
      color: scheme.errorContainer,
      padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 8),
      child: Text(
        context.t.settings.serverTooOld,
        style: TextStyle(color: scheme.onErrorContainer),
        textAlign: TextAlign.center,
      ),
    );
  }
}
