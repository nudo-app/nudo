import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/pairing.dart';
import 'package:nudo/domain/providers/app_startup_provider.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/l10n/error_message.dart';

/// A server this device is paired with: its address and the name of the device there.
class SavedServerTile extends StatelessWidget {
  const SavedServerTile({super.key, required this.pairing, this.active = false, this.onTap});

  final Pairing pairing;

  /// Whether the app is on it.
  final bool active;
  final VoidCallback? onTap;

  @override
  Widget build(BuildContext context) => ListTile(
    key: Key('saved-${pairing.server}'),
    dense: true,
    selected: active,
    leading: Icon(active ? Icons.check : Icons.dns_outlined),
    title: Text(pairing.server),
    subtitle: Text(pairing.device),
    onTap: onTap,
  );
}

/// Goes to the server of [pairing], and says why if it cannot be remembered.
Future<void> switchServer(BuildContext context, AppStartup startup, Pairing pairing) async {
  final messenger = ScaffoldMessenger.of(context);
  final t = context.t;
  try {
    await startup.switchTo(pairing);
  } on Object catch (error) {
    messenger
      ..hideCurrentSnackBar()
      ..showSnackBar(SnackBar(content: Text(errorMessage(t, error))));
  }
}
