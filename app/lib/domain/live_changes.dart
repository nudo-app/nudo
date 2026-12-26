import 'package:nudo_api/nudo_api.dart';

/// The task changes the server announced, each waiting for the load of the snapshot that
/// shows what it did: that of its generation or a later one. So a change neither gets lost
/// when a load fails or a later one supersedes it, nor stands out before it can be seen.
class LiveChanges {
  var _pending = <(int, TaskId, ChangeKind), LiveTaskChanged>{};

  /// The writes of this device whose events may be sent again, by task.
  final _own = <TaskId, int>{};

  /// This device wrote the task [id] while nothing was listening: the event of it that the
  /// server sends again is not someone else's change.
  void noteOwn(TaskId id) => _own.update(id, (count) => count + 1, ifAbsent: () => 1);

  /// The events of the writes noted are not coming.
  void forgetOwn() => _own.clear();

  /// Keeps [change] until the load of generation [shownBy] or a later one is in, unless it is
  /// one sent again of a write of this device. Changes alike for the same load are one.
  void queue(LiveTaskChanged change, {required int shownBy}) {
    if (change.replayed && _takeOwn(change.id)) return;
    _pending.putIfAbsent((shownBy, change.id, change.kind), () => change);
  }

  bool _takeOwn(TaskId id) {
    final count = _own.remove(id);
    if (count == null) return false;
    if (count > 1) _own[id] = count - 1;
    return true;
  }

  /// The changes that the load of [generation] shows, in the order they came. The others
  /// wait for a later one.
  List<LiveTaskChanged> takeShown(int generation) {
    final shown = <LiveTaskChanged>[];
    final later = <(int, TaskId, ChangeKind), LiveTaskChanged>{};
    for (final MapEntry(:key, value: change) in _pending.entries) {
      key.$1 <= generation ? shown.add(change) : later[key] = change;
    }
    _pending = later;
    return shown;
  }
}
