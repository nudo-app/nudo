import 'package:nudo/domain/last_view.dart';
import 'package:nudo/domain/pairing.dart';
import 'package:nudo/domain/providers/app_settings_provider.dart';
import 'package:nudo/domain/providers/view_settings_provider.dart';
import 'package:nudo/services/storage.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

part 'app_startup_provider.g.dart';

/// Where the app stands with its server: it starts by reading the stored pairing, and the
/// router goes to pairing or to the home page by it. The session changes in two places: the
/// pairing screen ([pair]) and any request that the server stops accepting ([lose]).
@Riverpod(keepAlive: true)
class AppStartup extends _$AppStartup {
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

  /// Stores [pairing] in one write and enters.
  Future<void> pair(Pairing pairing) async {
    final storage = ref.read(storageServiceProvider);
    await storage.writePairing(pairing);
    // A view of another server is useless: a new pairing starts on Today.
    await storage.setLastView(null).then<void>((_) {}, onError: (Object _) {});
    state = AsyncData(AppSession(pairing: pairing));
  }

  /// The server stopped accepting the token: the pairing is deleted and the user pairs
  /// again, told why. Many requests fail at once, so only the first one counts. [token] is
  /// the one the failed request carried: a late answer to an old token must not delete a
  /// newer pairing.
  Future<void> lose(SessionLoss loss, {required String token}) async {
    if (state.value?.pairing?.token != token) return;
    state = AsyncData(AppSession(loss: loss));
    try {
      final storage = ref.read(storageServiceProvider);
      await storage.deletePairing();
      await storage.setLastView(null);
    } on Object {
      // The token stays in the Keychain but is useless; it is replaced when pairing.
    }
  }
}
