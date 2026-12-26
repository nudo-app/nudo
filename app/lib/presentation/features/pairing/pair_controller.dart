import 'package:flutter/foundation.dart';
import 'package:nudo/domain/app_min_api_version.dart';
import 'package:nudo/domain/pairing.dart';
import 'package:nudo/domain/providers/app_startup_provider.dart';
import 'package:nudo/infrastructure/nudo_client_factory.dart';
import 'package:nudo/services/server_url.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;
import 'package:riverpod_annotation/riverpod_annotation.dart';

part 'pair_controller.g.dart';

/// What the user typed (or the QR carried) that cannot be sent to the server.
enum PairInputError {
  /// Not an `http` or `https` URL with a host, or it has a query or a fragment.
  invalidUrl,

  /// An `http://` URL in a release build.
  insecureUrl,

  /// No code.
  emptyCode,
}

sealed class PairState {
  const PairState();
}

class PairIdle extends PairState {
  const PairIdle();
}

class PairWorking extends PairState {
  const PairWorking();
}

/// [error] is a [NudoApiException] or a [PairInputError], and the page words it.
class PairFailed extends PairState {
  const PairFailed(this.error);

  final Object error;
}

/// Plain `http://` is for a local `nudod` in a debug build; a release build speaks only
/// `https://` (ADR 0049: the proxy, such as Tailscale Serve, brings the TLS).
@Riverpod(keepAlive: true)
bool allowInsecureHttp(Ref ref) => !kReleaseMode;

@riverpod
class PairController extends _$PairController {
  @override
  PairState build() => const PairIdle();

  /// Pairs with the server at [serverUrl] using [code], as `nudo login` does: validate the
  /// URL, check the API level, redeem the code, store the pairing in one write and enter
  /// (the router follows the session, and going from a server to another starts the app
  /// again). A failure is left in the state.
  Future<void> pair({required String serverUrl, required String code}) async {
    if (state is PairWorking) return;
    state = const PairWorking();
    try {
      final server = _server(serverUrl);
      final normalized = normalizePairingCode(code);
      if (normalized.isEmpty) throw PairInputError.emptyCode;

      final client = ref.read(nudoClientFactoryProvider)(
        nudoSettings(baseUrl: server, tokenProvider: () => null),
      );
      await client.requireApiVersion(appMinApiVersion);
      final paired = await client.api.pair(PairRequest(code: normalized));
      final startup = ref.read(appStartupProvider.notifier);
      await startup.pair(Pairing(server: server, token: paired.token, device: paired.device));
      // While the app starts again the page stays busy, so that nothing is sent twice.
      if (ref.mounted && !startup.restarting) state = const PairIdle();
    } on Object catch (error) {
      if (ref.mounted) state = PairFailed(error);
    }
  }

  /// Clears an error, for the user to try again.
  void reset() {
    if (state is PairFailed) state = const PairIdle();
  }

  String _server(String raw) {
    final String server;
    try {
      server = normalizeServerUrl(raw);
    } on FormatException {
      throw PairInputError.invalidUrl;
    }
    if (!isSecureServerUrl(server) && !ref.read(allowInsecureHttpProvider)) {
      throw PairInputError.insecureUrl;
    }
    return server;
  }
}
