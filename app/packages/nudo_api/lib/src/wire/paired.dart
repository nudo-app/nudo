// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:freezed_annotation/freezed_annotation.dart';

part 'paired.freezed.dart';
part 'paired.g.dart';

/// Answer of `POST /pair`: the token of the new device's session, which is shown only here.
@freezed
abstract class Paired with _$Paired {
  const factory Paired({
    required String token,

    /// The name the device was given when its code was created.
    required String device,
  }) = _Paired;

  factory Paired.fromJson(Map<String, dynamic> json) => _$PairedFromJson(json);
}
