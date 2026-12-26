import 'package:nudo/domain/last_view.dart';
import 'package:nudo/domain/pairing.dart';
import 'package:nudo/domain/providers/app_settings_provider.dart';
import 'package:nudo/domain/providers/view_settings_provider.dart';
import 'package:nudo/services/storage.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

part 'app_startup_provider.g.dart';

/// Where the app stands with its server: it starts by reading the stored pairing, and the
/// router goes to pairing or to the home page by it. The session changes in three places: the
/// pairing screen ([pair]), any request that the server stops accepting ([lose]) and the
/// settings ([unpair]).
@Riverpod(keepAlive: true)
class AppStartup extends _$AppStartup {
  /// The token whose session [unpair] is ending: the 401 that follows is not a loss.
  String? _leaving;

  @override
  Future<AppSession> build() async {
    // A storage that cannot be read is a device without a pairing: it pairs again.
    final storage = ref.watch(storageServiceProvider);
    final pairing = await storage.readPairing().then<Pairing?>(
      (p) => p,
      onError: (Object _) => null,
    );
    // Before any page shows. They never fail.
    await ref.read(appSettingsControllerProvider.future);
    await ref.read(viewSettingsControllerProvider.future);
    if (pairing == null) return const AppSession();
    // A preferences failure only opens Today: it never touches the pairing.
    final lastView = await storage.lastView().then<LastView?>(
      (v) => v,
      onError: (Object _) => null,
    );
    return AppSession(pairing: pairing, lastView: lastView);
  }

  /// Whether [pairing] is still the one of this device: what ends after its page is closed
  /// asks, as the user may have unpaired meanwhile, or paired again.
  bool holds(Pairing? pairing) => state.value?.pairing == pairing;

  /// Stores [pairing] in one write and enters.
  Future<void> pair(Pairing pairing) async {
    final storage = ref.read(storageServiceProvider);
    await storage.writePairing(pairing);
    // A view of another server is useless: a new pairing starts on Today.
    await storage.setLastView(null).then<void>((_) {}, onError: (Object _) {});
    state = AsyncData(AppSession(pairing: pairing));
  }

  /// Forgets the pairing because the user asked to. [revoke] ends the session on the server
  /// first; if it throws, the pairing stays and this throws the same. Without it the session
  /// stays on the server.
  Future<void> unpair({Future<void> Function()? revoke}) async {
    final token = state.value?.pairing?.token;
    if (token == null) return;
    if (revoke != null) {
      _leaving = token;
      try {
        await revoke();
      } finally {
        _leaving = null;
      }
      if (state.value?.pairing?.token != token) return;
    }
    await _forget(const AppSession());
  }

  /// The server stopped accepting the token: the pairing is deleted and the user pairs
  /// again, told why. Many requests fail at once, so only the first one counts. [token] is
  /// the one the failed request carried: a late answer to an old token must not delete a
  /// newer pairing.
  Future<void> lose(SessionLoss loss, {required String token}) async {
    if (token == _leaving || state.value?.pairing?.token != token) return;
    await _forget(AppSession(loss: loss));
  }

  /// Leaves the app unpaired as [session] and deletes what was stored of the server: the
  /// pairing, the last view and what is folded. The other settings of the device stay.
  Future<void> _forget(AppSession session) async {
    state = AsyncData(session);
    final storage = ref.read(storageServiceProvider);
    try {
      await storage.deletePairing();
    } on Object {
      // The token stays in the Keychain; it is replaced when pairing.
    }
    try {
      await storage.setLastView(null);
    } on Object {
      // Pairing clears it too.
    }
    // Neither fails when the preferences do.
    await ref.read(viewSettingsControllerProvider.future);
    await ref.read(viewSettingsControllerProvider.notifier).unfoldAll();
  }
}
