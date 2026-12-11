// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:freezed_annotation/freezed_annotation.dart';

import 'stage_def.dart';

part 'set_stages.freezed.dart';
part 'set_stages.g.dart';

/// Body of `PUT /projects/{id}/stages`: the stages the project has from now on, in order
/// (ADR 0112).
@freezed
abstract class SetStages with _$SetStages {
  const factory SetStages({
    required List<StageDef> stages,

    /// Where the tasks of each stage that disappears go: to a stage of the new list, or to
    /// `null` for none. A disappearing stage with live tasks needs one.
    @Default(<String, String?>{}) Map<String, String?> moves,
  }) = _SetStages;

  factory SetStages.fromJson(Map<String, dynamic> json) => _$SetStagesFromJson(json);
}
