import 'dart:async';

/// Turns a burst of "something changed" into one reload (ADR 0026): it fires [delay] after
/// the last [poke], and at the latest [cap] after the first one of the burst, so that a
/// constant flow of changes cannot hold the reload back for ever. A poke can ask for another
/// quiet time than [delay] until the next one, and for a later limit than [cap], which holds
/// for its burst: what a resumed stream sends again is one reload, however much it is.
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
  Duration? _armed;

  void poke({Duration? delay, Duration? cap}) {
    final limit = cap ?? this.cap;
    _quiet?.cancel();
    _quiet = Timer(delay ?? this.delay, _fire);
    final armed = _armed;
    if (armed == null || limit > armed) {
      _limit?.cancel();
      _armed = limit;
      _limit = Timer(limit, _fire);
    }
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
    _armed = null;
  }
}
