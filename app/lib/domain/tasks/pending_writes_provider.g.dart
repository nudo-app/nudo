// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'pending_writes_provider.dart';

// **************************************************************************
// RiverpodGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, type=warning
/// The tasks with a write on its way to the server. `TaskWriter` is the only one that
/// changes it; the views read it to disable what would write the same task again.

@ProviderFor(PendingWrites)
final pendingWritesProvider = PendingWritesProvider._();

/// The tasks with a write on its way to the server. `TaskWriter` is the only one that
/// changes it; the views read it to disable what would write the same task again.
final class PendingWritesProvider extends $NotifierProvider<PendingWrites, Set<TaskId>> {
  /// The tasks with a write on its way to the server. `TaskWriter` is the only one that
  /// changes it; the views read it to disable what would write the same task again.
  PendingWritesProvider._()
    : super(
        from: null,
        argument: null,
        retry: null,
        name: r'pendingWritesProvider',
        isAutoDispose: false,
        dependencies: null,
        $allTransitiveDependencies: null,
      );

  @override
  String debugGetCreateSourceHash() => _$pendingWritesHash();

  @$internal
  @override
  PendingWrites create() => PendingWrites();

  /// {@macro riverpod.override_with_value}
  Override overrideWithValue(Set<TaskId> value) {
    return $ProviderOverride(
      origin: this,
      providerOverride: $SyncValueProvider<Set<TaskId>>(value),
    );
  }
}

String _$pendingWritesHash() => r'f9a82639c709a32600f2101631c2208ee35c6b4a';

/// The tasks with a write on its way to the server. `TaskWriter` is the only one that
/// changes it; the views read it to disable what would write the same task again.

abstract class _$PendingWrites extends $Notifier<Set<TaskId>> {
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
