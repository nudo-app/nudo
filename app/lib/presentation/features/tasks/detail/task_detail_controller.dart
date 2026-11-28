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
    ref.listen(tasksSnapshotProvider, (previous, next) {
      // A reload goes loading, then data (a new object); only the data is a reason to read.
      if (next.hasValue && !next.isLoading && !identical(previous?.value, next.value)) {
        ref.invalidateSelf();
      }
    });
    return ref.watch(nudoClientProvider).api.task(id.value);
  }

  /// Set while the task is being deleted: the edits that the sections save when they lose the
  /// focus (the page closing does it) belong to a task that is going away, and are dropped.
  bool deleting = false;

  /// Saves the fields that differ from the task: the patch carries only those. A title that
  /// is empty once trimmed is not saved. Returns false if the edit was discarded because the
  /// task is being deleted, so the caller can show what the task has. Throws what the write
  /// throws (for `errorMessage`).
  Future<bool> save({String? title, String? notes}) async {
    final task = state.value;
    if (deleting) return false;
    if (task == null) return true;
    final newTitle = title?.trim();
    final patch = TaskPatch(
      title: newTitle != null && newTitle.isNotEmpty && newTitle != task.title ? newTitle : null,
      notesMd: notes != null && notes != task.notesMd ? notes : null,
    );
    if (patch.title == null && patch.notesMd == null) return true;
    await ref.read(taskWriterProvider.notifier).edit(id, patch);
    return true;
  }

  /// Saves [change] of the due date or time, unless it changes nothing from [date] and [time],
  /// what the task had when the person opened the due sheet. Returns false if the edit was
  /// discarded because the task is being deleted. Throws what the write throws.
  Future<bool> saveDue(
    DueChange change, {
    required LocalDate? date,
    required LocalTime? time,
  }) async {
    final patch = dueDiff(change, date: date, time: time);
    if (deleting) return false;
    if (patch == null) return true;
    await ref.read(taskWriterProvider.notifier).edit(id, patch);
    return true;
  }
}

/// Whether [error] says that the task does not exist (another session deleted it).
bool isTaskGone(Object error) =>
    error is NudoApiException && ErrorCode.parse(error.body?.code) == ErrorCode.notFound;
