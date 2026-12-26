import 'package:flutter_test/flutter_test.dart';
import 'package:nudo/domain/tasks/stage.dart';
import 'package:nudo_api/nudo_api.dart';

import '../../support/fakes.dart';

final _at = DateTime.utc(2026, 11, 2);

Comment _comment(
  String id, {
  CommentKind kind = CommentKind.question,
  String? replyTo,
  DateTime? withdrawnAt,
}) => Comment(
  id: CommentId(id),
  shortId: id,
  taskId: const TaskId('t1'),
  bodyMd: id,
  author: 'me',
  createdAt: _at,
  kind: kind,
  options: const [],
  replyTo: replyTo == null ? null : CommentId(replyTo),
  withdrawnAt: withdrawnAt,
);

TaskLink _link(LinkState state, {LinkKind kind = LinkKind.issue, String? url}) => TaskLink(
  id: const LinkId('l1'),
  shortId: 'l1',
  source: 'forge:github',
  kind: kind,
  remoteId: '12',
  url: url ?? 'https://forge.example/a/b/issues/12',
  title: 'An issue',
  state: state,
  name: '',
);

void main() {
  String describe(Task task) => switch (handOver(task)) {
    HandoverTo(:final stage, :final openIssue) => 'to $stage $openIssue',
    HandoverCompleted() => 'completed',
    HandoverInStage(:final stage) => 'in $stage',
  };

  test('handOver follows the rules of the TUI', () {
    final asked = [_comment('q1')];
    expect(describe(aTask('t1')), 'to open null');
    expect(describe(aTask('t1').copyWith(comments: asked)), 'to needs-input null');
    expect(describe(aTask('t1', stage: 'open')), 'to null null');
    expect(describe(aTask('t1', stage: 'needs-input')), 'to null null');
    expect(describe(aTask('t1', stage: 'ready')), 'to open null');
    for (final stage in ['planning', 'in-progress', 'on-review', 'unknown', 'own']) {
      expect(describe(aTask('t1', stage: stage)), 'in $stage');
    }
    expect(describe(aTask('t1', stage: 'open', completedAt: _at)), 'completed');
  });

  test('a ready task names its issue only while it is not known to be closed', () {
    String ready(TaskLink link) => describe(aTask('t1', stage: 'ready').copyWith(links: [link]));

    expect(ready(_link(LinkState.open)), 'to open issues/12');
    expect(ready(_link(LinkState.unknown)), 'to open issues/12');
    expect(ready(_link(LinkState.closed)), 'to open null');
    expect(ready(_link(LinkState.open, kind: LinkKind.pullRequest)), 'to open null');
    expect(
      ready(_link(LinkState.open, url: 'https://forge.example/x')),
      'to open https://forge.example/x',
    );
  });

  test('open questions are those neither withdrawn nor answered', () {
    final task = aTask('t1').copyWith(
      comments: [
        _comment('open'),
        _comment('withdrawn', withdrawnAt: _at),
        _comment('answered'),
        _comment('answer', kind: CommentKind.note, replyTo: 'answered'),
        _comment('note', kind: CommentKind.note),
      ],
    );

    expect([for (final question in openQuestions(task)) question.shortId], ['open']);
  });

  test('a project has a factory with any stage beyond the two mandatory ones', () {
    ProjectSummary withStages(List<String> ids) => aProject('p1').copyWith(
      stages: [for (final id in ids) StageDef(id: id, color: '#ffffff')],
    );

    expect(hasFactory(null), isFalse);
    expect(hasFactory(withStages(['open', 'needs-input'])), isFalse);
    expect(hasFactory(withStages(['open', 'needs-input', 'ready'])), isTrue);
  });

  test('several hand over only those with no stage, when there is one', () {
    final asked = [_comment('q1')];
    final plan = handOverMany([
      aTask('a'),
      aTask('b', stage: 'open'),
      aTask('c').copyWith(comments: asked),
      aTask('d', stage: 'ready'),
      aTask('e', completedAt: _at),
    ]);

    expect(
      [for (final (task, to) in plan.targets) '${task.id.value} ${to.stage}'],
      ['a open', 'c needs-input'],
    );
    expect(plan.skipped, 3);
  });

  test('several with a stage each do what they would do alone', () {
    final plan = handOverMany([
      aTask('a', stage: 'open'),
      aTask('b', stage: 'needs-input'),
      aTask('c', stage: 'ready'),
      aTask('d', stage: 'in-progress'),
      aTask('e', stage: 'open', completedAt: _at),
    ]);

    expect(
      [for (final (task, to) in plan.targets) '${task.id.value} ${to.stage}'],
      ['a null', 'b null', 'c open'],
    );
    expect(plan.skipped, 2);
  });

  test('when none can be handed over, the first one says why', () {
    final plan = handOverMany([
      aTask('a', stage: 'in-progress'),
      aTask('b', stage: 'open', completedAt: _at),
    ]);

    expect(plan.targets, isEmpty);
    expect(plan.blocked?.$1.id, const TaskId('a'));
    expect(plan.blocked?.$2, isA<HandoverInStage>());
  });
}
