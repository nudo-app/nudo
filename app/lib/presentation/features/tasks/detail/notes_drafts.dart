import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:nudo/domain/providers/app_startup_provider.dart';
import 'package:nudo_api/nudo_api.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

part 'notes_drafts.g.dart';

/// Notes written but not saved yet: [text], written over the notes [started], whose hash is
/// [base]. While [saving] the text is on its way to the server; [conflict] says that the
/// server refused it because its notes were others by then.
class NotesDraft {
  const NotesDraft({
    required this.text,
    required this.started,
    required this.base,
    this.saving = false,
    this.conflict = false,
  });

  final String text;
  final String started;
  final String base;
  final bool saving;
  final bool conflict;

  /// This draft once its save failed.
  NotesDraft failed({required bool conflict}) =>
      NotesDraft(text: text, started: started, base: base, conflict: conflict);
}

/// The notes drafts by task, so that what was written outlives the page it was written on:
/// a save may fail once the page is closed, and coming back to the task opens the field with
/// it. In memory only, and emptied when the pairing changes.
@Riverpod(keepAlive: true)
class NotesDrafts extends _$NotesDrafts {
  @override
  Map<TaskId, NotesDraft> build() {
    ref.watch(appStartupProvider.select((session) => session.value?.pairing));
    return const {};
  }

  void put(TaskId id, NotesDraft draft) => state = {...state, id: draft};

  void drop(TaskId id) {
    if (state.containsKey(id)) state = {...state}..remove(id);
  }
}
