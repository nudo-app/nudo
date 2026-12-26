// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'tasks_snapshot.dart';

// **************************************************************************
// RiverpodGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, type=warning
/// The one snapshot of the server that every view reads (ADR 0026): a full reload, the same
/// as the TUI's, and no optimistic updates. Writes call [reloadTasks] after the server
/// answers, and so does the live stream when someone else changes something.
///
/// The pages that show it keep it alive. Unpairing removes them all, and with them the
/// tasks: kept alive, it would show them over the next server while that one loads.

@ProviderFor(TasksSnapshot)
final tasksSnapshotProvider = TasksSnapshotProvider._();

/// The one snapshot of the server that every view reads (ADR 0026): a full reload, the same
/// as the TUI's, and no optimistic updates. Writes call [reloadTasks] after the server
/// answers, and so does the live stream when someone else changes something.
///
/// The pages that show it keep it alive. Unpairing removes them all, and with them the
/// tasks: kept alive, it would show them over the next server while that one loads.
final class TasksSnapshotProvider extends $AsyncNotifierProvider<TasksSnapshot, TasksData> {
  /// The one snapshot of the server that every view reads (ADR 0026): a full reload, the same
  /// as the TUI's, and no optimistic updates. Writes call [reloadTasks] after the server
  /// answers, and so does the live stream when someone else changes something.
  ///
  /// The pages that show it keep it alive. Unpairing removes them all, and with them the
  /// tasks: kept alive, it would show them over the next server while that one loads.
  TasksSnapshotProvider._()
    : super(
        from: null,
        argument: null,
        retry: noRetry,
        name: r'tasksSnapshotProvider',
        isAutoDispose: true,
        dependencies: null,
        $allTransitiveDependencies: null,
      );

  @override
  String debugGetCreateSourceHash() => _$tasksSnapshotHash();

  @$internal
  @override
  TasksSnapshot create() => TasksSnapshot();
}

String _$tasksSnapshotHash() => r'8199168fd31e434cc2d74521281c8b7978edaa80';

/// The one snapshot of the server that every view reads (ADR 0026): a full reload, the same
/// as the TUI's, and no optimistic updates. Writes call [reloadTasks] after the server
/// answers, and so does the live stream when someone else changes something.
///
/// The pages that show it keep it alive. Unpairing removes them all, and with them the
/// tasks: kept alive, it would show them over the next server while that one loads.

abstract class _$TasksSnapshot extends $AsyncNotifier<TasksData> {
  core.FutureOr<TasksData> build();
  @$mustCallSuper
  @override
  WhenComplete runBuild() {
    final ref = this.ref as $Ref<AsyncValue<TasksData>, TasksData>;
    final element =
        ref.element
            as $ClassProviderElement<
              AnyNotifier<AsyncValue<TasksData>, TasksData>,
              AsyncValue<TasksData>,
              Object?,
              Object?
            >;
    return element.handleCreate(ref, build);
  }
}
