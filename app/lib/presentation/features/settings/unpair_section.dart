import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/providers/app_startup_provider.dart';
import 'package:nudo/domain/providers/nudo_client_provider.dart';
import 'package:nudo/domain/revoke_this_device.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/tasks/detail/comment_drafts.dart';
import 'package:nudo/presentation/features/tasks/detail/notes_drafts.dart';
import 'package:nudo/presentation/features/tasks/detail/title_drafts.dart';
import 'package:nudo/presentation/l10n/error_message.dart';

/// Unpairs this device: it asks first, and ends the session on the server. If that fails it
/// offers to unpair only here.
class UnpairSection extends ConsumerStatefulWidget {
  const UnpairSection({super.key});

  @override
  ConsumerState<UnpairSection> createState() => _UnpairSectionState();
}

class _UnpairSectionState extends ConsumerState<UnpairSection> {
  var _busy = false;

  Future<void> _unpair() async {
    final t = context.t.settings;
    final unsaved =
        ref.read(notesDraftsProvider).isNotEmpty ||
        ref.read(titleDraftsProvider).isNotEmpty ||
        ref.read(commentDraftsProvider).isNotEmpty;
    final confirmed = await _ask(
      title: t.unpairTitle,
      text: [t.unpairBody, if (unsaved) t.unpairDrafts].join('\n\n'),
      action: t.unpairConfirm,
    );
    if (!confirmed || !mounted) return;

    // Both outlive the page, which leaves as soon as the pairing does.
    final startup = ref.read(appStartupProvider.notifier);
    final api = ref.read(nudoClientProvider).api;
    setState(() => _busy = true);
    try {
      await startup.unpair(revoke: () => revokeThisDevice(api));
    } on Object catch (error) {
      if (!mounted) return;
      setState(() => _busy = false);
      final reason = error is NoCurrentDevice ? t.noCurrentDevice : errorMessage(context.t, error);
      final here = await _ask(
        title: t.revokeFailed,
        text: '$reason\n\n${t.revokeFailedHint}',
        action: t.unpairHere,
      );
      if (here) await startup.unpair();
    }
  }

  Future<bool> _ask({required String title, required String text, required String action}) async {
    final answer = await showDialog<bool>(
      context: context,
      builder: (context) => AlertDialog(
        title: Text(title),
        content: SingleChildScrollView(child: Text(text)),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(context, false),
            child: Text(context.t.settings.cancel),
          ),
          TextButton(
            key: const Key('confirm-unpair'),
            onPressed: () => Navigator.pop(context, true),
            child: Text(action),
          ),
        ],
      ),
    );
    return answer ?? false;
  }

  @override
  Widget build(BuildContext context) {
    final color = Theme.of(context).colorScheme.error;
    return ListTile(
      key: const Key('unpair'),
      enabled: !_busy,
      leading: _busy
          ? const SizedBox.square(dimension: 24, child: CircularProgressIndicator())
          : Icon(Icons.link_off, color: color),
      title: Text(context.t.settings.unpair, style: TextStyle(color: color)),
      onTap: () => unawaited(_unpair()),
    );
  }
}
