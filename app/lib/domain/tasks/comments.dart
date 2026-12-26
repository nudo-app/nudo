import 'package:nudo_api/nudo_api.dart';

/// The comments of [task] in threads: each one, oldest first, followed by its replies, each
/// of those followed by its own, and so on. A reply whose comment is not among them
/// (deleted) stands where it was written. The twin of `Task::threaded_comments` in
/// `nudo-core`.
List<Comment> threadedComments(Task task) {
  final present = {for (final comment in task.comments) comment.id};
  final replies = <CommentId, List<Comment>>{};
  for (final comment in task.comments) {
    if (comment.replyTo case final parent?) (replies[parent] ??= []).add(comment);
  }
  final threaded = <Comment>[];
  final pushed = <CommentId>{};
  // A comment already pushed is not pushed again, so a loop of replies cannot run forever.
  void push(Comment comment) {
    if (!pushed.add(comment.id)) return;
    threaded.add(comment);
    replies[comment.id]?.forEach(push);
  }

  task.comments.where((comment) => !present.contains(comment.replyTo)).forEach(push);
  // Only replies that answer each other in a loop are left; they go at the end.
  task.comments.forEach(push);
  return threaded;
}

/// The option of [question] that a direct reply to it names, as an index in its options.
/// The twin of `chosen_option` in the TUI.
int? chosenOption(Comment question, Task task) {
  for (final answer in task.comments) {
    if (answer.replyTo != question.id) continue;
    final body = answer.bodyMd.trim();
    final option = question.options.indexWhere((option) => option.trim() == body);
    if (option >= 0) return option;
  }
  return null;
}

/// The name the account of the administrator always has, which says nothing about who it is.
const _adminName = 'admin';

/// The author of the comments of [me]: their name, or empty when it is not known or is that
/// of the administrator's account, which cannot be renamed.
String defaultAuthor(User? me) =>
    me == null || (me.isAdmin && me.name == _adminName) ? '' : me.name;

/// The author of what [me] writes on a device whose "name in comments" is [commentName]:
/// that name, or [defaultAuthor] when it is empty.
String commentAuthor(String commentName, User? me) =>
    commentName.isEmpty ? defaultAuthor(me) : commentName;
