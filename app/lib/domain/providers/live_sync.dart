import 'package:nudo/domain/providers/app_startup_provider.dart';
import 'package:nudo/domain/providers/highlights_provider.dart';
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

/// Follows [liveEventsProvider]: any change reloads the snapshot (debounced), the tasks it
/// names are queued to stand out, and the connection state follows the stream. The stream
/// reconnects by itself; this closes it with [liveActiveProvider], and opening it again
/// reloads, as every connection starts with a change.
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
        case LiveConnected():
          state = ServerLink.online;
        case LiveDisconnected():
          state = ServerLink.offline;
        case LiveChanged():
          debouncer.poke();
        case final LiveTaskChanged change:
          final started = ref.read(tasksSnapshotProvider.notifier).startedGeneration;
          ref.read(highlightsProvider.notifier).queue(change, shownBy: started + 1);
          debouncer.poke();
        case null:
          break;
      }
    });
    return ServerLink.unknown;
  }
}
