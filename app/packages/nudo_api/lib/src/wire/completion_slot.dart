// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:freezed_annotation/freezed_annotation.dart';

import '../wire_time.dart';

part 'completion_slot.freezed.dart';
part 'completion_slot.g.dart';

/// A UTC quarter hour and how many tasks were completed in it. Every time zone in use is a
/// multiple of 15 minutes, so a client assigns the slot to its local day without the server
/// knowing which day it is (ADR 0088).
@freezed
abstract class CompletionSlot with _$CompletionSlot {
  const factory CompletionSlot({
    /// Start of the quarter hour.
    @UtcConverter() required DateTime start,
    @Default(0) int count,
  }) = _CompletionSlot;

  factory CompletionSlot.fromJson(Map<String, dynamic> json) => _$CompletionSlotFromJson(json);
}
