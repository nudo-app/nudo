import 'dart:async';

import 'package:auto_route/auto_route.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:intl/intl.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/providers/invitation_controller.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/l10n/error_message.dart';
import 'package:nudo/presentation/widgets/qr_code.dart';
import 'package:nudo/services/error_wire.dart';
import 'package:nudo_api/nudo_api.dart';

/// The longest name the server takes.
const _maxNameLength = 100;

/// Invites a person: asks for their name, and shows the QR (and the code, for typing it) that
/// their app reads to pair with this server.
@RoutePage()
class InvitePage extends ConsumerWidget {
  const InvitePage({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final t = context.t.users;
    final state = ref.watch(invitationControllerProvider);
    return Scaffold(
      appBar: AppBar(title: Text(t.title)),
      body: SafeArea(
        child: switch (state) {
          InvitationIdle() => const _NameForm(),
          InvitationFailed(:final name, :final error) => _NameForm(name: name, error: error),
          InvitationWorking() => const Center(child: CircularProgressIndicator()),
          InvitationCreated() => _Result(created: state),
        },
      ),
    );
  }
}

class _NameForm extends ConsumerStatefulWidget {
  const _NameForm({this.name = '', this.error});

  final String name;
  final Object? error;

  @override
  ConsumerState<_NameForm> createState() => _NameFormState();
}

class _NameFormState extends ConsumerState<_NameForm> {
  late final _controller = TextEditingController(text: widget.name);
  bool _empty = false;

  @override
  void dispose() {
    _controller.dispose();
    super.dispose();
  }

  void _submit() {
    final name = _controller.text.trim();
    if (name.isEmpty) {
      setState(() => _empty = true);
      return;
    }
    unawaited(ref.read(invitationControllerProvider.notifier).invite(name));
  }

  @override
  Widget build(BuildContext context) {
    final t = context.t.users;
    final error = widget.error;
    final String? message;
    if (_empty) {
      message = t.emptyName;
    } else if (error == null) {
      message = null;
    } else if (error is NudoApiException && ErrorCode.parse(error.code) == ErrorCode.nameTaken) {
      message = t.nameTaken(name: widget.name);
    } else {
      message = errorMessage(context.t, error);
    }
    return ListView(
      padding: const EdgeInsets.all(24),
      children: [
        Text(t.intro),
        const SizedBox(height: 16),
        TextField(
          key: const Key('invite-name'),
          controller: _controller,
          autofocus: true,
          textInputAction: TextInputAction.done,
          inputFormatters: [LengthLimitingTextInputFormatter(_maxNameLength)],
          decoration: InputDecoration(
            labelText: t.nameLabel,
            hintText: t.nameHint,
            errorText: message,
            errorMaxLines: 3,
          ),
          onChanged: (_) {
            if (_empty) setState(() => _empty = false);
          },
          onSubmitted: (_) => _submit(),
        ),
        const SizedBox(height: 16),
        FilledButton(onPressed: _submit, child: Text(t.create)),
      ],
    );
  }
}

class _Result extends ConsumerWidget {
  const _Result({required this.created});

  final InvitationCreated created;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final t = context.t.users;
    final text = Theme.of(context).textTheme;
    final locale = Localizations.localeOf(context).toString();
    final until = DateFormat.yMMMd(locale).add_Hm().format(created.expiresAt.toLocal());
    return ListView(
      padding: const EdgeInsets.all(24),
      children: [
        Text(
          t.scanHint(name: created.name),
          style: text.bodyLarge,
          textAlign: TextAlign.center,
        ),
        const SizedBox(height: 16),
        Center(
          child: QrCodeView(key: const Key('invite-qr'), data: created.link.toUri()),
        ),
        const SizedBox(height: 16),
        Text(t.codeLabel, textAlign: TextAlign.center),
        const SizedBox(height: 4),
        Center(
          child: SelectableText(
            created.code,
            key: const Key('invite-code'),
            style: text.headlineMedium?.copyWith(letterSpacing: 2),
          ),
        ),
        const SizedBox(height: 8),
        Text(t.serverLabel(server: created.link.server), textAlign: TextAlign.center),
        Text(t.validUntil(when: until), textAlign: TextAlign.center),
        const SizedBox(height: 16),
        Text(t.shareHint, textAlign: TextAlign.center),
        const SizedBox(height: 24),
        OutlinedButton(
          key: const Key('invite-another'),
          onPressed: ref.read(invitationControllerProvider.notifier).reset,
          child: Text(t.another),
        ),
      ],
    );
  }
}
