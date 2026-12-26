// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'subtasks_provider.dart';

// **************************************************************************
// RiverpodGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, type=warning
/// The subtree of [parent], open and completed (`GET /tasks?parent_id=&descendants=true
/// &status=all`; a server before API level 24 gives the direct subtasks only). Read again
/// whenever the snapshot reloads (after every write, and when the live stream reports a
/// change), so that a subtask added or completed shows up.

@ProviderFor(subtasks)
final subtasksProvider = SubtasksFamily._();

/// The subtree of [parent], open and completed (`GET /tasks?parent_id=&descendants=true
/// &status=all`; a server before API level 24 gives the direct subtasks only). Read again
/// whenever the snapshot reloads (after every write, and when the live stream reports a
/// change), so that a subtask added or completed shows up.

final class SubtasksProvider
    extends $FunctionalProvider<AsyncValue<Subtree>, Subtree, FutureOr<Subtree>>
    with $FutureModifier<Subtree>, $FutureProvider<Subtree> {
  /// The subtree of [parent], open and completed (`GET /tasks?parent_id=&descendants=true
  /// &status=all`; a server before API level 24 gives the direct subtasks only). Read again
  /// whenever the snapshot reloads (after every write, and when the live stream reports a
  /// change), so that a subtask added or completed shows up.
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
  $FutureProviderElement<Subtree> $createElement($ProviderPointer pointer) =>
      $FutureProviderElement(pointer);

  @override
  FutureOr<Subtree> create(Ref ref) {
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

String _$subtasksHash() => r'88fc339387007f70bc5d2dbb8f3fa213586a241e';

/// The subtree of [parent], open and completed (`GET /tasks?parent_id=&descendants=true
/// &status=all`; a server before API level 24 gives the direct subtasks only). Read again
/// whenever the snapshot reloads (after every write, and when the live stream reports a
/// change), so that a subtask added or completed shows up.

final class SubtasksFamily extends $Family
    with $FunctionalFamilyOverride<FutureOr<Subtree>, TaskId> {
  SubtasksFamily._()
    : super(
        retry: noRetry,
        name: r'subtasksProvider',
        dependencies: null,
        $allTransitiveDependencies: null,
        isAutoDispose: true,
      );

  /// The subtree of [parent], open and completed (`GET /tasks?parent_id=&descendants=true
  /// &status=all`; a server before API level 24 gives the direct subtasks only). Read again
  /// whenever the snapshot reloads (after every write, and when the live stream reports a
  /// change), so that a subtask added or completed shows up.

  SubtasksProvider call(TaskId parent) => SubtasksProvider._(argument: parent, from: this);

  @override
  String toString() => r'subtasksProvider';
}
