// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:freezed_annotation/freezed_annotation.dart';

import 'completion_slot.dart';

part 'completion_history.freezed.dart';
part 'completion_history.g.dart';

/// Answer of `GET /projects/{id}/completions`: the quarter hours with a completion, oldest
/// first (ADR 0088).
@freezed
abstract class CompletionHistory with _$CompletionHistory {
  const factory CompletionHistory({@Default(<CompletionSlot>[]) List<CompletionSlot> slots}) =
      _CompletionHistory;

  factory CompletionHistory.fromJson(Map<String, dynamic> json) =>
      _$CompletionHistoryFromJson(json);
}
