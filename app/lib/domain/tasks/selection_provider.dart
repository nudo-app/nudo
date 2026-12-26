import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:nudo/domain/last_view.dart';
import 'package:nudo/domain/providers/label_filter_provider.dart';
import 'package:nudo/domain/providers/view_settings_provider.dart';
import 'package:nudo_api/nudo_api.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

part 'selection_provider.g.dart';

/// The tasks marked in [view], or `null` outside the selection mode. It lives as long as the
/// page of the view. A change of what the view shows (label filter, completed tasks or factory
/// view) leaves the mode.
@riverpod
class Selection extends _$Selection {
  var _session = 0;

  @override
  Set<TaskId>? build(LastView view) {
    ref
      ..listen(labelFilterControllerProvider, (_, _) => leave())
      ..listen(
        viewSettingsControllerProvider.select(
          (settings) => (settings.value?.completed, settings.value?.factory),
        ),
        (_, _) => leave(),
      );
    return null;
  }

  /// Enters the mode with nothing marked.
  void enter() {
    _session++;
    state = const {};
  }

  /// Which time the mode was entered: what an action passes to [finish].
  int session() => _session;

  void leave() {
    // A write can end after the page is gone.
    if (ref.mounted) state = null;
  }

  /// Marks the task [id], or unmarks it.
  void toggle(TaskId id) {
    final marked = state;
    if (marked == null) return;
    state = marked.contains(id) ? marked.difference({id}) : {...marked, id};
  }

  /// Unmarks what is not in [shown], the tasks the list shows.
  void retain(Set<TaskId> shown) {
    final marked = ref.mounted ? state : null;
    if (marked == null || shown.containsAll(marked)) return;
    state = marked.intersection(shown);
  }

  /// Unmarks [ids], which an action has written. The rest stay marked.
  void unmark(Set<TaskId> ids) {
    final marked = ref.mounted ? state : null;
    if (marked != null) state = marked.difference(ids);
  }

  /// Ends an action that went well on [ids]: leaves the mode it started from, [session],
  /// unless something else was marked while it was being written. A mode entered since then
  /// stays.
  void finish(Set<TaskId> ids, int session) {
    final marked = ref.mounted ? state : null;
    if (marked == null) return;
    final others = marked.difference(ids);
    state = others.isEmpty && session == _session ? null : others;
  }
}
