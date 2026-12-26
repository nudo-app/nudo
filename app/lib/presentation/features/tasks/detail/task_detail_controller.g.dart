// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'task_detail_controller.dart';

// **************************************************************************
// RiverpodGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, type=warning
/// The task [id] as the server has it (`GET /tasks/{id}`, so a task that the views do not
/// list, such as an old completed one, opens too), read again whenever the snapshot reloads:
/// after every write and when the live stream reports a change. Writes go through
/// [TaskWriter], never from here.
///
/// If the task is gone the state is a `not_found` failure (see [isTaskGone]).

@ProviderFor(TaskDetailController)
final taskDetailControllerProvider = TaskDetailControllerFamily._();

/// The task [id] as the server has it (`GET /tasks/{id}`, so a task that the views do not
/// list, such as an old completed one, opens too), read again whenever the snapshot reloads:
/// after every write and when the live stream reports a change. Writes go through
/// [TaskWriter], never from here.
///
/// If the task is gone the state is a `not_found` failure (see [isTaskGone]).
final class TaskDetailControllerProvider
    extends $AsyncNotifierProvider<TaskDetailController, Task> {
  /// The task [id] as the server has it (`GET /tasks/{id}`, so a task that the views do not
  /// list, such as an old completed one, opens too), read again whenever the snapshot reloads:
  /// after every write and when the live stream reports a change. Writes go through
  /// [TaskWriter], never from here.
  ///
  /// If the task is gone the state is a `not_found` failure (see [isTaskGone]).
  TaskDetailControllerProvider._({
    required TaskDetailControllerFamily super.from,
    required TaskId super.argument,
  }) : super(
         retry: noRetry,
         name: r'taskDetailControllerProvider',
         isAutoDispose: true,
         dependencies: null,
         $allTransitiveDependencies: null,
       );

  @override
  String debugGetCreateSourceHash() => _$taskDetailControllerHash();

  @override
  String toString() {
    return r'taskDetailControllerProvider'
        ''
        '($argument)';
  }

  @$internal
  @override
  TaskDetailController create() => TaskDetailController();

  @override
  bool operator ==(Object other) {
    return other is TaskDetailControllerProvider && other.argument == argument;
  }

  @override
  int get hashCode {
    return argument.hashCode;
  }
}

String _$taskDetailControllerHash() => r'3d6b60691f2356acd6d25dddf5e89116309d3fd4';

/// The task [id] as the server has it (`GET /tasks/{id}`, so a task that the views do not
/// list, such as an old completed one, opens too), read again whenever the snapshot reloads:
/// after every write and when the live stream reports a change. Writes go through
/// [TaskWriter], never from here.
///
/// If the task is gone the state is a `not_found` failure (see [isTaskGone]).

final class TaskDetailControllerFamily extends $Family
    with
        $ClassFamilyOverride<TaskDetailController, AsyncValue<Task>, Task, FutureOr<Task>, TaskId> {
  TaskDetailControllerFamily._()
    : super(
        retry: noRetry,
        name: r'taskDetailControllerProvider',
        dependencies: null,
        $allTransitiveDependencies: null,
        isAutoDispose: true,
      );

  /// The task [id] as the server has it (`GET /tasks/{id}`, so a task that the views do not
  /// list, such as an old completed one, opens too), read again whenever the snapshot reloads:
  /// after every write and when the live stream reports a change. Writes go through
  /// [TaskWriter], never from here.
  ///
  /// If the task is gone the state is a `not_found` failure (see [isTaskGone]).

  TaskDetailControllerProvider call(TaskId id) =>
      TaskDetailControllerProvider._(argument: id, from: this);

  @override
  String toString() => r'taskDetailControllerProvider';
}

/// The task [id] as the server has it (`GET /tasks/{id}`, so a task that the views do not
/// list, such as an old completed one, opens too), read again whenever the snapshot reloads:
/// after every write and when the live stream reports a change. Writes go through
/// [TaskWriter], never from here.
///
/// If the task is gone the state is a `not_found` failure (see [isTaskGone]).

abstract class _$TaskDetailController extends $AsyncNotifier<Task> {
  late final _$args = ref.$arg as TaskId;
  TaskId get id => _$args;

  FutureOr<Task> build(TaskId id);
  @$mustCallSuper
  @override
  WhenComplete runBuild() {
    final ref = this.ref as $Ref<AsyncValue<Task>, Task>;
    final element =
        ref.element
            as $ClassProviderElement<
              AnyNotifier<AsyncValue<Task>, Task>,
              AsyncValue<Task>,
              Object?,
              Object?
            >;
    return element.handleCreate(ref, () => build(_$args));
  }
}
