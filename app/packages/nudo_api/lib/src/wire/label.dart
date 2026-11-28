// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:freezed_annotation/freezed_annotation.dart';

import 'ids.dart';

part 'label.freezed.dart';
part 'label.g.dart';

/// A label of a project. Names are unique in their project, ignoring ASCII case, and keep
/// the spelling they were created with. Two projects can each have a label with the same
/// name, with their own colors (ADR 0029).
@freezed
abstract class Label with _$Label {
  const factory Label({
    @LabelIdConverter() required LabelId id,
    @JsonKey(name: 'project_id') @ProjectIdConverter() required ProjectId projectId,
    required String name,
    required String color,

    /// Empty when it has none.
    @Default('') String description,
  }) = _Label;

  factory Label.fromJson(Map<String, dynamic> json) => _$LabelFromJson(json);
}
