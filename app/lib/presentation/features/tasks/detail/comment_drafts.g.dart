// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'comment_drafts.dart';

// **************************************************************************
// RiverpodGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, type=warning
/// The comments being written, so that what was written outlives the sheet it was written
/// in: a send may fail once the sheet or the page is closed. In memory only, and emptied
/// when the pairing changes.

@ProviderFor(CommentDrafts)
final commentDraftsProvider = CommentDraftsProvider._();

/// The comments being written, so that what was written outlives the sheet it was written
/// in: a send may fail once the sheet or the page is closed. In memory only, and emptied
/// when the pairing changes.
final class CommentDraftsProvider
    extends $NotifierProvider<CommentDrafts, Map<CommentTarget, CommentDraft>> {
  /// The comments being written, so that what was written outlives the sheet it was written
  /// in: a send may fail once the sheet or the page is closed. In memory only, and emptied
  /// when the pairing changes.
  CommentDraftsProvider._()
    : super(
        from: null,
        argument: null,
        retry: null,
        name: r'commentDraftsProvider',
        isAutoDispose: false,
        dependencies: null,
        $allTransitiveDependencies: null,
      );

  @override
  String debugGetCreateSourceHash() => _$commentDraftsHash();

  @$internal
  @override
  CommentDrafts create() => CommentDrafts();

  /// {@macro riverpod.override_with_value}
  Override overrideWithValue(Map<CommentTarget, CommentDraft> value) {
    return $ProviderOverride(
      origin: this,
      providerOverride: $SyncValueProvider<Map<CommentTarget, CommentDraft>>(value),
    );
  }
}

String _$commentDraftsHash() => r'338644c26cfb967320e46aba8f5da5f7ae4efc6e';

/// The comments being written, so that what was written outlives the sheet it was written
/// in: a send may fail once the sheet or the page is closed. In memory only, and emptied
/// when the pairing changes.

abstract class _$CommentDrafts extends $Notifier<Map<CommentTarget, CommentDraft>> {
  Map<CommentTarget, CommentDraft> build();
  @$mustCallSuper
  @override
  WhenComplete runBuild() {
    final ref =
        this.ref as $Ref<Map<CommentTarget, CommentDraft>, Map<CommentTarget, CommentDraft>>;
    final element =
        ref.element
            as $ClassProviderElement<
              AnyNotifier<Map<CommentTarget, CommentDraft>, Map<CommentTarget, CommentDraft>>,
              Map<CommentTarget, CommentDraft>,
              Object?,
              Object?
            >;
    return element.handleCreate(ref, build);
  }
}
