import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/tasks/stage.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/tasks/labels/label_chip.dart';
import 'package:nudo_api/nudo_api.dart';

/// The name to show for the stage [id]: the one the project gave it in [def], else the
/// translated one of the stages this build knows, else the id (as the CLI does).
String stageName(Translations t, String id, StageDef? def) {
  final names = t.tasks.stageNames;
  return def?.name ??
      switch (id) {
        StageId.open => names.open,
        StageId.needsInput => names.needsInput,
        StageId.planning => names.planning,
        StageId.ready => names.ready,
        StageId.inProgress => names.inProgress,
        StageId.onReview => names.onReview,
        StageId.unknown => names.unknown,
        _ => id,
      };
}

/// The colour of a stage: the one the server filled in for the background of [scheme]
/// (ADR 0137). A server that sends no light one gives the dark one.
Color stageColor(StageDef? def, ColorScheme scheme) {
  final light = scheme.brightness == Brightness.light ? def?.colorLight : null;
  return parseLabelColor(light ?? def?.color) ?? scheme.onSurfaceVariant;
}
