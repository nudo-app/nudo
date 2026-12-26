// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'stats_provider.dart';

// **************************************************************************
// RiverpodGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, type=warning
/// The statistics of [project], or of every project without one. Read again whenever the
/// snapshot brings new data, keeping what is shown meanwhile. It is dropped with the page
/// that shows it, so nothing of a server stays after unpairing.
///
/// Every project needs [apiVersionAllCompletions]; one project needs a level that every
/// server the app pairs with has.

@ProviderFor(stats)
final statsProvider = StatsFamily._();

/// The statistics of [project], or of every project without one. Read again whenever the
/// snapshot brings new data, keeping what is shown meanwhile. It is dropped with the page
/// that shows it, so nothing of a server stays after unpairing.
///
/// Every project needs [apiVersionAllCompletions]; one project needs a level that every
/// server the app pairs with has.

final class StatsProvider extends $FunctionalProvider<AsyncValue<Stats>, Stats, FutureOr<Stats>>
    with $FutureModifier<Stats>, $FutureProvider<Stats> {
  /// The statistics of [project], or of every project without one. Read again whenever the
  /// snapshot brings new data, keeping what is shown meanwhile. It is dropped with the page
  /// that shows it, so nothing of a server stays after unpairing.
  ///
  /// Every project needs [apiVersionAllCompletions]; one project needs a level that every
  /// server the app pairs with has.
  StatsProvider._({required StatsFamily super.from, required ProjectId? super.argument})
    : super(
        retry: noRetry,
        name: r'statsProvider',
        isAutoDispose: true,
        dependencies: null,
        $allTransitiveDependencies: null,
      );

  @override
  String debugGetCreateSourceHash() => _$statsHash();

  @override
  String toString() {
    return r'statsProvider'
        ''
        '($argument)';
  }

  @$internal
  @override
  $FutureProviderElement<Stats> $createElement($ProviderPointer pointer) =>
      $FutureProviderElement(pointer);

  @override
  FutureOr<Stats> create(Ref ref) {
    final argument = this.argument as ProjectId?;
    return stats(ref, argument);
  }

  @override
  bool operator ==(Object other) {
    return other is StatsProvider && other.argument == argument;
  }

  @override
  int get hashCode {
    return argument.hashCode;
  }
}

String _$statsHash() => r'34d2e7262245aa0c3ef795cc504946d258704c7d';

/// The statistics of [project], or of every project without one. Read again whenever the
/// snapshot brings new data, keeping what is shown meanwhile. It is dropped with the page
/// that shows it, so nothing of a server stays after unpairing.
///
/// Every project needs [apiVersionAllCompletions]; one project needs a level that every
/// server the app pairs with has.

final class StatsFamily extends $Family
    with $FunctionalFamilyOverride<FutureOr<Stats>, ProjectId?> {
  StatsFamily._()
    : super(
        retry: noRetry,
        name: r'statsProvider',
        dependencies: null,
        $allTransitiveDependencies: null,
        isAutoDispose: true,
      );

  /// The statistics of [project], or of every project without one. Read again whenever the
  /// snapshot brings new data, keeping what is shown meanwhile. It is dropped with the page
  /// that shows it, so nothing of a server stays after unpairing.
  ///
  /// Every project needs [apiVersionAllCompletions]; one project needs a level that every
  /// server the app pairs with has.

  StatsProvider call(ProjectId? project) => StatsProvider._(argument: project, from: this);

  @override
  String toString() => r'statsProvider';
}
