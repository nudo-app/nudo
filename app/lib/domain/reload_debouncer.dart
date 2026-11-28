import 'dart:async';

/// Turns a burst of "something changed" into one reload (ADR 0026): it fires [delay] after
/// the last [poke], and at the latest [cap] after the first one of the burst, so that a
/// constant flow of changes cannot hold the reload back for ever.
class ReloadDebouncer {
  ReloadDebouncer(
    this._action, {
    this.delay = const Duration(milliseconds: 300),
    this.cap = const Duration(seconds: 1),
  });

  final void Function() _action;
  final Duration delay;
  final Duration cap;

  Timer? _quiet;
  Timer? _limit;

  void poke() {
    _quiet?.cancel();
    _quiet = Timer(delay, _fire);
    _limit ??= Timer(cap, _fire);
  }

  void _fire() {
    dispose();
    _action();
  }

  /// Drops what is pending.
  void dispose() {
    _quiet?.cancel();
    _limit?.cancel();
    _quiet = null;
    _limit = null;
  }
}
