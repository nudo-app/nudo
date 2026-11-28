// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:freezed_annotation/freezed_annotation.dart';

import '../wire_time.dart';

part 'device.freezed.dart';
part 'device.g.dart';

/// One element of the answer of `GET /devices`: a device whose session is not revoked.
@freezed
abstract class Device with _$Device {
  const factory Device({
    required String id,
    @JsonKey(name: 'device_name') required String deviceName,
    @JsonKey(name: 'created_at') @UtcConverter() required DateTime createdAt,

    /// It is the device that made this request.
    @Default(false) bool current,

    /// The last request the device made, as far as the server knows; `None` if it has made
    /// none.
    @JsonKey(name: 'last_used_at') @NullableUtcConverter() DateTime? lastUsedAt,
  }) = _Device;

  factory Device.fromJson(Map<String, dynamic> json) => _$DeviceFromJson(json);
}
