import 'package:nudo/domain/providers/app_startup_provider.dart';
import 'package:nudo/domain/providers/highlights_provider.dart';
import 'package:nudo/domain/providers/members_provider.dart';
import 'package:nudo/domain/providers/nudo_client_provider.dart';
import 'package:nudo/domain/providers/tasks_snapshot.dart';
import 'package:nudo/domain/reload_debouncer.dart';
import 'package:nudo_api/nudo_api.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

part 'live_sync.g.dart';

/// Whether the app wants the `/events` stream open: not while it is in the background.
@Riverpod(keepAlive: true)
class LiveActive extends _$LiveActive {
  @override
  bool build() => true;

  void set(bool active) => state = active;
}

/// The live events of the server: the stream opens with the provider and closes when the
/// provider has no listener.
@riverpod
class LiveEvents extends _$LiveEvents {
  @override
  Stream<LiveEvent> build() => ref.watch(nudoClientProvider).events();

  /// Every event is news, also one equal to the last: two changes in a row are both a
  /// [LiveChanged], and by default the second would be dropped.
  @override
  bool updateShouldNotify(AsyncValue<LiveEvent> previous, AsyncValue<LiveEvent> next) => true;
}

/// What the app knows of its connection to the server.
enum ServerLink {
  /// Before the first answer, while the app is in the background, and while unpaired.
  unknown,
  online,
  offline,
}

/// How long what a resumed stream sends again may hold the reload back.
const _replayCap = Duration(seconds: 10);

/// Follows [liveEventsProvider]: any change reloads the snapshot (debounced), the tasks it
/// names are queued to stand out, and the connection state follows the stream. The stream
/// reconnects by itself; this closes it with [liveActiveProvider], and opening it again
/// resumes it: it only reloads if something changed, or a change known before is not shown.
/// A connection that cannot resume starts with a change.
@Riverpod(keepAlive: true)
class ConnectionState extends _$ConnectionState {
  @override
  ServerLink build() {
    final paired = ref.watch(appStartupProvider).value?.pairing != null;
    if (!paired || !ref.watch(liveActiveProvider)) return ServerLink.unknown;

    final debouncer = ReloadDebouncer(() => ref.read(tasksSnapshotProvider.notifier).reloadTasks());
    ref.onDispose(debouncer.dispose);
    ref.listen(liveEventsProvider, (_, next) {
      switch (next.value) {
        case LiveConnected(:final resumed):
          state = ServerLink.online;
          if (!resumed) {
            ref.read(highlightsProvider.notifier).forgetOwn();
          } else if (_mayBeBehind()) {
            debouncer.poke();
          } else {
            // An invitation is no event of the projects this user reaches.
            ref.invalidate(invitationsProvider);
          }
        case LiveDisconnected():
          state = ServerLink.offline;
        case LiveChanged(:final resynced):
          if (resynced) ref.read(highlightsProvider.notifier).forgetOwn();
          ref.read(tasksSnapshotProvider.notifier).noteChange();
          debouncer.poke();
        case final LiveTaskChanged change:
          final shownBy = ref.read(tasksSnapshotProvider.notifier).noteChange();
          ref.read(highlightsProvider.notifier).queue(change, shownBy: shownBy);
          debouncer.poke(cap: change.replayed ? _replayCap : null);
        case null:
          break;
      }
    });
    return ServerLink.unknown;
  }

  /// Whether a resumed stream is not enough to trust what is shown. Losing the access to a
  /// project is no event of it, so with a project of someone else's it reloads anyway.
  bool _mayBeBehind() {
    final snapshot = ref.read(tasksSnapshotProvider.notifier);
    final projects = ref.read(tasksSnapshotProvider).value?.projects ?? const <ProjectSummary>[];
    return snapshot.isStale || projects.any((project) => project.role != Role.owner);
  }
}
