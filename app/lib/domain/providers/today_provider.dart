import 'dart:async';

import 'package:nudo_api/nudo_api.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

part 'today_provider.g.dart';

/// The device's clock. A provider, so that tests swap it for a fixed one.
@Riverpod(keepAlive: true)
DateTime Function() clock(Ref ref) => DateTime.now;

/// "Today" is the device's date, never the server's. It changes at local midnight; the app
/// also asks again when it comes back to the foreground (`ref.invalidate`), as a timer does
/// not run while the app is suspended.
@Riverpod(keepAlive: true)
LocalDate today(Ref ref) {
  final now = ref.watch(clockProvider)();
  final midnight = DateTime(now.year, now.month, now.day + 1);
  final timer = Timer(midnight.difference(now), ref.invalidateSelf);
  ref.onDispose(timer.cancel);
  return LocalDate.fromDateTime(now);
}
