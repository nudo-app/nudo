import 'package:nudo/domain/providers/highlights_provider.dart';
import 'package:nudo/domain/providers/live_sync.dart';
import 'package:nudo/domain/providers/nudo_client_provider.dart';
import 'package:nudo/domain/providers/run_answer.dart';
import 'package:nudo/domain/providers/tasks_snapshot.dart';
import 'package:nudo/domain/providers/view_settings_provider.dart';
import 'package:nudo/domain/result_unknown.dart';
import 'package:nudo/domain/tasks/pending_writes_provider.dart';
import 'package:nudo/domain/tasks/undo.dart';
import 'package:nudo/services/error_wire.dart';
import 'package:nudo_api/nudo_api.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';
import 'package:uuid/uuid.dart';

part 'task_writer.g.dart';

/// What [TaskWriter.many] wrote: the tasks done, in order, each with the task the server
/// answered when there is one, and the failure that stopped the rest.
typedef ManyWritten = ({Map<TaskId, Task?> done, Object? error});

/// An undo of several changes that did not revert them all: [done] of [total] were, and
/// [error] is the reason for the rest.
final class PartialUndo implements Exception {
  const PartialUndo(this.done, this.total, this.error);

  final int done;
  final int total;
  final Object error;
}

/// Why a move could not be undone although the task is still there: the project or the parent
/// it was moved out of no longer exists.
class FormerPlaceGone implements Exception {
  const FormerPlaceGone();
}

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
  Future<Task> edit(TaskId id, TaskPatch patch) async {
    final task = await _write(id, (api) => api.editTask(id.value, patch));
    if (patch.parentId case SetValue(:final value)) await _unfold(value);
    return task;
  }

  /// Places the task [id] right after or right before one of its siblings.
  Future<void> reorder(TaskId id, ReorderRequest request) =>
      _write(id, (api) => api.reorder(id, request));

  /// Adds [comment] to the task [id]. A reply to the last open question of a task in
  /// `needs-input` makes the server move it back to `open`.
  Future<void> addComment(TaskId id, AddComment comment) =>
      _write(id, (api) => api.addComment(id.value, comment));

  /// Replaces the text of [comment], one of the task [id].
  Future<void> editComment(TaskId id, CommentId comment, String body) =>
      _write(id, (api) => api.editComment(comment, EditComment(bodyMd: body)));

  /// Deletes [comment], one of the task [id], for good. Deleting the answer to a question
  /// reopens it, and the server moves the task back to `needs-input`.
  Future<void> deleteComment(TaskId id, CommentId comment) =>
      _write(id, (api) => api.deleteComment(comment));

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

  /// Sends [request] for each of [ids], one by one and in that order: the server has no bulk
  /// routes. The first failure stops the rest, and the snapshot is reloaded once. All are
  /// pending until that reload has ended, so that nothing acts again on rows that are about
  /// to change. It does not throw: what was done stays done, and the caller has to say so.
  Future<ManyWritten> many(
    List<TaskId> ids,
    Future<Task?> Function(NudoApi api, TaskId id) request,
  ) async {
    final done = <TaskId, Task?>{};
    try {
      await _writeAll(
        {...ids},
        (api) async {
          for (final id in ids) {
            done[id] = await request(api, id);
          }
        },
        changed: () => done.isNotEmpty,
        written: () => done.keys.toSet(),
        pendingOnReload: true,
      );
    } on Object catch (error) {
      return (done: done, error: error);
    }
    return (done: done, error: null);
  }

  /// [many] of edits: sends each task of [patches] its own, in that order, and unfolds the
  /// parents that tasks were moved under.
  Future<ManyWritten> editMany(Map<TaskId, TaskPatch> patches) async {
    final written = await many([
      ...patches.keys,
    ], (api, id) => api.editTask(id.value, patches[id]!));
    final parents = <TaskId>{};
    for (final id in written.done.keys) {
      if (patches[id]!.parentId case SetValue(:final value)) parents.add(value);
    }
    for (final parent in parents) {
      await _unfold(parent);
    }
    return written;
  }

  /// Reverts [undo], writing only the field it names. An [UndoMany] goes in the order in
  /// which its changes were made and reloads once; repeating it does no harm. What no longer
  /// exists is passed over (the task, the place a move left, which is a [FormerPlaceGone], or
  /// a label), so that it does not keep the rest from coming back, and any other failure stops
  /// the rest. With more than one change, a failure is thrown as a [PartialUndo].
  Future<void> undo(Undo undo) {
    final entries = _flatten(undo).toList();
    final several = entries.length > 1;
    var reverted = 0;
    final written = <TaskId>{};
    Object? gone;
    return _writeAll(
      {for (final entry in entries) _taskOf(entry)},
      (api) async {
        for (final entry in entries) {
          try {
            gone = await _revert(api, entry, labelByLabel: several) ?? gone;
            reverted++;
            written.add(_taskOf(entry));
          } on Object catch (error) {
            final notFound = _isNotFound(error);
            final placeGone =
                notFound &&
                (entry is UndoMoved || entry is UndoReparented) &&
                await _isThere(api, _taskOf(entry));
            if (placeGone) gone = const FormerPlaceGone();
            if (!several) {
              if (placeGone) throw const FormerPlaceGone();
              rethrow;
            }
            if (!notFound) throw PartialUndo(reverted, entries.length, error);
            if (!placeGone) gone = error;
          }
        }
        if (gone case final error?) throw PartialUndo(reverted, entries.length, error);
      },
      // What was reverted before a failure is already on the server.
      changed: () => reverted > 0 || gone != null,
      written: () => written,
    );
  }

  static bool _isNotFound(Object error) =>
      error is NudoApiException && ErrorCode.parse(error.body?.code) == ErrorCode.notFound;

  static Iterable<Undo> _flatten(Undo undo) =>
      undo is UndoMany ? undo.entries.expand(_flatten) : [undo];

  static TaskId _taskOf(Undo undo) => switch (undo) {
    UndoDone(:final id) ||
    UndoDeleted(:final id) ||
    UndoMoved(:final id) ||
    UndoReparented(:final id) ||
    UndoDue(:final id) ||
    UndoLabels(:final id) => id,
    UndoMany() => throw StateError('an UndoMany is flattened before'),
  };

  /// Reverts one change. With [labelByLabel], labels that fail because one of them no longer
  /// exists are sent one by one: if any of them comes back, the change counts as reverted and
  /// the failure is returned.
  Future<Object?> _revert(NudoApi api, Undo undo, {required bool labelByLabel}) async {
    Future<void> patch(TaskId id, TaskPatch patch) => api.editTask(id.value, patch);
    switch (undo) {
      case UndoDone(:final id, :final completedAt?):
        await api.complete(id, Completion(completedAt: completedAt));
      case UndoDone(:final id):
        await api.uncomplete(id);
      case UndoDeleted(:final id):
        await _restoreIfDeleted(api, id);
      case UndoMoved(:final id, :final project):
        await patch(id, TaskPatch(projectId: project));
      case UndoReparented(:final id, :final parent):
        await patch(
          id,
          TaskPatch(parentId: parent == null ? const Patch.clear() : Patch.set(parent)),
        );
        if (parent != null) await _unfold(parent);
      case UndoDue(:final id, :final date, :final time):
        await patch(
          id,
          TaskPatch(
            dueDate: date == null ? const Patch.clear() : Patch.set(date),
            dueTime: time == null ? const Patch.clear() : Patch.set(time),
          ),
        );
      case UndoLabels(:final id, :final add, :final remove):
        try {
          await patch(id, TaskPatch(addLabels: add, removeLabels: remove));
        } on NudoApiException catch (error) {
          if (!labelByLabel || !_isNotFound(error) || add.length + remove.length < 2) rethrow;
          var back = 0;
          for (final one in [
            for (final name in add) TaskPatch(addLabels: [name]),
            for (final name in remove) TaskPatch(removeLabels: [name]),
          ]) {
            try {
              await patch(id, one);
              back++;
            } on NudoApiException catch (alone) {
              if (!_isNotFound(alone)) rethrow;
            }
          }
          if (back == 0) rethrow;
          return error;
        }
      case UndoMany():
        throw StateError('an UndoMany is flattened before');
    }
    return null;
  }

  /// Restores the task [id]. The server refuses to restore a task that is not deleted: that
  /// one is already as the undo wants it (restored elsewhere, or by an earlier try).
  Future<void> _restoreIfDeleted(NudoApi api, TaskId id) async {
    try {
      await api.restore(id);
    } on NudoApiException catch (error) {
      if (ErrorCode.parse(error.body?.code) != ErrorCode.invalid || !await _isThere(api, id)) {
        rethrow;
      }
    }
  }

  static Future<bool> _isThere(NudoApi api, TaskId id) async {
    try {
      return (await api.task(id.value)).deletedAt == null;
    } on NudoApiException {
      // The reason of the refusal says more than this one.
      return false;
    }
  }

  /// The inbox, where a task goes when the view has no project of its own.
  Future<ProjectId> inbox() => answerWhileMounted(ref, () async {
    final snapshot = ref.read(tasksSnapshotProvider).value;
    for (final project in snapshot?.projects ?? const <ProjectSummary>[]) {
      if (project.kind == ProjectKind.inbox) return project.id;
    }
    return (await ref.read(nudoClientProvider).api.inbox()).id;
  });

  /// Unfolds [parent], so that a task moved under it can be seen, as the TUI does.
  Future<void> _unfold(TaskId parent) => answerWhileMounted(ref, () async {
    // What is stored has to be read before it can be changed. Neither of the two fails when
    // the preferences do: the write is already on the server.
    await ref.read(viewSettingsControllerProvider.future);
    await ref.read(viewSettingsControllerProvider.notifier).unfold(parent);
  });

  /// Whether the live stream is open. Asking does not open it.
  bool _isListening() =>
      ref.read(connectionStateProvider.exists) &&
      ref.read(connectionStateProvider) == ServerLink.online;

  /// Runs [request] for the task [id]: marks it pending, and reloads when the request
  /// succeeds (or fails with `not_found` or `notes_changed`). The writes use this.
  Future<T> _write<T>(TaskId id, Future<T> Function(NudoApi api) request) =>
      _writeAll({id}, request);

  /// [_write] for a request that writes the tasks [ids]. A failure also reloads when
  /// [changed] says that part of the request was applied, and [written] then says which
  /// tasks it did write. The tasks stop being pending when
  /// the server answers, or once the reload has ended too with [pendingOnReload].
  Future<T> _writeAll<T>(
    Set<TaskId> ids,
    Future<T> Function(NudoApi api) request, {
    bool Function()? changed,
    Set<TaskId> Function()? written,
    bool pendingOnReload = false,
  }) => answerWhileMounted(ref, () async {
    final pending = ref.read(pendingWritesProvider.notifier);
    ids.forEach(pending.begin);
    // A write that ends with nothing listening comes back, when the stream resumes, as an
    // event that does not say whose it is. One ended while listening is not noted: if in
    // doubt it stands out, rather than hiding a change of someone else.
    void noteOwn(Set<TaskId> ids) {
      if (_isListening()) return;
      ids.forEach(ref.read(highlightsProvider.notifier).noteOwn);
    }

    final T result;
    var answered = false;
    try {
      result = await request(ref.read(nudoClientProvider).api);
      answered = true;
    } on Object catch (error) {
      if (written != null) noteOwn(written());
      // Without an answer it may have been applied, and its event, of this session, is
      // dropped: the next connection or return reloads.
      if (isResultUnknown(error)) ref.read(tasksSnapshotProvider.notifier).noteChange();
      final code = error is NudoApiException ? ErrorCode.parse(error.body?.code) : null;
      if (code == ErrorCode.notFound ||
          code == ErrorCode.notesChanged ||
          (changed?.call() ?? false)) {
        await ref.read(tasksSnapshotProvider.notifier).reloadTasks();
      }
      rethrow;
    } finally {
      if (!answered || !pendingOnReload) ids.forEach(pending.end);
    }
    noteOwn(written?.call() ?? ids);
    try {
      await ref.read(tasksSnapshotProvider.notifier).reloadTasks();
    } finally {
      if (pendingOnReload) ids.forEach(pending.end);
    }
    return result;
  });
}
