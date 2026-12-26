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

@ProviderFor(TasksSnapshot)
final tasksSnapshotProvider = TasksSnapshotProvider._();

/// The one snapshot of the server that every view reads (ADR 0026): a full reload, the same
/// as the TUI's, and no optimistic updates. Writes call [reloadTasks] after the server
/// answers, and so does the live stream when someone else changes something.
final class TasksSnapshotProvider extends $AsyncNotifierProvider<TasksSnapshot, TasksData> {
  /// The one snapshot of the server that every view reads (ADR 0026): a full reload, the same
  /// as the TUI's, and no optimistic updates. Writes call [reloadTasks] after the server
  /// answers, and so does the live stream when someone else changes something.
  TasksSnapshotProvider._()
    : super(
        from: null,
        argument: null,
        retry: noRetry,
        name: r'tasksSnapshotProvider',
        isAutoDispose: false,
        dependencies: null,
        $allTransitiveDependencies: null,
      );

  @override
  String debugGetCreateSourceHash() => _$tasksSnapshotHash();

  @$internal
  @override
  TasksSnapshot create() => TasksSnapshot();
}

String _$tasksSnapshotHash() => r'f36b4d5cd4c450afcd3e4fe71fb1cef7d6a41c14';

/// The one snapshot of the server that every view reads (ADR 0026): a full reload, the same
/// as the TUI's, and no optimistic updates. Writes call [reloadTasks] after the server
/// answers, and so does the live stream when someone else changes something.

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
