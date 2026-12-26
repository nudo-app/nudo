// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'project_writer.dart';

// **************************************************************************
// RiverpodGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, type=warning
/// The writes on a project. A failure is thrown for the page to word.

@ProviderFor(ProjectWriter)
final projectWriterProvider = ProjectWriterProvider._();

/// The writes on a project. A failure is thrown for the page to word.
final class ProjectWriterProvider extends $NotifierProvider<ProjectWriter, void> {
  /// The writes on a project. A failure is thrown for the page to word.
  ProjectWriterProvider._()
    : super(
        from: null,
        argument: null,
        retry: null,
        name: r'projectWriterProvider',
        isAutoDispose: false,
        dependencies: null,
        $allTransitiveDependencies: null,
      );

  @override
  String debugGetCreateSourceHash() => _$projectWriterHash();

  @$internal
  @override
  ProjectWriter create() => ProjectWriter();

  /// {@macro riverpod.override_with_value}
  Override overrideWithValue(void value) {
    return $ProviderOverride(origin: this, providerOverride: $SyncValueProvider<void>(value));
  }
}

String _$projectWriterHash() => r'ea973c5b1e8f2669313810f92f1b0a440cd7ffb4';

/// The writes on a project. A failure is thrown for the page to word.

abstract class _$ProjectWriter extends $Notifier<void> {
  void build();
  @$mustCallSuper
  @override
  WhenComplete runBuild() {
    final ref = this.ref as $Ref<void, void>;
    final element =
        ref.element as $ClassProviderElement<AnyNotifier<void, void>, void, Object?, Object?>;
    return element.handleCreate(ref, build);
  }
}

/// The edits of the stages of a project, one at a time: each sends the list whole, so it
/// is computed from the stages the server has just before. The state is the list shown
/// while one is on, `null` when there is none.

@ProviderFor(StageEdits)
final stageEditsProvider = StageEditsFamily._();

/// The edits of the stages of a project, one at a time: each sends the list whole, so it
/// is computed from the stages the server has just before. The state is the list shown
/// while one is on, `null` when there is none.
final class StageEditsProvider extends $NotifierProvider<StageEdits, List<StageDef>?> {
  /// The edits of the stages of a project, one at a time: each sends the list whole, so it
  /// is computed from the stages the server has just before. The state is the list shown
  /// while one is on, `null` when there is none.
  StageEditsProvider._({required StageEditsFamily super.from, required ProjectId super.argument})
    : super(
        retry: null,
        name: r'stageEditsProvider',
        isAutoDispose: false,
        dependencies: null,
        $allTransitiveDependencies: null,
      );

  @override
  String debugGetCreateSourceHash() => _$stageEditsHash();

  @override
  String toString() {
    return r'stageEditsProvider'
        ''
        '($argument)';
  }

  @$internal
  @override
  StageEdits create() => StageEdits();

  /// {@macro riverpod.override_with_value}
  Override overrideWithValue(List<StageDef>? value) {
    return $ProviderOverride(
      origin: this,
      providerOverride: $SyncValueProvider<List<StageDef>?>(value),
    );
  }

  @override
  bool operator ==(Object other) {
    return other is StageEditsProvider && other.argument == argument;
  }

  @override
  int get hashCode {
    return argument.hashCode;
  }
}

String _$stageEditsHash() => r'fd26d3e6688018cf8b9639a0195008311f34202b';

/// The edits of the stages of a project, one at a time: each sends the list whole, so it
/// is computed from the stages the server has just before. The state is the list shown
/// while one is on, `null` when there is none.

final class StageEditsFamily extends $Family
    with
        $ClassFamilyOverride<
          StageEdits,
          List<StageDef>?,
          List<StageDef>?,
          List<StageDef>?,
          ProjectId
        > {
  StageEditsFamily._()
    : super(
        retry: null,
        name: r'stageEditsProvider',
        dependencies: null,
        $allTransitiveDependencies: null,
        isAutoDispose: false,
      );

  /// The edits of the stages of a project, one at a time: each sends the list whole, so it
  /// is computed from the stages the server has just before. The state is the list shown
  /// while one is on, `null` when there is none.

  StageEditsProvider call(ProjectId project) => StageEditsProvider._(argument: project, from: this);

  @override
  String toString() => r'stageEditsProvider';
}

/// The edits of the stages of a project, one at a time: each sends the list whole, so it
/// is computed from the stages the server has just before. The state is the list shown
/// while one is on, `null` when there is none.

abstract class _$StageEdits extends $Notifier<List<StageDef>?> {
  late final _$args = ref.$arg as ProjectId;
  ProjectId get project => _$args;

  List<StageDef>? build(ProjectId project);
  @$mustCallSuper
  @override
  WhenComplete runBuild() {
    final ref = this.ref as $Ref<List<StageDef>?, List<StageDef>?>;
    final element =
        ref.element
            as $ClassProviderElement<
              AnyNotifier<List<StageDef>?, List<StageDef>?>,
              List<StageDef>?,
              Object?,
              Object?
            >;
    return element.handleCreate(ref, () => build(_$args));
  }
}
