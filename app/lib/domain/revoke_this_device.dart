import 'package:nudo_api/nudo_api.dart';

/// The server did not mark exactly one device as the one that asks, so none is revoked.
class NoCurrentDevice implements Exception {
  const NoCurrentDevice();
}

/// Ends the session of this device on the server, and never the one of another. A token that
/// the server no longer accepts has no session left to end.
Future<void> revokeThisDevice(NudoApi api) async {
  try {
    final current = [
      for (final device in await api.devices())
        if (device.current) device,
    ];
    // An empty reference would name every device.
    if (current.length != 1 || current.single.id.isEmpty) throw const NoCurrentDevice();
    await api.revokeDevice(current.single.id);
  } on NudoApiException catch (e) {
    if (e.kind != NudoApiExceptionKind.sessionRevoked &&
        e.kind != NudoApiExceptionKind.unauthorized) {
      rethrow;
    }
  }
}
