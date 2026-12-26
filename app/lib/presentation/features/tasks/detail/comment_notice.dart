import 'package:nudo/domain/tasks/stage.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo_api/nudo_api.dart';

/// What to say once a comment is added to [task], as it was before: the texts of the TUI.
/// Answering the last open question of a task in `needs-input` makes the server move it back
/// to `open`.
String commentNotice(Translations t, Task task, {CommentId? replyTo}) {
  final open = openQuestions(task);
  if (task.stage == StageId.needsInput && open.length == 1 && open.single.id == replyTo) {
    return t.tasks.commentAddedOpen;
  }
  return task.stage == StageId.ready ? t.tasks.commentAddedReady : t.tasks.commentAdded;
}
