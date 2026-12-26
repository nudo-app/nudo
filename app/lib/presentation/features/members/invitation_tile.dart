import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/providers/members_provider.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/l10n/error_message.dart';
import 'package:nudo/services/error_wire.dart';
import 'package:nudo_api/nudo_api.dart';

/// A project someone wants to share with this user. A tap shows its keys, which decide the
/// repos that will use it, and asks for an answer; closing the dialog gives none.
class InvitationTile extends ConsumerWidget {
  const InvitationTile({super.key, required this.invitation});

  final ProjectInvitation invitation;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final theme = Theme.of(context);
    return ListTile(
      contentPadding: const EdgeInsets.symmetric(horizontal: 20),
      leading: Icon(Icons.mail_outline, color: theme.colorScheme.primary),
      title: Text(invitation.name, style: theme.textTheme.titleMedium),
      subtitle: Text(context.t.members.invitationFrom(name: invitation.invitedBy)),
      onTap: () => unawaited(_answer(context, ref)),
    );
  }

  Future<void> _answer(BuildContext context, WidgetRef ref) async {
    final accepted = await showDialog<bool>(
      context: context,
      builder: (_) => _InvitationDialog(invitation: invitation),
    );
    if (accepted == null || !context.mounted) return;
    // The tile goes with the invitation, so what is needed after the write is taken now.
    final t = context.t;
    final messenger = ScaffoldMessenger.of(context);
    final writer = ref.read(memberWriterProvider.notifier);
    try {
      await (accepted ? writer.accept(invitation) : writer.decline(invitation));
    } on Object catch (error) {
      final taken = error is NudoApiException && ErrorCode.parse(error.code) == ErrorCode.keyTaken;
      messenger
        ..hideCurrentSnackBar()
        ..showSnackBar(
          SnackBar(content: Text(taken ? t.members.joinKeyTaken : errorMessage(t, error))),
        );
    }
  }
}

class _InvitationDialog extends StatelessWidget {
  const _InvitationDialog({required this.invitation});

  final ProjectInvitation invitation;

  @override
  Widget build(BuildContext context) {
    final t = context.t.members;
    final theme = Theme.of(context);
    return AlertDialog(
      title: Text(t.joinTitle(project: invitation.name)),
      content: SingleChildScrollView(
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            if (invitation.keys.isEmpty)
              Text(t.joinBodyNoKeys(name: invitation.invitedBy))
            else ...[
              Text(t.joinBody(name: invitation.invitedBy)),
              const SizedBox(height: 12),
            ],
            for (final key in invitation.keys)
              Padding(
                padding: const EdgeInsets.only(bottom: 4),
                child: Text(key, style: theme.textTheme.titleSmall),
              ),
          ],
        ),
      ),
      actions: [
        TextButton(
          key: const Key('decline-invitation'),
          onPressed: () => Navigator.of(context).pop(false),
          child: Text(t.decline),
        ),
        FilledButton(
          key: const Key('accept-invitation'),
          onPressed: () => Navigator.of(context).pop(true),
          child: Text(t.accept),
        ),
      ],
    );
  }
}
