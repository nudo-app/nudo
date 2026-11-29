// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'subtasks_provider.dart';

// **************************************************************************
// RiverpodGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, type=warning
/// The subtasks of [parent], open and completed (`GET /tasks?parent_id=&status=all`), in the
/// TUI's order ([inSubtaskOrder]). Read again whenever the snapshot reloads (after every write, and when the
/// live stream reports a change), so that a subtask added or completed shows up.

@ProviderFor(subtasks)
final subtasksProvider = SubtasksFamily._();

/// The subtasks of [parent], open and completed (`GET /tasks?parent_id=&status=all`), in the
/// TUI's order ([inSubtaskOrder]). Read again whenever the snapshot reloads (after every write, and when the
/// live stream reports a change), so that a subtask added or completed shows up.

final class SubtasksProvider
    extends $FunctionalProvider<AsyncValue<List<Task>>, List<Task>, FutureOr<List<Task>>>
    with $FutureModifier<List<Task>>, $FutureProvider<List<Task>> {
  /// The subtasks of [parent], open and completed (`GET /tasks?parent_id=&status=all`), in the
  /// TUI's order ([inSubtaskOrder]). Read again whenever the snapshot reloads (after every write, and when the
  /// live stream reports a change), so that a subtask added or completed shows up.
  SubtasksProvider._({required SubtasksFamily super.from, required TaskId super.argument})
    : super(
        retry: noRetry,
        name: r'subtasksProvider',
        isAutoDispose: true,
        dependencies: null,
        $allTransitiveDependencies: null,
      );

  @override
  String debugGetCreateSourceHash() => _$subtasksHash();

  @override
  String toString() {
    return r'subtasksProvider'
        ''
        '($argument)';
  }

  @$internal
  @override
  $FutureProviderElement<List<Task>> $createElement($ProviderPointer pointer) =>
      $FutureProviderElement(pointer);

  @override
  FutureOr<List<Task>> create(Ref ref) {
    final argument = this.argument as TaskId;
    return subtasks(ref, argument);
  }

  @override
  bool operator ==(Object other) {
    return other is SubtasksProvider && other.argument == argument;
  }

  @override
  int get hashCode {
    return argument.hashCode;
  }
}

String _$subtasksHash() => r'6c5fc02940a5a1c0b47765bb7c0a212ba13720a1';

/// The subtasks of [parent], open and completed (`GET /tasks?parent_id=&status=all`), in the
/// TUI's order ([inSubtaskOrder]). Read again whenever the snapshot reloads (after every write, and when the
/// live stream reports a change), so that a subtask added or completed shows up.

final class SubtasksFamily extends $Family
    with $FunctionalFamilyOverride<FutureOr<List<Task>>, TaskId> {
  SubtasksFamily._()
    : super(
        retry: noRetry,
        name: r'subtasksProvider',
        dependencies: null,
        $allTransitiveDependencies: null,
        isAutoDispose: true,
      );

  /// The subtasks of [parent], open and completed (`GET /tasks?parent_id=&status=all`), in the
  /// TUI's order ([inSubtaskOrder]). Read again whenever the snapshot reloads (after every write, and when the
  /// live stream reports a change), so that a subtask added or completed shows up.

  SubtasksProvider call(TaskId parent) => SubtasksProvider._(argument: parent, from: this);

  @override
  String toString() => r'subtasksProvider';
}
