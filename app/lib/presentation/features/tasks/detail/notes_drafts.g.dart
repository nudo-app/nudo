// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'notes_drafts.dart';

// **************************************************************************
// RiverpodGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, type=warning
/// The notes drafts by task, so that what was written outlives the page it was written on:
/// a save may fail once the page is closed, and coming back to the task opens the field with
/// it. In memory only, and emptied when the pairing changes.

@ProviderFor(NotesDrafts)
final notesDraftsProvider = NotesDraftsProvider._();

/// The notes drafts by task, so that what was written outlives the page it was written on:
/// a save may fail once the page is closed, and coming back to the task opens the field with
/// it. In memory only, and emptied when the pairing changes.
final class NotesDraftsProvider extends $NotifierProvider<NotesDrafts, Map<TaskId, NotesDraft>> {
  /// The notes drafts by task, so that what was written outlives the page it was written on:
  /// a save may fail once the page is closed, and coming back to the task opens the field with
  /// it. In memory only, and emptied when the pairing changes.
  NotesDraftsProvider._()
    : super(
        from: null,
        argument: null,
        retry: null,
        name: r'notesDraftsProvider',
        isAutoDispose: false,
        dependencies: null,
        $allTransitiveDependencies: null,
      );

  @override
  String debugGetCreateSourceHash() => _$notesDraftsHash();

  @$internal
  @override
  NotesDrafts create() => NotesDrafts();

  /// {@macro riverpod.override_with_value}
  Override overrideWithValue(Map<TaskId, NotesDraft> value) {
    return $ProviderOverride(
      origin: this,
      providerOverride: $SyncValueProvider<Map<TaskId, NotesDraft>>(value),
    );
  }
}

String _$notesDraftsHash() => r'3cde52fa21b5ba60445115025cac71ba3985e252';

/// The notes drafts by task, so that what was written outlives the page it was written on:
/// a save may fail once the page is closed, and coming back to the task opens the field with
/// it. In memory only, and emptied when the pairing changes.

abstract class _$NotesDrafts extends $Notifier<Map<TaskId, NotesDraft>> {
  Map<TaskId, NotesDraft> build();
  @$mustCallSuper
  @override
  WhenComplete runBuild() {
    final ref = this.ref as $Ref<Map<TaskId, NotesDraft>, Map<TaskId, NotesDraft>>;
    final element =
        ref.element
            as $ClassProviderElement<
              AnyNotifier<Map<TaskId, NotesDraft>, Map<TaskId, NotesDraft>>,
              Map<TaskId, NotesDraft>,
              Object?,
              Object?
            >;
    return element.handleCreate(ref, build);
  }
}
