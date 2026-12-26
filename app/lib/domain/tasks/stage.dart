import 'package:nudo_api/nudo_api.dart';

/// The ids of the stages this build knows, as they travel on the wire.
abstract final class StageId {
  static const open = 'open';
  static const needsInput = 'needs-input';
  static const planning = 'planning';
  static const ready = 'ready';
  static const inProgress = 'in-progress';
  static const onReview = 'on-review';

  /// A stage that the server itself could not read.
  static const unknown = 'unknown';
}

/// The definition of [stage] in [project], if the project has it.
StageDef? stageDefOf(ProjectSummary? project, String stage) {
  for (final def in project?.stages ?? const <StageDef>[]) {
    if (def.id == stage) return def;
  }
  return null;
}

/// Whether [project] has a factory: some stage other than the two every project has.
bool hasFactory(ProjectSummary? project) =>
    project?.stages.any((def) => def.id != StageId.open && def.id != StageId.needsInput) ?? false;

/// Whether [task] was completed while being worked on: from a stage of the factory, not
/// while waiting for the user or still being planned (ADR 0099). The twin of
/// `StageId::finished_in_factory` in `nudo-core`.
bool finishedInFactory(Task task) => !const {
  null,
  StageId.open,
  StageId.needsInput,
  StageId.planning,
  StageId.ready,
  StageId.unknown,
}.contains(task.completedFrom);

/// The questions of [task] still open: not withdrawn, and with no comment that replies to
/// them directly. The twin of `Task::open_questions` in `nudo-core` (ADR 0103).
List<Comment> openQuestions(Task task) {
  final answered = {for (final comment in task.comments) ?comment.replyTo};
  return [
    for (final comment in task.comments)
      if (comment.kind == CommentKind.question &&
          comment.withdrawnAt == null &&
          !answered.contains(comment.id))
        comment,
  ];
}

/// What handing [Task] over to the agents, or taking it back, would do.
sealed class Handover {
  const Handover();
}

/// The task moves to [stage], or to no stage when it is null.
final class HandoverTo extends Handover {
  const HandoverTo(this.stage, {this.openIssue});

  final String? stage;

  /// The issue of a `ready` task that goes back to `open` and is still open on the forge.
  final String? openIssue;
}

/// Nothing is written: the task is completed.
final class HandoverCompleted extends Handover {
  const HandoverCompleted();
}

/// Nothing is written: the task is in [stage], which cannot be toggled.
final class HandoverInStage extends Handover {
  const HandoverInStage(this.stage);

  final String stage;
}

/// The rules of the `o` key of the TUI (`open_target`).
Handover handOver(Task task) {
  if (task.completedAt != null) return const HandoverCompleted();
  return switch (task.stage) {
    null => HandoverTo(openQuestions(task).isEmpty ? StageId.open : StageId.needsInput),
    StageId.open || StageId.needsInput => const HandoverTo(null),
    StageId.ready => HandoverTo(StageId.open, openIssue: _openIssue(task)),
    final other => HandoverInStage(other),
  };
}

/// What [handOverMany] would do with several tasks.
typedef HandoverMany = ({
  /// What is written, in the order of the tasks.
  List<(Task, HandoverTo)> targets,

  /// How many are left as they are.
  int skipped,

  /// The first task that cannot be toggled, and why: what to say when none can.
  (Task, Handover)? blocked,
});

/// The rules of `o` over several tasks in the TUI (`toggle_open`). When some have no stage,
/// only those move, to `open` or `needs-input`; when none lacks one, each does what it would
/// do alone. Completed tasks and those in another stage are left as they are.
HandoverMany handOverMany(List<Task> tasks) {
  final anyWithout = tasks.any((task) => task.stage == null);
  final targets = <(Task, HandoverTo)>[];
  (Task, Handover)? blocked;
  for (final task in tasks) {
    switch (handOver(task)) {
      case final HandoverTo to:
        if (!anyWithout || task.stage == null) targets.add((task, to));
      case final other:
        blocked ??= (task, other);
    }
  }
  return (targets: targets, skipped: tasks.length - targets.length, blocked: blocked);
}

/// How to name the first linked issue not known to be closed: `issues/12`, else its URL.
String? _openIssue(Task task) {
  for (final link in task.links) {
    if (link.kind != LinkKind.issue) continue;
    if (link.state != LinkState.open && link.state != LinkState.unknown) continue;
    final segments = Uri.tryParse(link.url)?.pathSegments ?? const <String>[];
    return switch (segments) {
      [..., final marker, final number] when int.tryParse(number) != null => '$marker/$number',
      _ => link.url,
    };
  }
  return null;
}
