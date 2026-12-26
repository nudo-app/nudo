import 'package:nudo_api/nudo_api.dart';

/// What the user may do with the comments of a task: the rule of the server, to offer only
/// what it accepts (ADR 2026-12-25, a comment is edited only by its author). The twin of
/// `comment_rights.rs` in the TUI.
class CommentRights {
  const CommentRights({this.user, this.owner = false});

  /// The id of the user, `null` until the server says who the user is: everything is offered
  /// then, and the server decides.
  final String? user;

  /// Whether the user owns the project of the task.
  final bool owner;

  /// Only who wrote it, and the owner for a comment with no account.
  bool edits(Comment comment) =>
      user == null || (comment.createdBy == null ? owner : comment.createdBy == user);

  /// Who wrote it, and the owner.
  bool deletes(Comment comment) => owner || edits(comment);
}
