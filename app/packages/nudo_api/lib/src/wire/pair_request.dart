// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:freezed_annotation/freezed_annotation.dart';

part 'pair_request.freezed.dart';
part 'pair_request.g.dart';

/// Body of `POST /pair`.
@freezed
abstract class PairRequest with _$PairRequest {
  const factory PairRequest({
    /// As typed: it is normalised before it is looked up.
    required String code,
  }) = _PairRequest;

  factory PairRequest.fromJson(Map<String, dynamic> json) => _$PairRequestFromJson(json);
}
