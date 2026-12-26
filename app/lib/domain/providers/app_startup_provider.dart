import 'package:nudo/domain/last_view.dart';
import 'package:nudo/domain/pairing.dart';
import 'package:nudo/domain/providers/app_restart.dart';
import 'package:nudo/domain/providers/app_settings_provider.dart';
import 'package:nudo/domain/providers/view_settings_provider.dart';
import 'package:nudo/services/storage.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

part 'app_startup_provider.g.dart';

/// Where the app stands with its servers: it starts by reading the stored pairings, and the
/// router goes to pairing or to the home page by the active one. The session changes in four
/// places: the pairing screen ([pair]), another server chosen ([switchTo]), any request that
/// the server stops accepting ([lose]) and the settings ([unpair]).
///
/// The providers hold what one server said, so one run of them is of one server: once they
/// have had one, going to another starts the app again (see [AppRestart]).
@Riverpod(keepAlive: true)
class AppStartup extends _$AppStartup {
  /// The token whose session [unpair] is ending: the 401 that follows is not a loss.
  String? _leaving;

  /// Whether these providers have had a server.
  bool _served = false;

  /// Set once the app is starting again: what is still on its way says nothing.
  bool _over = false;

  @override
  Future<AppSession> build() async {
    // A storage that cannot be read is a device without a pairing: it pairs again.
    final storage = ref.watch(storageServiceProvider);
    final saved = await storage.readPairings().then<SavedPairings>(
      (s) => s,
      onError: (Object _) => const SavedPairings(),
    );
    // Before any page shows. They never fail.
    await ref.read(appSettingsControllerProvider.future);
    await ref.read(viewSettingsControllerProvider.future);
    final pairing = saved.active;
    if (pairing == null) return AppSession(saved: saved.all);
    _served = true;
    // A preferences failure only opens Today: it never touches the pairing.
    final lastView = await storage
        .lastView(pairing.server)
        .then<LastView?>((v) => v, onError: (Object _) => null);
    return AppSession(pairing: pairing, saved: saved.all, lastView: lastView);
  }

  /// Whether [pairing] is still the one of the app: what ends after its page is closed asks,
  /// as the user may have unpaired meanwhile, paired again or gone to another server.
  bool holds(Pairing? pairing) => ref.mounted && !_over && state.value?.pairing == pairing;

  /// Whether the app is starting again.
  bool get restarting => _over;

  /// Whether the session is being ended on the server: no other server is chosen meanwhile.
  bool get unpairing => _leaving != null;

  /// Stores [pairing] in one write and enters it. It takes the place of another of its
  /// server.
  Future<void> pair(Pairing pairing) async {
    final storage = ref.read(storageServiceProvider);
    final saved = await storage.addPairing(pairing);
    // A view of an older pairing is useless: a new one starts on Today.
    await storage.setLastView(pairing.server, null).then<void>((_) {}, onError: (Object _) {});
    if (_served) return _restart();
    _served = true;
    state = AsyncData(AppSession(pairing: pairing, saved: saved.all));
  }

  /// Goes to another of the saved servers, and remembers it.
  Future<void> switchTo(Pairing pairing) async {
    if (_over || unpairing || pairing == state.value?.pairing) return;
    // Before the write: from here on nothing of this run is said.
    _over = true;
    try {
      await ref.read(storageServiceProvider).activatePairing(pairing);
    } on Object {
      _over = false;
      rethrow;
    }
    _restart();
  }

  void _restart() {
    _over = true;
    ref.read(appRestartProvider.notifier).ask();
  }

  /// Remembers [view] as the last one of the server of the app; `null` forgets it. A failure
  /// only means the app opens on Today next time.
  Future<void> remember(LastView? view) async {
    final server = state.value?.pairing?.server;
    if (server == null) return;
    await ref
        .read(storageServiceProvider)
        .setLastView(server, view)
        .then<void>((_) {}, onError: (Object _) {});
  }

  /// Forgets the pairing of this server because the user asked to. [revoke] ends the session
  /// on the server first; if it throws, the pairing stays and this throws the same. Without
  /// it the session stays on the server.
  Future<void> unpair({Future<void> Function()? revoke}) async {
    final pairing = state.value?.pairing;
    if (pairing == null) return;
    if (revoke != null) {
      _leaving = pairing.token;
      try {
        await revoke();
      } finally {
        _leaving = null;
      }
      if (!ref.mounted || state.value?.pairing?.token != pairing.token) return;
    }
    await _forget(pairing, null);
  }

  /// The server stopped accepting the token: its pairing is deleted and the user goes to the
  /// pairing screen, told why. Many requests fail at once, so only the first one counts.
  /// [token] is the one the failed request carried: a late answer to an old token, or from a
  /// server the app has left, must not delete another pairing.
  Future<void> lose(SessionLoss loss, {required String token}) async {
    if (!ref.mounted || _over || token == _leaving) return;
    final pairing = state.value?.pairing;
    if (pairing == null || pairing.token != token) return;
    await _forget(pairing, loss);
  }

  /// Leaves the app without a server and deletes what was stored of [pairing]'s: the pairing,
  /// the last view and, if no server is left, what is folded. The other servers and the
  /// settings of the device stay.
  Future<void> _forget(Pairing pairing, SessionLoss? loss) async {
    final left = [
      for (final saved in state.value?.saved ?? const <Pairing>[])
        if (saved.token != pairing.token) saved,
    ];
    state = AsyncData(AppSession(loss: loss, saved: left));
    final storage = ref.read(storageServiceProvider);
    try {
      await storage.removePairing(pairing);
    } on Object {
      // The token stays in the Keychain; it is replaced when pairing.
    }
    try {
      await storage.setLastView(pairing.server, null);
    } on Object {
      // Pairing clears it too.
    }
    // The ids of the tasks of the other servers are still good.
    if (left.isNotEmpty) return;
    // Neither fails when the preferences do.
    await ref.read(viewSettingsControllerProvider.future);
    await ref.read(viewSettingsControllerProvider.notifier).unfoldAll();
  }
}
