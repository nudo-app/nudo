import 'dart:async';

import 'package:auto_route/auto_route.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/pairing.dart';
import 'package:nudo/domain/providers/app_startup_provider.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/pairing/handle_scan.dart';
import 'package:nudo/presentation/features/pairing/pair_controller.dart';
import 'package:nudo/presentation/features/pairing/pair_error_message.dart';
import 'package:nudo/presentation/features/pairing/qr_scanner.dart';
import 'package:nudo/presentation/widgets/saved_server_tile.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;

/// Pairs this device with a server: by reading the QR of `nudo device add` or by typing the
/// address and the code. It is the whole app while there is no server, with the ones left to
/// go back to, and a page over the settings to add another. [reason] is why the app is back
/// here after losing its session.
@RoutePage()
class PairPage extends ConsumerWidget {
  const PairPage({super.key, this.reason});

  final SessionLoss? reason;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final t = context.t.pairing;
    final session = ref.watch(appStartupProvider).value;
    // Not while adding one: the settings list them.
    final saved = session?.pairing == null ? session?.saved ?? const [] : const <Pairing>[];
    // Left in the middle, a code already redeemed would be lost.
    final working = ref.watch(pairControllerProvider) is PairWorking;
    return PopScope(
      canPop: !working,
      child: DefaultTabController(
        length: 2,
        child: Scaffold(
          appBar: AppBar(
            title: Text(t.title),
            bottom: TabBar(
              tabs: [
                Tab(text: t.tabScan),
                Tab(text: t.tabManual),
              ],
            ),
          ),
          body: SafeArea(
            child: LayoutBuilder(
              builder: (context, constraints) => Column(
                children: [
                  if (reason != null) _LossBanner(reason: reason!),
                  if (saved.isNotEmpty)
                    // It leaves room for the form, with the keyboard up too.
                    ConstrainedBox(
                      constraints: BoxConstraints(maxHeight: constraints.maxHeight / 3),
                      child: _SavedServers(saved, enabled: !working),
                    ),
                  const Expanded(child: TabBarView(children: [_ScanTab(), _ManualTab()])),
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }
}

class _SavedServers extends ConsumerWidget {
  const _SavedServers(this.saved, {required this.enabled});

  final List<Pairing> saved;

  /// Not while pairing: the app would start again under a code on its way.
  final bool enabled;

  @override
  Widget build(BuildContext context, WidgetRef ref) => ListView(
    shrinkWrap: true,
    children: [
      Padding(
        padding: const EdgeInsets.fromLTRB(16, 12, 16, 4),
        child: Text(context.t.pairing.saved),
      ),
      for (final pairing in saved)
        SavedServerTile(
          pairing: pairing,
          onTap: enabled
              ? () =>
                    unawaited(switchServer(context, ref.read(appStartupProvider.notifier), pairing))
              : null,
        ),
    ],
  );
}

class _LossBanner extends StatelessWidget {
  const _LossBanner({required this.reason});

  final SessionLoss reason;

  @override
  Widget build(BuildContext context) {
    final t = context.t.pairing;
    final text = switch (reason) {
      SessionLoss.revoked => t.lostRevoked,
      SessionLoss.unknown => t.lostUnknown,
    };
    return MaterialBanner(
      key: const Key('session-loss'),
      content: Text(text),
      actions: const [SizedBox.shrink()],
    );
  }
}

class _ScanTab extends ConsumerStatefulWidget {
  const _ScanTab();

  @override
  ConsumerState<_ScanTab> createState() => _ScanTabState();
}

class _ScanTabState extends ConsumerState<_ScanTab> {
  bool _notNudo = false;
  bool _unavailable = false;

  void _onRead(String raw) {
    final link = handleScan(raw);
    if (link == null) {
      if (!_notNudo) setState(() => _notNudo = true);
      return;
    }
    if (_notNudo) setState(() => _notNudo = false);
    ref.read(pairControllerProvider.notifier).pair(serverUrl: link.server, code: link.code);
  }

  @override
  Widget build(BuildContext context) {
    final t = context.t.pairing;
    final state = ref.watch(pairControllerProvider);
    if (_unavailable) {
      return _Message(
        text: t.cameraUnavailable,
        action: FilledButton(
          onPressed: () => DefaultTabController.of(context).animateTo(1),
          child: Text(t.typeByHand),
        ),
      );
    }
    return switch (state) {
      PairWorking() => const Center(child: CircularProgressIndicator()),
      PairFailed(:final error) => _Message(
        text: pairErrorMessage(context.t, error),
        action: FilledButton(
          onPressed: ref.read(pairControllerProvider.notifier).reset,
          child: Text(t.scanAgain),
        ),
      ),
      PairIdle() => Column(
        children: [
          Expanded(
            child: ref.watch(qrScannerProvider)(
              context,
              onRead: _onRead,
              onUnavailable: () => setState(() => _unavailable = true),
            ),
          ),
          Padding(
            padding: const EdgeInsets.all(16),
            child: Text(_notNudo ? t.notNudoQr : t.scanHint, textAlign: TextAlign.center),
          ),
        ],
      ),
    };
  }
}

class _Message extends StatelessWidget {
  const _Message({required this.text, required this.action});

  final String text;
  final Widget action;

  @override
  Widget build(BuildContext context) {
    return Center(
      child: Padding(
        padding: const EdgeInsets.all(24),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            Text(text, textAlign: TextAlign.center),
            const SizedBox(height: 16),
            action,
          ],
        ),
      ),
    );
  }
}

class _ManualTab extends ConsumerStatefulWidget {
  const _ManualTab();

  @override
  ConsumerState<_ManualTab> createState() => _ManualTabState();
}

class _ManualTabState extends ConsumerState<_ManualTab> {
  final _server = TextEditingController();
  final _code = TextEditingController();

  @override
  void dispose() {
    _server.dispose();
    _code.dispose();
    super.dispose();
  }

  void _submit() {
    ref.read(pairControllerProvider.notifier).pair(serverUrl: _server.text, code: _code.text);
  }

  @override
  Widget build(BuildContext context) {
    final t = context.t.pairing;
    final state = ref.watch(pairControllerProvider);
    final working = state is PairWorking;
    return ListView(
      padding: const EdgeInsets.all(16),
      children: [
        Text(t.intro),
        const SizedBox(height: 16),
        TextField(
          key: const Key('server-field'),
          controller: _server,
          enabled: !working,
          keyboardType: TextInputType.url,
          autocorrect: false,
          textInputAction: TextInputAction.next,
          decoration: InputDecoration(labelText: t.serverLabel, hintText: t.serverHint),
        ),
        const SizedBox(height: 16),
        TextField(
          key: const Key('code-field'),
          controller: _code,
          enabled: !working,
          autocorrect: false,
          textCapitalization: TextCapitalization.characters,
          textInputAction: TextInputAction.done,
          inputFormatters: [_CodeFormatter()],
          onSubmitted: (_) => _submit(),
          decoration: InputDecoration(labelText: t.codeLabel, hintText: t.codeHint),
        ),
        if (state case PairFailed(:final error)) ...[
          const SizedBox(height: 16),
          Text(
            pairErrorMessage(context.t, error),
            key: const Key('pair-error'),
            style: TextStyle(color: Theme.of(context).colorScheme.error),
          ),
        ],
        const SizedBox(height: 24),
        FilledButton(
          key: const Key('pair-button'),
          onPressed: working ? null : _submit,
          child: Text(working ? t.pairing : t.pair),
        ),
      ],
    );
  }
}

/// Shows the code as `ABCD-EFGH` while it is typed: normalized, at most 8 characters.
class _CodeFormatter extends TextInputFormatter {
  static const _length = 8;

  @override
  TextEditingValue formatEditUpdate(TextEditingValue oldValue, TextEditingValue newValue) {
    final normalized = normalizePairingCode(newValue.text);
    final kept = normalized.length > _length ? normalized.substring(0, _length) : normalized;
    final text = displayPairingCode(kept);
    return TextEditingValue(
      text: text,
      selection: TextSelection.collapsed(offset: text.length),
    );
  }
}
