import 'package:nudo_api/nudo_api.dart';

/// The task changes the server announced, each waiting for the load of the snapshot that
/// shows what it did: that of its generation or a later one. So a change neither gets lost
/// when a load fails or a later one supersedes it, nor stands out before it can be seen.
class LiveChanges {
  var _pending = <(int, LiveTaskChanged)>[];

  /// Keeps [change] until the load of generation [shownBy] or a later one is in.
  void queue(LiveTaskChanged change, {required int shownBy}) => _pending.add((shownBy, change));

  /// The changes that the load of [generation] shows, in the order they came. The others
  /// wait for a later one.
  List<LiveTaskChanged> takeShown(int generation) {
    final shown = <LiveTaskChanged>[];
    final later = <(int, LiveTaskChanged)>[];
    for (final (shownBy, change) in _pending) {
      shownBy <= generation ? shown.add(change) : later.add((shownBy, change));
    }
    _pending = later;
    return shown;
  }
}
