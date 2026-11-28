// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:freezed_annotation/freezed_annotation.dart';

part 'health.freezed.dart';
part 'health.g.dart';

/// Answer of `GET /health`.
@freezed
abstract class Health with _$Health {
  const factory Health({
    required String status,
    required String version,

    /// The level of the API the server speaks ([`API_VERSION`]); 0 from a server that does
    /// not say, which is an older one (ADR 0051).
    @JsonKey(name: 'api_version') @Default(0) int apiVersion,
  }) = _Health;

  factory Health.fromJson(Map<String, dynamic> json) => _$HealthFromJson(json);
}
