// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'title_drafts.dart';

// **************************************************************************
// RiverpodGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, type=warning
/// What was typed in a title and is not saved yet, by task, so that it outlives the page: a
/// save may fail once it is closed, and coming back to the task shows the text. In memory
/// only, and emptied when the pairing changes, like the drafts of the notes.

@ProviderFor(TitleDrafts)
final titleDraftsProvider = TitleDraftsProvider._();

/// What was typed in a title and is not saved yet, by task, so that it outlives the page: a
/// save may fail once it is closed, and coming back to the task shows the text. In memory
/// only, and emptied when the pairing changes, like the drafts of the notes.
final class TitleDraftsProvider extends $NotifierProvider<TitleDrafts, Map<TaskId, String>> {
  /// What was typed in a title and is not saved yet, by task, so that it outlives the page: a
  /// save may fail once it is closed, and coming back to the task shows the text. In memory
  /// only, and emptied when the pairing changes, like the drafts of the notes.
  TitleDraftsProvider._()
    : super(
        from: null,
        argument: null,
        retry: null,
        name: r'titleDraftsProvider',
        isAutoDispose: false,
        dependencies: null,
        $allTransitiveDependencies: null,
      );

  @override
  String debugGetCreateSourceHash() => _$titleDraftsHash();

  @$internal
  @override
  TitleDrafts create() => TitleDrafts();

  /// {@macro riverpod.override_with_value}
  Override overrideWithValue(Map<TaskId, String> value) {
    return $ProviderOverride(
      origin: this,
      providerOverride: $SyncValueProvider<Map<TaskId, String>>(value),
    );
  }
}

String _$titleDraftsHash() => r'e49d410339435e714b28fe228fce18d5b58ed4bc';

/// What was typed in a title and is not saved yet, by task, so that it outlives the page: a
/// save may fail once it is closed, and coming back to the task shows the text. In memory
/// only, and emptied when the pairing changes, like the drafts of the notes.

abstract class _$TitleDrafts extends $Notifier<Map<TaskId, String>> {
  Map<TaskId, String> build();
  @$mustCallSuper
  @override
  WhenComplete runBuild() {
    final ref = this.ref as $Ref<Map<TaskId, String>, Map<TaskId, String>>;
    final element =
        ref.element
            as $ClassProviderElement<
              AnyNotifier<Map<TaskId, String>, Map<TaskId, String>>,
              Map<TaskId, String>,
              Object?,
              Object?
            >;
    return element.handleCreate(ref, build);
  }
}
