import 'package:nudo/domain/providers/app_startup_provider.dart';
import 'package:nudo/domain/providers/nudo_client_provider.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;
import 'package:riverpod_annotation/riverpod_annotation.dart';

part 'invitation_controller.g.dart';

sealed class InvitationState {
  const InvitationState();
}

class InvitationIdle extends InvitationState {
  const InvitationIdle();
}

class InvitationWorking extends InvitationState {
  const InvitationWorking();
}

/// The invitation of [name]: [link] is what its QR encodes, and [code] and [expiresAt] come
/// from the server.
class InvitationCreated extends InvitationState {
  const InvitationCreated({
    required this.name,
    required this.link,
    required this.code,
    required this.expiresAt,
  });

  final String name;
  final PairLink link;

  /// The code as people read it, `ABCD-EFGH`.
  final String code;
  final DateTime expiresAt;
}

/// [error] is a [NudoApiException] (or whatever else failed), and the page words it.
class InvitationFailed extends InvitationState {
  const InvitationFailed({required this.name, required this.error});

  final String name;
  final Object error;
}

/// Invites a person to the server this device is paired with (`POST /users/invitations`).
@riverpod
class InvitationController extends _$InvitationController {
  @override
  InvitationState build() => const InvitationIdle();

  /// Asks the server for an invitation for [name]. The link carries the URL this device uses
  /// to reach the server. A failure is left in the state.
  Future<void> invite(String name) async {
    if (state is InvitationWorking) return;
    state = const InvitationWorking();
    try {
      final server = ref.read(appStartupProvider).value?.pairing?.server;
      if (server == null) throw StateError('Inviting needs a pairing');
      final client = ref.read(nudoClientProvider);
      await client.requireApiVersion(apiVersionUsers);
      final pairing = await client.api.inviteUser(CreateInvitation(name: name));
      if (!ref.mounted) return;
      state = InvitationCreated(
        name: name,
        link: PairLink(server: server, code: normalizePairingCode(pairing.code)),
        code: displayPairingCode(normalizePairingCode(pairing.code)),
        expiresAt: pairing.expiresAt,
      );
    } on Object catch (error) {
      if (ref.mounted) state = InvitationFailed(name: name, error: error);
    }
  }

  /// Back to the form, for another invitation or to correct the name.
  void reset() {
    if (state is! InvitationWorking) state = const InvitationIdle();
  }
}
