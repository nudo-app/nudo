// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:freezed_annotation/freezed_annotation.dart';

import '../wire_time.dart';

part 'pairing.freezed.dart';
part 'pairing.g.dart';

/// Answer of `POST /devices/pairings`: a code that works once until `expires_at`.
@freezed
abstract class Pairing with _$Pairing {
  const factory Pairing({
    /// As people read it, `ABCD-EFGH`.
    required String code,
    @JsonKey(name: 'expires_at') @UtcConverter() required DateTime expiresAt,
  }) = _Pairing;

  factory Pairing.fromJson(Map<String, dynamic> json) => _$PairingFromJson(json);
}
