import 'package:flutter_test/flutter_test.dart';
import 'package:nudo/domain/tasks/comments.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;

import '../../support/fakes.dart';

void main() {
  List<String> threadOf(List<Comment> comments) => [
    for (final comment in threadedComments(aTask('t1').copyWith(comments: comments)))
      comment.id.value,
  ];

  test('each comment is followed by its replies, and theirs, oldest first', () {
    final comments = [
      aComment('a'),
      aComment('b'),
      aComment('a1', replyTo: 'a'),
      aComment('a1x', replyTo: 'a1'),
      aComment('a2', replyTo: 'a'),
    ];

    expect(threadOf(comments), ['a', 'a1', 'a1x', 'a2', 'b']);
  });

  test('a reply whose comment was deleted stands where it was written', () {
    expect(threadOf([aComment('a'), aComment('b', replyTo: 'gone'), aComment('c')]), [
      'a',
      'b',
      'c',
    ]);
  });

  test('replies that answer each other go at the end, once each', () {
    final comments = [aComment('x', replyTo: 'y'), aComment('y', replyTo: 'x'), aComment('a')];

    expect(threadOf(comments), ['a', 'x', 'y']);
  });

  test('the chosen option is the one a direct reply names', () {
    final question = aComment('q', options: ['Yes', 'No']);
    int? chosen(List<Comment> replies) =>
        chosenOption(question, aTask('t1').copyWith(comments: [question, ...replies]));

    expect(chosen([]), isNull);
    expect(chosen([aComment('r', replyTo: 'q', body: ' No ')]), 1);
    expect(chosen([aComment('r', replyTo: 'q', body: 'Maybe')]), isNull);
    // A reply to a reply answers that one, not the question.
    expect(chosen([aComment('r', body: 'No', replyTo: 'other')]), isNull);
  });

  test('the author is the name of the user, not that of the administrator account', () {
    expect(defaultAuthor(aUser(name: 'admin', isAdmin: true)), '');
    expect(defaultAuthor(aUser(name: 'Ana')), 'Ana');
    expect(defaultAuthor(null), '');
  });

  test('the name in comments of the device goes before the account\'s', () {
    expect(commentAuthor('Ana Ruiz', aUser()), 'Ana Ruiz');
    expect(commentAuthor('Ana Ruiz', null), 'Ana Ruiz');
    expect(commentAuthor('', aUser()), 'Diego');
    expect(commentAuthor('', aUser(name: 'admin', isAdmin: true)), '');
  });
}
