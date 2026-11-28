import 'package:nudo/domain/pairing.dart';
import 'package:nudo/domain/providers/app_startup_provider.dart';
import 'package:nudo/infrastructure/nudo_client_factory.dart';
import 'package:nudo_api/nudo_api.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

part 'nudo_client_provider.g.dart';

/// The client of the server this device is paired with. Only read while paired: it goes
/// away with the pairing, and a 401 that says the session is gone sends the app back to
/// pairing.
@riverpod
NudoClient nudoClient(Ref ref) {
  final pairing = ref.watch(appStartupProvider).value?.pairing;
  if (pairing == null) throw StateError('The client of the server needs a pairing');
  final notifier = ref.read(appStartupProvider.notifier);
  return ref.watch(nudoClientFactoryProvider)(
    nudoSettings(
      baseUrl: pairing.server,
      tokenProvider: () => pairing.token,
      onSessionRevoked: (kind) => notifier.lose(
        kind == NudoApiExceptionKind.sessionRevoked ? SessionLoss.revoked : SessionLoss.unknown,
        token: pairing.token,
      ),
    ),
  );
}
