// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:freezed_annotation/freezed_annotation.dart';

import '../wire_time.dart';

part 'completion.freezed.dart';
part 'completion.g.dart';

/// Body of a completion. Without `completed_at`, the task is completed now.
@freezed
abstract class Completion with _$Completion {
  const factory Completion({
    @JsonKey(name: 'completed_at', includeIfNull: false)
    @NullableUtcConverter()
    DateTime? completedAt,
  }) = _Completion;

  factory Completion.fromJson(Map<String, dynamic> json) => _$CompletionFromJson(json);
}
