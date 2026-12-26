// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'older_completed_provider.dart';

// **************************************************************************
// RiverpodGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, type=warning
/// How many older completed tasks of [project] (`null` for every project) are asked for.

@ProviderFor(OlderCompletedLimit)
final olderCompletedLimitProvider = OlderCompletedLimitFamily._();

/// How many older completed tasks of [project] (`null` for every project) are asked for.
final class OlderCompletedLimitProvider extends $NotifierProvider<OlderCompletedLimit, int> {
  /// How many older completed tasks of [project] (`null` for every project) are asked for.
  OlderCompletedLimitProvider._({
    required OlderCompletedLimitFamily super.from,
    required ProjectId? super.argument,
  }) : super(
         retry: null,
         name: r'olderCompletedLimitProvider',
         isAutoDispose: true,
         dependencies: null,
         $allTransitiveDependencies: null,
       );

  @override
  String debugGetCreateSourceHash() => _$olderCompletedLimitHash();

  @override
  String toString() {
    return r'olderCompletedLimitProvider'
        ''
        '($argument)';
  }

  @$internal
  @override
  OlderCompletedLimit create() => OlderCompletedLimit();

  /// {@macro riverpod.override_with_value}
  Override overrideWithValue(int value) {
    return $ProviderOverride(origin: this, providerOverride: $SyncValueProvider<int>(value));
  }

  @override
  bool operator ==(Object other) {
    return other is OlderCompletedLimitProvider && other.argument == argument;
  }

  @override
  int get hashCode {
    return argument.hashCode;
  }
}

String _$olderCompletedLimitHash() => r'6ae7d34b828f9824901985c3972b691ed06a72b9';

/// How many older completed tasks of [project] (`null` for every project) are asked for.

final class OlderCompletedLimitFamily extends $Family
    with $ClassFamilyOverride<OlderCompletedLimit, int, int, int, ProjectId?> {
  OlderCompletedLimitFamily._()
    : super(
        retry: null,
        name: r'olderCompletedLimitProvider',
        dependencies: null,
        $allTransitiveDependencies: null,
        isAutoDispose: true,
      );

  /// How many older completed tasks of [project] (`null` for every project) are asked for.

  OlderCompletedLimitProvider call(ProjectId? project) =>
      OlderCompletedLimitProvider._(argument: project, from: this);

  @override
  String toString() => r'olderCompletedLimitProvider';
}

/// How many older completed tasks of [project] (`null` for every project) are asked for.

abstract class _$OlderCompletedLimit extends $Notifier<int> {
  late final _$args = ref.$arg as ProjectId?;
  ProjectId? get project => _$args;

  int build(ProjectId? project);
  @$mustCallSuper
  @override
  WhenComplete runBuild() {
    final ref = this.ref as $Ref<int, int>;
    final element =
        ref.element as $ClassProviderElement<AnyNotifier<int, int>, int, Object?, Object?>;
    return element.handleCreate(ref, () => build(_$args));
  }
}

/// The older completed tasks of [project], or of every project with `null`. Only the lists
/// that show all the completed ones watch it. Read again whenever the snapshot reloads, so
/// that a task completed, undone or deleted moves.

@ProviderFor(olderCompleted)
final olderCompletedProvider = OlderCompletedFamily._();

/// The older completed tasks of [project], or of every project with `null`. Only the lists
/// that show all the completed ones watch it. Read again whenever the snapshot reloads, so
/// that a task completed, undone or deleted moves.

final class OlderCompletedProvider
    extends
        $FunctionalProvider<AsyncValue<OlderCompleted>, OlderCompleted, FutureOr<OlderCompleted>>
    with $FutureModifier<OlderCompleted>, $FutureProvider<OlderCompleted> {
  /// The older completed tasks of [project], or of every project with `null`. Only the lists
  /// that show all the completed ones watch it. Read again whenever the snapshot reloads, so
  /// that a task completed, undone or deleted moves.
  OlderCompletedProvider._({
    required OlderCompletedFamily super.from,
    required ProjectId? super.argument,
  }) : super(
         retry: noRetry,
         name: r'olderCompletedProvider',
         isAutoDispose: true,
         dependencies: null,
         $allTransitiveDependencies: null,
       );

  @override
  String debugGetCreateSourceHash() => _$olderCompletedHash();

  @override
  String toString() {
    return r'olderCompletedProvider'
        ''
        '($argument)';
  }

  @$internal
  @override
  $FutureProviderElement<OlderCompleted> $createElement($ProviderPointer pointer) =>
      $FutureProviderElement(pointer);

  @override
  FutureOr<OlderCompleted> create(Ref ref) {
    final argument = this.argument as ProjectId?;
    return olderCompleted(ref, argument);
  }

  @override
  bool operator ==(Object other) {
    return other is OlderCompletedProvider && other.argument == argument;
  }

  @override
  int get hashCode {
    return argument.hashCode;
  }
}

String _$olderCompletedHash() => r'6227a4185329a6ff7e2b1037e65d68a9b36ec01f';

/// The older completed tasks of [project], or of every project with `null`. Only the lists
/// that show all the completed ones watch it. Read again whenever the snapshot reloads, so
/// that a task completed, undone or deleted moves.

final class OlderCompletedFamily extends $Family
    with $FunctionalFamilyOverride<FutureOr<OlderCompleted>, ProjectId?> {
  OlderCompletedFamily._()
    : super(
        retry: noRetry,
        name: r'olderCompletedProvider',
        dependencies: null,
        $allTransitiveDependencies: null,
        isAutoDispose: true,
      );

  /// The older completed tasks of [project], or of every project with `null`. Only the lists
  /// that show all the completed ones watch it. Read again whenever the snapshot reloads, so
  /// that a task completed, undone or deleted moves.

  OlderCompletedProvider call(ProjectId? project) =>
      OlderCompletedProvider._(argument: project, from: this);

  @override
  String toString() => r'olderCompletedProvider';
}
