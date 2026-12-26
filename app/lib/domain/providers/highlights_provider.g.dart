// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'highlights_provider.dart';

// **************************************************************************
// RiverpodGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, type=warning
/// The tasks changed elsewhere that stand out in the lists. What this device changes is not
/// among them: the client drops the events of its own session, and what it wrote while not
/// connected is noted with [noteOwn], as the events sent again name no session.
///
/// The live stream [queue]s what the server announces and the snapshot tells when it is
/// [loaded]; only then does a task stand out, for [highlightTime] from the last load that
/// showed a change of it.

@ProviderFor(Highlights)
final highlightsProvider = HighlightsProvider._();

/// The tasks changed elsewhere that stand out in the lists. What this device changes is not
/// among them: the client drops the events of its own session, and what it wrote while not
/// connected is noted with [noteOwn], as the events sent again name no session.
///
/// The live stream [queue]s what the server announces and the snapshot tells when it is
/// [loaded]; only then does a task stand out, for [highlightTime] from the last load that
/// showed a change of it.
final class HighlightsProvider extends $NotifierProvider<Highlights, Set<TaskId>> {
  /// The tasks changed elsewhere that stand out in the lists. What this device changes is not
  /// among them: the client drops the events of its own session, and what it wrote while not
  /// connected is noted with [noteOwn], as the events sent again name no session.
  ///
  /// The live stream [queue]s what the server announces and the snapshot tells when it is
  /// [loaded]; only then does a task stand out, for [highlightTime] from the last load that
  /// showed a change of it.
  HighlightsProvider._()
    : super(
        from: null,
        argument: null,
        retry: null,
        name: r'highlightsProvider',
        isAutoDispose: false,
        dependencies: null,
        $allTransitiveDependencies: null,
      );

  @override
  String debugGetCreateSourceHash() => _$highlightsHash();

  @$internal
  @override
  Highlights create() => Highlights();

  /// {@macro riverpod.override_with_value}
  Override overrideWithValue(Set<TaskId> value) {
    return $ProviderOverride(
      origin: this,
      providerOverride: $SyncValueProvider<Set<TaskId>>(value),
    );
  }
}

String _$highlightsHash() => r'80f653f0149f59839522d341cc7a770711a5834a';

/// The tasks changed elsewhere that stand out in the lists. What this device changes is not
/// among them: the client drops the events of its own session, and what it wrote while not
/// connected is noted with [noteOwn], as the events sent again name no session.
///
/// The live stream [queue]s what the server announces and the snapshot tells when it is
/// [loaded]; only then does a task stand out, for [highlightTime] from the last load that
/// showed a change of it.

abstract class _$Highlights extends $Notifier<Set<TaskId>> {
  Set<TaskId> build();
  @$mustCallSuper
  @override
  WhenComplete runBuild() {
    final ref = this.ref as $Ref<Set<TaskId>, Set<TaskId>>;
    final element =
        ref.element
            as $ClassProviderElement<
              AnyNotifier<Set<TaskId>, Set<TaskId>>,
              Set<TaskId>,
              Object?,
              Object?
            >;
    return element.handleCreate(ref, build);
  }
}
