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

String _$projectWriterHash() => r'b3cd32798af3e805746a804c7d52108c5377a59e';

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
