import 'package:flutter_test/flutter_test.dart';
import 'package:nudo/domain/tasks/comment_rights.dart';

import '../../support/fakes.dart';

void main() {
  final mine = aComment('1').copyWith(createdBy: 'me');
  final theirs = aComment('2').copyWith(createdBy: 'other');
  final noAccount = aComment('3');

  /// (edits, deletes) of each comment: mine, theirs and the one with no account.
  List<(bool, bool)> matrix(CommentRights rights) => [
    for (final comment in [mine, theirs, noAccount])
      (rights.edits(comment), rights.deletes(comment)),
  ];

  const all = (true, true);
  const none = (false, false);

  test('the author edits and deletes their own, and nothing else', () {
    expect(matrix(const CommentRights(user: 'me')), [all, none, none]);
  });

  test('the owner deletes any, and edits their own and those with no account', () {
    expect(matrix(const CommentRights(user: 'me', owner: true)), [all, (false, true), all]);
  });

  test('everything is offered while the user is not known', () {
    expect(matrix(const CommentRights()), [all, all, all]);
  });
}
