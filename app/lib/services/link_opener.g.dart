// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'link_opener.dart';

// **************************************************************************
// RiverpodGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, type=warning
/// Opens a link of the notes outside the app. Only web and mail links are opened, and the
/// answer says whether something was. A provider so that tests can replace it.

@ProviderFor(linkOpener)
final linkOpenerProvider = LinkOpenerProvider._();

/// Opens a link of the notes outside the app. Only web and mail links are opened, and the
/// answer says whether something was. A provider so that tests can replace it.

final class LinkOpenerProvider
    extends
        $FunctionalProvider<
          Future<bool> Function(Uri uri),
          Future<bool> Function(Uri uri),
          Future<bool> Function(Uri uri)
        >
    with $Provider<Future<bool> Function(Uri uri)> {
  /// Opens a link of the notes outside the app. Only web and mail links are opened, and the
  /// answer says whether something was. A provider so that tests can replace it.
  LinkOpenerProvider._()
    : super(
        from: null,
        argument: null,
        retry: null,
        name: r'linkOpenerProvider',
        isAutoDispose: false,
        dependencies: null,
        $allTransitiveDependencies: null,
      );

  @override
  String debugGetCreateSourceHash() => _$linkOpenerHash();

  @$internal
  @override
  $ProviderElement<Future<bool> Function(Uri uri)> $createElement($ProviderPointer pointer) =>
      $ProviderElement(pointer);

  @override
  Future<bool> Function(Uri uri) create(Ref ref) {
    return linkOpener(ref);
  }

  /// {@macro riverpod.override_with_value}
  Override overrideWithValue(Future<bool> Function(Uri uri) value) {
    return $ProviderOverride(
      origin: this,
      providerOverride: $SyncValueProvider<Future<bool> Function(Uri uri)>(value),
    );
  }
}

String _$linkOpenerHash() => r'24e984fb224f7bd932e0dc144d180cc4b97c6776';
