import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:nudo/domain/providers/app_startup_provider.dart';
import 'package:nudo_api/nudo_api.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

part 'title_drafts.g.dart';

/// What was typed in a title and is not saved yet, by task, so that it outlives the page: a
/// save may fail once it is closed, and coming back to the task shows the text. In memory
/// only, and emptied when the pairing changes, like the drafts of the notes.
@Riverpod(keepAlive: true)
class TitleDrafts extends _$TitleDrafts {
  @override
  Map<TaskId, String> build() {
    ref.watch(appStartupProvider.select((session) => session.value?.pairing));
    return const {};
  }

  void put(TaskId id, String text) => state = {...state, id: text};

  void drop(TaskId id) {
    if (state.containsKey(id)) state = {...state}..remove(id);
  }
}
