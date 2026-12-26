// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'label_filter_provider.dart';

// **************************************************************************
// RiverpodGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, type=warning
/// The [LabelFilter] of every list. It lives only while the app runs, as a forgotten filter
/// would hide tasks on opening it, and is emptied when the pairing changes: the labels are of
/// one server.

@ProviderFor(LabelFilterController)
final labelFilterControllerProvider = LabelFilterControllerProvider._();

/// The [LabelFilter] of every list. It lives only while the app runs, as a forgotten filter
/// would hide tasks on opening it, and is emptied when the pairing changes: the labels are of
/// one server.
final class LabelFilterControllerProvider
    extends $NotifierProvider<LabelFilterController, LabelFilter> {
  /// The [LabelFilter] of every list. It lives only while the app runs, as a forgotten filter
  /// would hide tasks on opening it, and is emptied when the pairing changes: the labels are of
  /// one server.
  LabelFilterControllerProvider._()
    : super(
        from: null,
        argument: null,
        retry: null,
        name: r'labelFilterControllerProvider',
        isAutoDispose: false,
        dependencies: null,
        $allTransitiveDependencies: null,
      );

  @override
  String debugGetCreateSourceHash() => _$labelFilterControllerHash();

  @$internal
  @override
  LabelFilterController create() => LabelFilterController();

  /// {@macro riverpod.override_with_value}
  Override overrideWithValue(LabelFilter value) {
    return $ProviderOverride(
      origin: this,
      providerOverride: $SyncValueProvider<LabelFilter>(value),
    );
  }
}

String _$labelFilterControllerHash() => r'09a4915bdd786c4016754b90edc02ccc6aec61ec';

/// The [LabelFilter] of every list. It lives only while the app runs, as a forgotten filter
/// would hide tasks on opening it, and is emptied when the pairing changes: the labels are of
/// one server.

abstract class _$LabelFilterController extends $Notifier<LabelFilter> {
  LabelFilter build();
  @$mustCallSuper
  @override
  WhenComplete runBuild() {
    final ref = this.ref as $Ref<LabelFilter, LabelFilter>;
    final element =
        ref.element
            as $ClassProviderElement<
              AnyNotifier<LabelFilter, LabelFilter>,
              LabelFilter,
              Object?,
              Object?
            >;
    return element.handleCreate(ref, build);
  }
}
