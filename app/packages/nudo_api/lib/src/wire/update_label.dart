// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:freezed_annotation/freezed_annotation.dart';

part 'update_label.freezed.dart';
part 'update_label.g.dart';

/// Body of `PATCH /labels/{id}`: what to change about a label, nothing for what is left out
/// (ADR 0144). A name is checked like the ones tasks give (ADR 0029); the color is a fixed
/// RGB.
@freezed
abstract class UpdateLabel with _$UpdateLabel {
  const factory UpdateLabel({
    @JsonKey(includeIfNull: false) String? color,
    @JsonKey(includeIfNull: false) String? name,
  }) = _UpdateLabel;

  factory UpdateLabel.fromJson(Map<String, dynamic> json) => _$UpdateLabelFromJson(json);
}
