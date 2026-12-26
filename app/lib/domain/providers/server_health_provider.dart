import 'package:flutter_riverpod/flutter_riverpod.dart';

import 'package:nudo/domain/providers/app_startup_provider.dart';
import 'package:nudo/domain/providers/live_sync.dart';
import 'package:nudo/domain/providers/no_retry.dart';
import 'package:nudo/domain/providers/nudo_client_provider.dart';
import 'package:nudo_api/nudo_api.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

part 'server_health_provider.g.dart';

/// What the server says of itself (`GET /health`), or `null` while unpaired. It is asked at
/// startup and each time the live stream connects, as updating the server cuts it; nothing
/// waits for it. An error means that the server could not be asked.
@Riverpod(keepAlive: true, retry: noRetry)
FutureOr<Health?> serverHealth(Ref ref) {
  final paired = ref.watch(appStartupProvider.select((session) => session.value?.pairing != null));
  if (!paired) return null;
  ref.listen(connectionStateProvider, (previous, next) {
    if (next == ServerLink.online && previous != next) ref.invalidateSelf();
  });
  return ref.watch(nudoClientProvider).health();
}
