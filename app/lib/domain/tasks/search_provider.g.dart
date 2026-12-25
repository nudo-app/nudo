// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'search_provider.dart';

// **************************************************************************
// RiverpodGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, type=warning
/// What the server finds for [query] (`GET /search`), open and completed, in [project] or
/// everywhere when it is `null`. It asks again whenever the snapshot reloads, as
/// `TaskDetailController` does. Each query has its own state, so a late answer to an old one
/// never replaces that of the current one.

@ProviderFor(taskSearch)
final taskSearchProvider = TaskSearchFamily._();

/// What the server finds for [query] (`GET /search`), open and completed, in [project] or
/// everywhere when it is `null`. It asks again whenever the snapshot reloads, as
/// `TaskDetailController` does. Each query has its own state, so a late answer to an old one
/// never replaces that of the current one.

final class TaskSearchProvider
    extends
        $FunctionalProvider<AsyncValue<List<SearchHit>>, List<SearchHit>, FutureOr<List<SearchHit>>>
    with $FutureModifier<List<SearchHit>>, $FutureProvider<List<SearchHit>> {
  /// What the server finds for [query] (`GET /search`), open and completed, in [project] or
  /// everywhere when it is `null`. It asks again whenever the snapshot reloads, as
  /// `TaskDetailController` does. Each query has its own state, so a late answer to an old one
  /// never replaces that of the current one.
  TaskSearchProvider._({
    required TaskSearchFamily super.from,
    required (String, ProjectId?) super.argument,
  }) : super(
         retry: noRetry,
         name: r'taskSearchProvider',
         isAutoDispose: true,
         dependencies: null,
         $allTransitiveDependencies: null,
       );

  @override
  String debugGetCreateSourceHash() => _$taskSearchHash();

  @override
  String toString() {
    return r'taskSearchProvider'
        ''
        '$argument';
  }

  @$internal
  @override
  $FutureProviderElement<List<SearchHit>> $createElement($ProviderPointer pointer) =>
      $FutureProviderElement(pointer);

  @override
  FutureOr<List<SearchHit>> create(Ref ref) {
    final argument = this.argument as (String, ProjectId?);
    return taskSearch(ref, argument.$1, argument.$2);
  }

  @override
  bool operator ==(Object other) {
    return other is TaskSearchProvider && other.argument == argument;
  }

  @override
  int get hashCode {
    return argument.hashCode;
  }
}

String _$taskSearchHash() => r'9ebd38c3d4b561aa2a75e6f8fe8f6317cdbcff87';

/// What the server finds for [query] (`GET /search`), open and completed, in [project] or
/// everywhere when it is `null`. It asks again whenever the snapshot reloads, as
/// `TaskDetailController` does. Each query has its own state, so a late answer to an old one
/// never replaces that of the current one.

final class TaskSearchFamily extends $Family
    with $FunctionalFamilyOverride<FutureOr<List<SearchHit>>, (String, ProjectId?)> {
  TaskSearchFamily._()
    : super(
        retry: noRetry,
        name: r'taskSearchProvider',
        dependencies: null,
        $allTransitiveDependencies: null,
        isAutoDispose: true,
      );

  /// What the server finds for [query] (`GET /search`), open and completed, in [project] or
  /// everywhere when it is `null`. It asks again whenever the snapshot reloads, as
  /// `TaskDetailController` does. Each query has its own state, so a late answer to an old one
  /// never replaces that of the current one.

  TaskSearchProvider call(String query, ProjectId? project) =>
      TaskSearchProvider._(argument: (query, project), from: this);

  @override
  String toString() => r'taskSearchProvider';
}
