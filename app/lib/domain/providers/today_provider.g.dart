// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'today_provider.dart';

// **************************************************************************
// RiverpodGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, type=warning
/// The device's clock. A provider, so that tests swap it for a fixed one.

@ProviderFor(clock)
final clockProvider = ClockProvider._();

/// The device's clock. A provider, so that tests swap it for a fixed one.

final class ClockProvider
    extends $FunctionalProvider<DateTime Function(), DateTime Function(), DateTime Function()>
    with $Provider<DateTime Function()> {
  /// The device's clock. A provider, so that tests swap it for a fixed one.
  ClockProvider._()
    : super(
        from: null,
        argument: null,
        retry: null,
        name: r'clockProvider',
        isAutoDispose: false,
        dependencies: null,
        $allTransitiveDependencies: null,
      );

  @override
  String debugGetCreateSourceHash() => _$clockHash();

  @$internal
  @override
  $ProviderElement<DateTime Function()> $createElement($ProviderPointer pointer) =>
      $ProviderElement(pointer);

  @override
  DateTime Function() create(Ref ref) {
    return clock(ref);
  }

  /// {@macro riverpod.override_with_value}
  Override overrideWithValue(DateTime Function() value) {
    return $ProviderOverride(
      origin: this,
      providerOverride: $SyncValueProvider<DateTime Function()>(value),
    );
  }
}

String _$clockHash() => r'3f65ad34ac6fcd532de9004042bdf2ed2bd85b13';

/// "Today" is the device's date, never the server's. It changes at local midnight; the app
/// also asks again when it comes back to the foreground (`ref.invalidate`), as a timer does
/// not run while the app is suspended.

@ProviderFor(today)
final todayProvider = TodayProvider._();

/// "Today" is the device's date, never the server's. It changes at local midnight; the app
/// also asks again when it comes back to the foreground (`ref.invalidate`), as a timer does
/// not run while the app is suspended.

final class TodayProvider extends $FunctionalProvider<LocalDate, LocalDate, LocalDate>
    with $Provider<LocalDate> {
  /// "Today" is the device's date, never the server's. It changes at local midnight; the app
  /// also asks again when it comes back to the foreground (`ref.invalidate`), as a timer does
  /// not run while the app is suspended.
  TodayProvider._()
    : super(
        from: null,
        argument: null,
        retry: null,
        name: r'todayProvider',
        isAutoDispose: false,
        dependencies: null,
        $allTransitiveDependencies: null,
      );

  @override
  String debugGetCreateSourceHash() => _$todayHash();

  @$internal
  @override
  $ProviderElement<LocalDate> $createElement($ProviderPointer pointer) => $ProviderElement(pointer);

  @override
  LocalDate create(Ref ref) {
    return today(ref);
  }

  /// {@macro riverpod.override_with_value}
  Override overrideWithValue(LocalDate value) {
    return $ProviderOverride(origin: this, providerOverride: $SyncValueProvider<LocalDate>(value));
  }
}

String _$todayHash() => r'af49e42d50670ab7051f039a5d1dfd55d4ab5287';
