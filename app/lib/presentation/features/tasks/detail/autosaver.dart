import 'dart:async';

import 'package:nudo/domain/reload_debouncer.dart';

/// When a field of the detail page saves on its own: once typing pauses, and at the latest
/// every 15 seconds while it does not. There is a single save in flight, and whoever asks for
/// another waits for it, so that each save starts from what the previous one left.
class Autosaver {
  /// [save] sends what is missing, if anything, and reports its own failures. [canPause] says
  /// whether a pause is a reason to save.
  Autosaver(this._save, {Future<bool> Function()? canPause}) : _canPause = canPause;

  final Future<void> Function() _save;
  final Future<bool> Function()? _canPause;

  late final _pause = ReloadDebouncer(
    () => unawaited(_paused()),
    delay: const Duration(seconds: 2),
    cap: const Duration(seconds: 15),
  );

  Future<void>? _running;

  /// Whether a save is on its way.
  bool get busy => _running != null;

  /// Something was typed.
  void poke() => _pause.poke();

  /// Drops the countdown, not the saves already asked for.
  void cancel() => _pause.dispose();

  /// Saves now, after the save in flight if there is one.
  Future<void> now() async {
    cancel();
    while (_running != null) {
      await _running;
    }
    final run = _running = _save();
    try {
      await run;
    } finally {
      _running = null;
    }
  }

  Future<void> _paused() async {
    if (await _canPause?.call() ?? true) await now();
  }
}
