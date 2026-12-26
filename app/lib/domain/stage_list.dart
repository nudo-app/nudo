/// What the stages page does to the list of stages of a project, as pure functions: the
/// twins of those of the Factory tab of the TUI. Each change sends the list whole
/// (ADR 0112).
library;

import 'package:nudo/domain/tasks/stage.dart';
import 'package:nudo_api/nudo_api.dart';

/// The most stages a project has (`MAX_STAGES`).
const maxStages = 32;

/// The longest stage name, in code points (`MAX_STAGE_NAME_CHARS`).
const maxStageNameChars = 32;

/// The longest stage id (`MAX_STAGE_ID_LEN`).
const maxStageIdLength = 32;

final _stageId = RegExp(r'^[a-z0-9]+(-[a-z0-9]+)*$'); // i18n-ignore: a pattern, not text

/// Whether [id] can be the id of a new stage, as `StageId::parse` reads it.
bool isStageId(String id) =>
    id.length <= maxStageIdLength && id != StageId.unknown && _stageId.hasMatch(id);

/// Whether [id] is `open` or `needs-input`, which no project can lack.
bool isMandatoryStage(String id) => mandatoryStages.any((stage) => stage.id == id);

/// The list with the template after it, but for the stages it already has.
List<StageDef> withTemplate(List<StageDef> stages) => [
  ...stages,
  ...templateStages.where((template) => !stages.any((stage) => stage.id == template.id)),
];

/// What setting up the template sends: at once on a project with only the mandatory stages;
/// on one with stages of its own, the template in place of them all, the tasks of those that
/// go left with no stage. Null when the stages are the template already.
SetStages? templateChange(List<StageDef> stages) {
  if (stages.every((stage) => isMandatoryStage(stage.id))) {
    return SetStages(stages: withTemplate(stages));
  }
  final template = withTemplate(mandatoryStages);
  if (template.length == stages.length &&
      Iterable<int>.generate(template.length).every((i) => template[i] == stages[i])) {
    return null;
  }
  return SetStages(
    stages: template,
    moves: {
      for (final old in stages)
        if (!template.any((stage) => stage.id == old.id)) old.id: null,
    },
  );
}

/// The tone a new stage gets, as `pick_stage_tone`: the first that no stage has, or else
/// the one fewest have. A stage counts for the tone a role stands for, or for the tone its
/// dark colour is when it has none; a colour of its own counts for nothing.
StageTone pickStageTone(List<StageDef> stages) {
  final taken = <StageTone>[];
  for (final stage in stages) {
    final tone = stage.tone;
    if (tone != null) {
      taken.add(roleFallbacks[tone] ?? tone);
      continue;
    }
    for (final MapEntry(:key, :value) in toneColors.entries) {
      if (value.dark == stage.color) {
        taken.add(key);
        break;
      }
    }
  }
  int uses(StageTone tone) => taken.where((other) => other == tone).length;
  return toneColors.keys.reduce((best, tone) => uses(tone) < uses(best) ? tone : best);
}

/// [stage] painted with [tone] and its pair of colours.
StageDef withTone(StageDef stage, StageTone tone) {
  final pair = toneColors[roleFallbacks[tone] ?? tone]!;
  return stage.copyWith(color: pair.dark, colorLight: pair.light, tone: tone);
}

/// [stage] with the two colours of [pair], which follow no tone.
StageDef withPair(StageDef stage, StageColors pair) =>
    stage.copyWith(color: pair.dark, colorLight: pair.light, tone: null);

/// The list with a stage [id] at its end, with the next tone; null when it has it already.
List<StageDef>? added(List<StageDef> stages, String id) {
  if (stages.any((stage) => stage.id == id)) return null;
  return [...stages, withTone(StageDef(id: id, color: ''), pickStageTone(stages))];
}

/// The list with the stage [id] just after the stage [after], or first without one. `open`
/// is always first: it does not move and nothing goes before it (ADR 2026-12-17). The same
/// list, not a copy, when the stage stays where it was or either is not in it.
List<StageDef> movedAfter(List<StageDef> stages, String id, String? after) {
  final from = stages.indexWhere((stage) => stage.id == id);
  if (from < 0 || id == StageId.open || id == after) return stages;
  final list = [...stages];
  final stage = list.removeAt(from);
  var to = 0;
  if (after != null) {
    final at = list.indexWhere((other) => other.id == after);
    if (at < 0) return stages;
    to = at + 1;
  }
  if (to == 0 && list.isNotEmpty && list.first.id == StageId.open) to = 1;
  list.insert(to, stage);
  return to == from ? stages : list;
}

/// The list with what [edit] makes of the stage [id].
List<StageDef> edited(List<StageDef> stages, String id, StageDef Function(StageDef) edit) => [
  for (final stage in stages) stage.id == id ? edit(stage) : stage,
];

/// The list without the stage [id].
List<StageDef> without(List<StageDef> stages, String id) => [
  for (final stage in stages)
    if (stage.id != id) stage,
];
