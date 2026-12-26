import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/app_version.dart';
import 'package:nudo/domain/providers/app_startup_provider.dart';
import 'package:nudo/domain/providers/me_provider.dart';
import 'package:nudo/domain/providers/server_health_provider.dart';
import 'package:nudo/domain/server_fit.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/settings/section_title.dart';
import 'package:nudo/presentation/widgets/server_notice.dart';
import 'package:nudo_api/nudo_api.dart';

/// The server this device is paired with, and whether its version and the app's fit.
class ServerSection extends ConsumerWidget {
  const ServerSection({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final pairing = ref.watch(appStartupProvider).value?.pairing;
    // Only while the page leaves, after unpairing.
    if (pairing == null) return const SizedBox.shrink();
    final t = context.t.settings;
    // `null` for a server without users, and while it is not known.
    final account = ref.watch(meProvider).value?.name;
    final health = ref.watch(serverHealthProvider);
    final server = health.value;
    final serverVersion = health.hasError
        ? t.unreachable
        : server == null
        ? t.checking
        : t.version(version: server.version, level: server.apiVersion);
    final fit = server == null ? null : ServerFit.of(server.apiVersion);
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        SectionTitle(t.server),
        const ServerTooOldNotice(),
        if (fit == ServerFit.missingFeatures)
          Padding(
            key: const Key('server-missing-features'),
            padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 4),
            child: Text(t.featuresMissing),
          ),
        _Fact(key: const Key('server-address'), label: t.address, value: pairing.server),
        _Fact(key: const Key('device-name'), label: t.device, value: pairing.device),
        if (account != null)
          _Fact(key: const Key('account-name'), label: t.account, value: account),
        _Fact(
          key: const Key('app-version'),
          label: t.appVersion,
          value: t.version(version: appVersion, level: apiVersionLatest),
        ),
        _Fact(key: const Key('server-version'), label: t.serverVersion, value: serverVersion),
      ],
    );
  }
}

class _Fact extends StatelessWidget {
  const _Fact({super.key, required this.label, required this.value});

  final String label;
  final String value;

  @override
  Widget build(BuildContext context) =>
      ListTile(dense: true, title: Text(label), subtitle: Text(value));
}
