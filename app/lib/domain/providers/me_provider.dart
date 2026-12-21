import 'package:nudo/domain/providers/nudo_client_provider.dart';
import 'package:nudo_api/nudo_api.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

part 'me_provider.g.dart';

/// Who this device's session belongs to (`GET /me`), or `null` when the server is older than
/// [apiVersionUsers] and has no users. Whatever else fails is an error, which the callers that
/// only gate an action on it read as "not known".
@riverpod
Future<User?> me(Ref ref) async {
  final client = ref.watch(nudoClientProvider);
  try {
    await client.requireApiVersion(apiVersionUsers);
  } on NudoApiException catch (e) {
    if (e.kind == NudoApiExceptionKind.serverTooOld) return null;
    rethrow;
  }
  return client.api.me();
}
