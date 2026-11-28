// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:freezed_annotation/freezed_annotation.dart';

import 'ids.dart';

part 'label_summary.freezed.dart';
part 'label_summary.g.dart';

/// A label with its number of open tasks, for listings.
@freezed
abstract class LabelSummary with _$LabelSummary {
  const factory LabelSummary({
    @LabelIdConverter() required LabelId id,
    @JsonKey(name: 'project_id') @ProjectIdConverter() required ProjectId projectId,
    required String name,
    required String color,
    @JsonKey(name: 'open_tasks') required int openTasks,

    /// Empty when it has none.
    @Default('') String description,
  }) = _LabelSummary;

  factory LabelSummary.fromJson(Map<String, dynamic> json) => _$LabelSummaryFromJson(json);
}
