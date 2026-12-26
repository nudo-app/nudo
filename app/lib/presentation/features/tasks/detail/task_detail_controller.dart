import 'package:nudo/domain/providers/no_retry.dart';
import 'package:nudo/domain/providers/nudo_client_provider.dart';
import 'package:nudo/domain/providers/tasks_snapshot.dart';
import 'package:nudo/domain/tasks/due_patch.dart';
import 'package:nudo/domain/tasks/task_writer.dart';
import 'package:nudo/services/error_wire.dart';
import 'package:nudo_api/nudo_api.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

part 'task_detail_controller.g.dart';

/// The task [id] as the server has it (`GET /tasks/{id}`, so a task that the views do not
/// list, such as an old completed one, opens too), read again whenever the snapshot reloads:
/// after every write and when the live stream reports a change. Writes go through
/// [TaskWriter], never from here.
///
/// If the task is gone the state is a `not_found` failure (see [isTaskGone]).
@Riverpod(retry: noRetry)
class TaskDetailController extends _$TaskDetailController {
  @override
  Future<Task> build(TaskId id) {
    // Kept in fields: the fields save through this after the page is closed, when `ref` can
    // no longer be used.
    _writer = ref.watch(taskWriterProvider.notifier);
    _client = ref.watch(nudoClientProvider);
    ref.listen(tasksSnapshotProvider, (previous, next) {
      // A reload goes loading, then data (a new object); only the data is a reason to read.
      if (next.hasValue && !next.isLoading && !identical(previous?.value, next.value)) {
        ref.invalidateSelf();
      }
    });
    return read();
  }

  late TaskWriter _writer;
  late NudoClient _client;

  /// The task as the server has it now.
  Future<Task> read() => _client.api.task(id.value);

  /// Set while the task is being deleted: the edits that the sections save when they lose the
  /// focus (the page closing does it) belong to a task that is going away, and are dropped.
  bool deleting = false;

  /// Saves [title] unless it is empty once trimmed. Returns false if the edit was discarded
  /// because the task is being deleted. Throws what the write throws (for `errorMessage`).
  Future<bool> save({required String title}) async {
    final newTitle = title.trim();
    if (deleting) return false;
    if (newTitle.isNotEmpty) await _writer.edit(id, TaskPatch(title: newTitle));
    return true;
  }

  /// Saves [notes], written over the notes whose hash is [base]: the server refuses them
  /// with `notes_changed` if it has other notes by now (see [isNotesConflict]). With
  /// [continuesEdit] they replace the ones an earlier save of the same edit wrote, without
  /// another version of the notes. Returns the task with the saved notes, or `null` if the
  /// edit was discarded because the task is being deleted. Throws what the write throws.
  Future<Task?> saveNotes(String notes, {required String base, bool continuesEdit = false}) async {
    if (deleting) return null;
    return _writer.edit(
      id,
      TaskPatch(notesMd: notes, ifNotesHash: base, continuesEdit: continuesEdit),
    );
  }

  /// Saves [change] of the due date or time, unless it changes nothing from [date] and [time],
  /// what the task had when the person opened the due sheet. Returns the saved task, or `null`
  /// if nothing was written: nothing to change, or the task is being deleted. Throws what the
  /// write throws.
  Future<Task?> saveDue(
    DueChange change, {
    required LocalDate? date,
    required LocalTime? time,
  }) async {
    final patch = dueDiff(change, date: date, time: time);
    if (deleting || patch == null) return null;
    return ref.read(taskWriterProvider.notifier).edit(id, patch);
  }
}

/// Whether [error] says that the task does not exist (another session deleted it).
bool isTaskGone(Object error) =>
    error is NudoApiException && ErrorCode.parse(error.body?.code) == ErrorCode.notFound;

/// Whether [error] says that the notes are not the ones the edit started from.
bool isNotesConflict(Object error) =>
    error is NudoApiException && ErrorCode.parse(error.body?.code) == ErrorCode.notesChanged;

/// Whether the write that threw [error] may have been applied: the server did not say that
/// it refused it.
bool isResultUnknown(Object error) =>
    error is! NudoApiException ||
    switch (error.kind) {
      NudoApiExceptionKind.invalid ||
      NudoApiExceptionKind.conflict ||
      NudoApiExceptionKind.notFound ||
      NudoApiExceptionKind.unauthorized ||
      NudoApiExceptionKind.sessionRevoked ||
      NudoApiExceptionKind.forbidden ||
      NudoApiExceptionKind.tooManyAttempts ||
      NudoApiExceptionKind.serverTooOld => false,
      _ => true,
    };
