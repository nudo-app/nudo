// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:freezed_annotation/freezed_annotation.dart';

import 'stage_tone.dart';

part 'stage_def.freezed.dart';
part 'stage_def.g.dart';

/// A stage of a project: its id and how it looks (ADR 0112). The colours are those of a
/// dark and, when given, a light terminal; `blink` marks work in progress.
@freezed
abstract class StageDef with _$StageDef {
  const factory StageDef({
    required String id,

    /// The colour on a dark terminal.
    required String color,
    @Default(false) bool blink,

    /// The colour on a light terminal; the dark one when it is absent.
    @JsonKey(name: 'color_light') String? colorLight,

    /// What the stage is called when it is not its id.
    String? name,

    /// The tone or role of the theme the stage is painted with; the colours above are its
    /// fallback, and the server writes them from it (ADR 0137).
    @JsonKey(includeIfNull: false, unknownEnumValue: JsonKey.nullForUndefinedEnumValue)
    StageTone? tone,
  }) = _StageDef;

  factory StageDef.fromJson(Map<String, dynamic> json) => _$StageDefFromJson(json);
}
