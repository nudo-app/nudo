// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'label_filter_provider.dart';

// **************************************************************************
// RiverpodGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, type=warning
/// The [LabelFilter] of every list. It lives only while the app runs: a forgotten filter
/// would hide tasks on opening it.

@ProviderFor(LabelFilterController)
final labelFilterControllerProvider = LabelFilterControllerProvider._();

/// The [LabelFilter] of every list. It lives only while the app runs: a forgotten filter
/// would hide tasks on opening it.
final class LabelFilterControllerProvider
    extends $NotifierProvider<LabelFilterController, LabelFilter> {
  /// The [LabelFilter] of every list. It lives only while the app runs: a forgotten filter
  /// would hide tasks on opening it.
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

String _$labelFilterControllerHash() => r'b67387081fafc9a73958ac2130e735ebf33b774f';

/// The [LabelFilter] of every list. It lives only while the app runs: a forgotten filter
/// would hide tasks on opening it.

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
