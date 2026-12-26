import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:nudo/domain/live_changes.dart';
import 'package:nudo/domain/providers/app_startup_provider.dart';
import 'package:nudo_api/nudo_api.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

part 'highlights_provider.g.dart';

/// How long a task changed elsewhere stands out, as in the TUI.
const highlightTime = Duration(seconds: 5);

/// The tasks changed elsewhere that stand out in the lists. What this device changes is not
/// among them: the client drops the events of its own session, and what it wrote while not
/// connected is noted with [noteOwn], as the events sent again name no session.
///
/// The live stream [queue]s what the server announces and the snapshot tells when it is
/// [loaded]; only then does a task stand out, for [highlightTime] from the last load that
/// showed a change of it.
@Riverpod(keepAlive: true)
class Highlights extends _$Highlights {
  var _changes = LiveChanges();
  final _expiries = <TaskId, Timer>{};

  @override
  Set<TaskId> build() {
    // Another server has other tasks: nothing is carried over.
    ref.watch(appStartupProvider.select((session) => session.value?.pairing));
    _changes = LiveChanges();
    ref.onDispose(() {
      for (final timer in _expiries.values) {
        timer.cancel();
      }
      _expiries.clear();
    });
    return const {};
  }

  /// See [LiveChanges.noteOwn].
  void noteOwn(TaskId id) => _changes.noteOwn(id);

  /// See [LiveChanges.forgetOwn].
  void forgetOwn() => _changes.forgetOwn();

  /// A change that the load of generation [shownBy] of the snapshot is the first sure to
  /// show.
  void queue(LiveTaskChanged change, {required int shownBy}) =>
      _changes.queue(change, shownBy: shownBy);

  /// The data of the load of [generation] are in the snapshot.
  void loaded(int generation) {
    final shown = {
      for (final change in _changes.takeShown(generation))
        if (change.kind != ChangeKind.deleted) change.id,
    };
    if (shown.isEmpty) return;
    for (final id in shown) {
      _expiries[id]?.cancel();
      _expiries[id] = Timer(highlightTime, () => _expire(id));
    }
    state = {...state, ...shown};
  }

  void _expire(TaskId id) {
    _expiries.remove(id);
    state = {...state}..remove(id);
  }
}
