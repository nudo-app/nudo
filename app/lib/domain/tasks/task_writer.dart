import 'package:nudo/domain/providers/nudo_client_provider.dart';
import 'package:nudo/domain/providers/tasks_snapshot.dart';
import 'package:nudo/domain/tasks/pending_writes_provider.dart';
import 'package:nudo/services/error_wire.dart';
import 'package:nudo_api/nudo_api.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';
import 'package:uuid/uuid.dart';

part 'task_writer.g.dart';

/// The single point through which the app writes tasks. Every write (add and complete today;
/// edit and delete in the next tasks) is a method here, so that the offline outbox can
/// replace the implementation and nothing else. A new write is a method that calls `_write`
/// with its request, never a second path to the server.
///
/// A write waits for the server (ADR 0026): it keeps the id of the task in
/// [pendingWritesProvider] while the request is on its way, applies nothing from the response
/// and, once the server has accepted it, reloads the snapshot with `reloadTasks()`. A failure
/// is thrown as it came (a `NudoApiException`, for `errorMessage`) and reloads nothing, except
/// when the server says that what the app has is out of date (another session deleted the task,
/// or changed the notes being saved): then the snapshot is reloaded so that the view shows
/// what there is, and the failure is still thrown.
@Riverpod(keepAlive: true)
class TaskWriter extends _$TaskWriter {
  @override
  void build() {}

  /// Creates [task] with an id chosen here, a UUID v7, whatever `task.id` held, so that
  /// repeating the request cannot create a second task (ADR 0068). The server answers 201,
  /// or 200 if it already has that id; both are a success. Returns the id.
  Future<TaskId> add(NewTask task) async {
    final id = TaskId(const Uuid().v7());
    await _write(id, (api) => api.addTask(task.copyWith(id: id)));
    return id;
  }

  /// Completes the task [id]: now, or at [at] when given (what undoing a reopen uses, to
  /// restore the time the task had). The server keeps the first time if the task was already
  /// completed, and leaves its subtasks as they are.
  Future<void> complete(TaskId id, {DateTime? at}) =>
      _write(id, (api) => api.complete(id, Completion(completedAt: at)));

  /// Reopens the task [id].
  Future<void> uncomplete(TaskId id) => _write(id, (api) => api.uncomplete(id));

  /// Applies [patch] to the task [id]. The patch carries only what changes; the server
  /// leaves every other field as it is, so the last writer of a field wins, unless the patch
  /// sets a condition (`ifNotesHash`). Returns the task as the server left it.
  Future<Task> edit(TaskId id, TaskPatch patch) =>
      _write(id, (api) => api.editTask(id.value, patch));

  /// Adds [comment] to the task [id]. A reply to the last open question of a task in
  /// `needs-input` makes the server move it back to `open`.
  Future<void> addComment(TaskId id, AddComment comment) =>
      _write(id, (api) => api.addComment(id.value, comment));

  /// Moves the task [id] to the trash; the server deletes its subtasks with it (ADR 0025).
  Future<void> delete(TaskId id) => _write(id, (api) => api.deleteTask(id));

  /// Takes the task [id] out of the trash. [id] must be the full id, not an abbreviation. It
  /// fails with `not_found` if the task was purged meanwhile.
  Future<void> restore(TaskId id) => _write(id, (api) => api.restore(id));

  /// Makes the task [id] wait for [dependsOn]. The write is of the task that waits. It
  /// fails with `dependency_cycle` if [dependsOn] already waits for [id].
  Future<void> addDependency(TaskId id, TaskId dependsOn) =>
      _write(id, (api) => api.addDependency(id, AddDependency(dependsOn: dependsOn.value)));

  /// The task [id] stops waiting for [dependsOn].
  Future<void> removeDependency(TaskId id, TaskId dependsOn) =>
      _write(id, (api) => api.removeDependency(id, dependsOn));

  /// The inbox, where a task goes when the view has no project of its own.
  Future<ProjectId> inbox() async {
    final snapshot = ref.read(tasksSnapshotProvider).value;
    for (final project in snapshot?.projects ?? const <ProjectSummary>[]) {
      if (project.kind == ProjectKind.inbox) return project.id;
    }
    return (await ref.read(nudoClientProvider).api.inbox()).id;
  }

  /// Runs [request] for the task [id]: marks it pending, and reloads when the request
  /// succeeds (or fails with `not_found` or `notes_changed`). The writes use this.
  Future<T> _write<T>(TaskId id, Future<T> Function(NudoApi api) request) async {
    final pending = ref.read(pendingWritesProvider.notifier);
    pending.begin(id);
    final T result;
    try {
      result = await request(ref.read(nudoClientProvider).api);
    } on NudoApiException catch (error) {
      final code = ErrorCode.parse(error.body?.code);
      if (code == ErrorCode.notFound || code == ErrorCode.notesChanged) {
        await ref.read(tasksSnapshotProvider.notifier).reloadTasks();
      }
      rethrow;
    } finally {
      pending.end(id);
    }
    await ref.read(tasksSnapshotProvider.notifier).reloadTasks();
    return result;
  }
}
