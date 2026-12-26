import 'package:nudo_api/nudo_api.dart';

/// The task changes the server announced, each waiting for the load of the snapshot that
/// shows what it did: that of its generation or a later one. So a change neither gets lost
/// when a load fails or a later one supersedes it, nor stands out before it can be seen.
class LiveChanges {
  var _pending = <(int, TaskId, ChangeKind), LiveTaskChanged>{};

  /// Keeps [change] until the load of generation [shownBy] or a later one is in. Changes
  /// alike for the same load are one.
  void queue(LiveTaskChanged change, {required int shownBy}) =>
      _pending.putIfAbsent((shownBy, change.id, change.kind), () => change);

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
