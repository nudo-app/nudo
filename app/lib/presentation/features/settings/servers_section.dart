import 'dart:async';

import 'package:auto_route/auto_route.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/pairing.dart';
import 'package:nudo/domain/providers/app_startup_provider.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/settings/section_title.dart';
import 'package:nudo/presentation/features/settings/unsaved_drafts.dart';
import 'package:nudo/presentation/navigation/app_router.dart';
import 'package:nudo/presentation/widgets/saved_server_tile.dart';

/// The servers this device is paired with, once there are several: a tap goes to another.
/// The last row pairs with one more. Both ask first if something written would be lost.
class ServersSection extends ConsumerWidget {
  const ServersSection({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final session = ref.watch(appStartupProvider).value;
    final active = session?.pairing;
    // Only while the page leaves, after unpairing.
    if (session == null || active == null) return const SizedBox.shrink();
    final t = context.t.settings;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        // With one server there is nothing to choose: the section above tells which.
        if (session.saved.length > 1) ...[
          SectionTitle(t.servers),
          for (final pairing in session.saved)
            SavedServerTile(
              pairing: pairing,
              active: pairing == active,
              onTap: pairing == active ? null : () => unawaited(_switch(context, ref, pairing)),
            ),
        ],
        ListTile(
          key: const Key('add-server'),
          leading: const Icon(Icons.add),
          title: Text(t.addServer),
          onTap: () => unawaited(_add(context, ref)),
        ),
      ],
    );
  }

  Future<void> _switch(BuildContext context, WidgetRef ref, Pairing pairing) async {
    final startup = ref.read(appStartupProvider.notifier);
    if (startup.unpairing || !await _confirmed(context, ref) || !context.mounted) return;
    await switchServer(context, startup, pairing);
  }

  Future<void> _add(BuildContext context, WidgetRef ref) async {
    if (ref.read(appStartupProvider.notifier).unpairing) return;
    // Asked before: once the other server is paired the app starts again.
    if (!await _confirmed(context, ref) || !context.mounted) return;
    await context.router.push(PairRoute());
  }

  Future<bool> _confirmed(BuildContext context, WidgetRef ref) async {
    if (!hasUnsavedDrafts(ref)) return true;
    final answer = await showDialog<bool>(
      context: context,
      builder: (context) {
        final t = context.t.settings;
        return AlertDialog(
          title: Text(t.switchTitle),
          content: Text(t.unpairDrafts),
          actions: [
            TextButton(onPressed: () => Navigator.pop(context, false), child: Text(t.cancel)),
            TextButton(
              key: const Key('confirm-switch'),
              onPressed: () => Navigator.pop(context, true),
              child: Text(t.switchConfirm),
            ),
          ],
        );
      },
    );
    return answer ?? false;
  }
}
