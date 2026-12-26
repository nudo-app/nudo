// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'label_writer.dart';

// **************************************************************************
// RiverpodGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, type=warning
/// The writes on a label. Once the server accepts one, the filter of the lists follows it, as
/// in the TUI, and the snapshot is reloaded. A failure is thrown for the sheet to word.

@ProviderFor(LabelWriter)
final labelWriterProvider = LabelWriterProvider._();

/// The writes on a label. Once the server accepts one, the filter of the lists follows it, as
/// in the TUI, and the snapshot is reloaded. A failure is thrown for the sheet to word.
final class LabelWriterProvider extends $NotifierProvider<LabelWriter, void> {
  /// The writes on a label. Once the server accepts one, the filter of the lists follows it, as
  /// in the TUI, and the snapshot is reloaded. A failure is thrown for the sheet to word.
  LabelWriterProvider._()
    : super(
        from: null,
        argument: null,
        retry: null,
        name: r'labelWriterProvider',
        isAutoDispose: false,
        dependencies: null,
        $allTransitiveDependencies: null,
      );

  @override
  String debugGetCreateSourceHash() => _$labelWriterHash();

  @$internal
  @override
  LabelWriter create() => LabelWriter();

  /// {@macro riverpod.override_with_value}
  Override overrideWithValue(void value) {
    return $ProviderOverride(origin: this, providerOverride: $SyncValueProvider<void>(value));
  }
}

String _$labelWriterHash() => r'7c23bb0ecb6fa5cdfbc87a746f69e103e40098c0';

/// The writes on a label. Once the server accepts one, the filter of the lists follows it, as
/// in the TUI, and the snapshot is reloaded. A failure is thrown for the sheet to word.

abstract class _$LabelWriter extends $Notifier<void> {
  void build();
  @$mustCallSuper
  @override
  WhenComplete runBuild() {
    final ref = this.ref as $Ref<void, void>;
    final element =
        ref.element as $ClassProviderElement<AnyNotifier<void, void>, void, Object?, Object?>;
    return element.handleCreate(ref, build);
  }
}
