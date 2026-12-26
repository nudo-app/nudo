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

String _$projectLabelsHash() => r'945415b8955f406cc3a8a8365ef1e4068c02b1e7';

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

/// Fails when the server can't rename or delete labels ([apiVersionLabelEdit]), and when its
/// level can't be read, which is asked again with the next reload.

@ProviderFor(labelEditSupported)
final labelEditSupportedProvider = LabelEditSupportedProvider._();

/// Fails when the server can't rename or delete labels ([apiVersionLabelEdit]), and when its
/// level can't be read, which is asked again with the next reload.

final class LabelEditSupportedProvider
    extends $FunctionalProvider<AsyncValue<void>, void, FutureOr<void>>
    with $FutureModifier<void>, $FutureProvider<void> {
  /// Fails when the server can't rename or delete labels ([apiVersionLabelEdit]), and when its
  /// level can't be read, which is asked again with the next reload.
  LabelEditSupportedProvider._()
    : super(
        from: null,
        argument: null,
        retry: noRetry,
        name: r'labelEditSupportedProvider',
        isAutoDispose: true,
        dependencies: null,
        $allTransitiveDependencies: null,
      );

  @override
  String debugGetCreateSourceHash() => _$labelEditSupportedHash();

  @$internal
  @override
  $FutureProviderElement<void> $createElement($ProviderPointer pointer) =>
      $FutureProviderElement(pointer);

  @override
  FutureOr<void> create(Ref ref) {
    return labelEditSupported(ref);
  }
}

String _$labelEditSupportedHash() => r'6282c62b6cd8af89188428cba4dcfa15e662f701';
