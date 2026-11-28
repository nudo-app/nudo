// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'labels_provider.dart';

// **************************************************************************
// RiverpodGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, type=warning
/// The labels of [project] (`GET /labels?project=`) in the order they are offered: most used
/// first and, on a tie, by name, as the TUI does. Read again whenever the snapshot reloads
/// (after every write, and when the live stream reports a change), so that a label created
/// by a write shows up.

@ProviderFor(projectLabels)
final projectLabelsProvider = ProjectLabelsFamily._();

/// The labels of [project] (`GET /labels?project=`) in the order they are offered: most used
/// first and, on a tie, by name, as the TUI does. Read again whenever the snapshot reloads
/// (after every write, and when the live stream reports a change), so that a label created
/// by a write shows up.

final class ProjectLabelsProvider
    extends
        $FunctionalProvider<
          AsyncValue<List<LabelSummary>>,
          List<LabelSummary>,
          FutureOr<List<LabelSummary>>
        >
    with $FutureModifier<List<LabelSummary>>, $FutureProvider<List<LabelSummary>> {
  /// The labels of [project] (`GET /labels?project=`) in the order they are offered: most used
  /// first and, on a tie, by name, as the TUI does. Read again whenever the snapshot reloads
  /// (after every write, and when the live stream reports a change), so that a label created
  /// by a write shows up.
  ProjectLabelsProvider._({
    required ProjectLabelsFamily super.from,
    required ProjectId super.argument,
  }) : super(
         retry: noRetry,
         name: r'projectLabelsProvider',
         isAutoDispose: true,
         dependencies: null,
         $allTransitiveDependencies: null,
       );

  @override
  String debugGetCreateSourceHash() => _$projectLabelsHash();

  @override
  String toString() {
    return r'projectLabelsProvider'
        ''
        '($argument)';
  }

  @$internal
  @override
  $FutureProviderElement<List<LabelSummary>> $createElement($ProviderPointer pointer) =>
      $FutureProviderElement(pointer);

  @override
  FutureOr<List<LabelSummary>> create(Ref ref) {
    final argument = this.argument as ProjectId;
    return projectLabels(ref, argument);
  }

  @override
  bool operator ==(Object other) {
    return other is ProjectLabelsProvider && other.argument == argument;
  }

  @override
  int get hashCode {
    return argument.hashCode;
  }
}

String _$projectLabelsHash() => r'a23feca216ddeb42fe9957827e77a00d541cd952';

/// The labels of [project] (`GET /labels?project=`) in the order they are offered: most used
/// first and, on a tie, by name, as the TUI does. Read again whenever the snapshot reloads
/// (after every write, and when the live stream reports a change), so that a label created
/// by a write shows up.

final class ProjectLabelsFamily extends $Family
    with $FunctionalFamilyOverride<FutureOr<List<LabelSummary>>, ProjectId> {
  ProjectLabelsFamily._()
    : super(
        retry: noRetry,
        name: r'projectLabelsProvider',
        dependencies: null,
        $allTransitiveDependencies: null,
        isAutoDispose: true,
      );

  /// The labels of [project] (`GET /labels?project=`) in the order they are offered: most used
  /// first and, on a tie, by name, as the TUI does. Read again whenever the snapshot reloads
  /// (after every write, and when the live stream reports a change), so that a label created
  /// by a write shows up.

  ProjectLabelsProvider call(ProjectId project) =>
      ProjectLabelsProvider._(argument: project, from: this);

  @override
  String toString() => r'projectLabelsProvider';
}
