// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'qr_scanner.dart';

// **************************************************************************
// RiverpodGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, type=warning
/// The real one, over mobile_scanner. A provider, so that widget tests put a fake view where
/// the camera would be.

@ProviderFor(qrScanner)
final qrScannerProvider = QrScannerProvider._();

/// The real one, over mobile_scanner. A provider, so that widget tests put a fake view where
/// the camera would be.

final class QrScannerProvider
    extends $FunctionalProvider<QrScannerBuilder, QrScannerBuilder, QrScannerBuilder>
    with $Provider<QrScannerBuilder> {
  /// The real one, over mobile_scanner. A provider, so that widget tests put a fake view where
  /// the camera would be.
  QrScannerProvider._()
    : super(
        from: null,
        argument: null,
        retry: null,
        name: r'qrScannerProvider',
        isAutoDispose: false,
        dependencies: null,
        $allTransitiveDependencies: null,
      );

  @override
  String debugGetCreateSourceHash() => _$qrScannerHash();

  @$internal
  @override
  $ProviderElement<QrScannerBuilder> $createElement($ProviderPointer pointer) =>
      $ProviderElement(pointer);

  @override
  QrScannerBuilder create(Ref ref) {
    return qrScanner(ref);
  }

  /// {@macro riverpod.override_with_value}
  Override overrideWithValue(QrScannerBuilder value) {
    return $ProviderOverride(
      origin: this,
      providerOverride: $SyncValueProvider<QrScannerBuilder>(value),
    );
  }
}

String _$qrScannerHash() => r'5b31ee229e2cf3208f4d5cfdc596a63d5bcf1b40';
