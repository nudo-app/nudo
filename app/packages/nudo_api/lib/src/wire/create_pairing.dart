// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:freezed_annotation/freezed_annotation.dart';

part 'create_pairing.freezed.dart';
part 'create_pairing.g.dart';

/// Body of `POST /devices/pairings`.
@freezed
abstract class CreatePairing with _$CreatePairing {
  const factory CreatePairing({
    /// What the new device will be called.
    @JsonKey(name: 'device_name') required String deviceName,
  }) = _CreatePairing;

  factory CreatePairing.fromJson(Map<String, dynamic> json) => _$CreatePairingFromJson(json);
}
