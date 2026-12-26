import 'dart:async';
import 'dart:convert';
import 'dart:io';
import 'dart:math';

import 'package:dio/dio.dart';
import 'package:fake_async/fake_async.dart';
import 'package:nudo_api/nudo_api.dart';
import 'package:nudo_api/src/events.dart' show splitLines;
import 'package:test/test.dart';

import 'exception_test.dart' show FakeClientException;
import 'support/fake_adapter.dart';

const own = '00000000-0000-7000-8000-000000000001';
const other = '00000000-0000-7000-8000-000000000002';
const taskId = '0190a8a0-0000-7000-8000-000000000010';
const projectId = '0190a8a0-0000-7000-8000-000000000001';

/// A random that always draws 0.5: the jitter is then exactly 1.
class _Middle implements Random {
  @override
  bool nextBool() => true;

  @override
  double nextDouble() => 0.5;

  @override
  int nextInt(int max) => 0;
}

/// A task as the server writes it.
Map<String, Object?> taskJson() =>
    (jsonDecode(File('test/fixtures/wire/task_bare.json').readAsStringSync()) as Map)['json']!
        as Map<String, Object?>;

/// The lines of one event, as nudod writes them.
String sse(String name, Map<String, Object?> data, {String? session}) =>
    'event: $name\ndata: ${jsonEncode({...data, 'type': name, 'session_id': ?session})}\n\n';

String taskEvent(String name, {String? session}) =>
    sse(name, {'task': taskJson()}, session: session);

/// One answer of `/events` per attempt; the last one repeats.
class Attempts {
  Attempts(this.answers);

  final List<FakeResponse Function()> answers;
  var count = 0;

  FakeResponse next() => answers[min(count++, answers.length - 1)]();
}

FakeResponse Function() opens(StreamController<List<int>> body) =>
    () => FakeResponse(200, stream: body.stream);

FakeResponse Function() fails(int status, String code) =>
    () => FakeResponse.error(status, code);

/// Runs [script] with the events of a client over [attempts], inside fake time.
void following(
  Attempts attempts,
  void Function(
    FakeAsync async,
    List<LiveEvent> events,
    FakeAdapter adapter,
    StreamSubscription<LiveEvent> subscription,
  )
  script, {
  EventsPolicy policy = const EventsPolicy(),
  SessionRevokedCallback? onSessionRevoked,
}) {
  fakeAsync((async) {
    final adapter = FakeAdapter((_) => attempts.next());
    final client = clientOver(adapter, onSessionRevoked: onSessionRevoked);
    final events = <LiveEvent>[];
    final subscription = client.events(policy: policy, random: _Middle()).listen(events.add);
    async.elapse(Duration.zero);
    script(async, events, adapter, subscription);
    unawaited(subscription.cancel());
    async.elapse(Duration.zero);
  });
}

String describe(LiveEvent event) => switch (event) {
  LiveConnected() => 'connected',
  LiveChanged() => 'changed',
  LiveDisconnected(:final reason, :final status) => 'down:${reason.name}${status ?? ''}',
  LiveTaskChanged(:final id, :final kind) => '${kind.name}:${id.value.substring(30)}',
};

void main() {
  group('events', () {
    test('open with the headers, connect and ask for a reload', () {
      final body = StreamController<List<int>>();
      following(Attempts([opens(body)]), (async, events, adapter, _) {
        final request = adapter.seen.single;
        expect(request.uri.path, '/events');
        expect(request.header('Accept'), 'text/event-stream');
        expect(request.header('nudo-session-id'), own);
        expect(request.header('Authorization'), 'Bearer secret');
        expect(events.map(describe), ['connected', 'changed']);
      });
    });

    test('a task of another session is told, one of this session is dropped', () {
      final body = StreamController<List<int>>();
      following(Attempts([opens(body)]), (async, events, _, _) {
        events.clear();
        body.add(utf8.encode(': keep-alive\n\n'));
        body.add(utf8.encode(taskEvent('task_created', session: other)));
        body.add(utf8.encode(taskEvent('task_updated', session: own)));
        body.add(utf8.encode(taskEvent('task_updated')));
        body.add(
          utf8.encode(sse('task_deleted', {'id': taskId, 'project_id': projectId}, session: other)),
        );
        async.elapse(Duration.zero);
        expect(events.map(describe), ['created:000010', 'updated:000010', 'deleted:000010']);
        final created = events.first as LiveTaskChanged;
        expect((created.id.value, created.projectId.value), (taskId, projectId));
      });
    });

    test('a comment added says nothing: its task_updated came first', () {
      final body = StreamController<List<int>>();
      following(Attempts([opens(body)]), (async, events, _, _) {
        events.clear();
        final comment = {
          'id': '0190a8a0-0000-7000-8000-000000000020',
          'task_id': taskId,
          'short_id': '000020',
          'body_md': 'hello',
          'author': 'someone',
          'created_at': '2026-12-09T10:00:00Z',
          'kind': 'note',
          'options': <String>[],
        };
        for (final session in [null, other, own]) {
          body.add(
            utf8.encode(
              sse('comment_added', {
                'comment': comment,
                'project_id': projectId,
                'parent_id': null,
              }, session: session),
            ),
          );
        }
        body.add(utf8.encode(taskEvent('task_updated', session: other)));
        async.elapse(Duration.zero);
        expect(events.map(describe), ['updated:000010']);
      });
    });

    test('anything else is a change', () {
      final body = StreamController<List<int>>();
      following(Attempts([opens(body)]), (async, events, _, _) {
        events.clear();
        for (final text in [
          sse('resync', {}),
          sse('project_updated', {
            'project': {'id': projectId},
          }),
          // A name that does not match its data.
          'event: task_created\ndata: {"type":"task_deleted","id":"$taskId","project_id":"$projectId"}\n\n',
          'event: future_thing\ndata: {"type":"future_thing"}\n\n',
          'event: task_created\ndata: not json\n\n',
          // A name whose data never came, twice, and once before an empty line.
          'event: a\nevent: b\n\n',
        ]) {
          body.add(utf8.encode(text));
        }
        async.elapse(Duration.zero);
        expect(events.map(describe), List.filled(7, 'changed'));
      });
    });

    test('lines may come in any chunks, with CRLF', () {
      final body = StreamController<List<int>>();
      following(Attempts([opens(body)]), (async, events, _, _) {
        events.clear();
        final bytes = utf8.encode(
          taskEvent('task_created', session: other).replaceAll('\n', '\r\n'),
        );
        for (var i = 0; i < bytes.length; i += 7) {
          body.add(bytes.sublist(i, min(i + 7, bytes.length)));
        }
        async.elapse(Duration.zero);
        expect(events.map(describe), ['created:000010']);
      });
    });

    test('a line over the limit is dropped and its event is a change', () {
      final body = StreamController<List<int>>();
      following(Attempts([opens(body)]), (async, events, _, _) {
        events.clear();
        body.add(utf8.encode('event: task_created\ndata: ${'x' * 1000}\n\n'));
        body.add(utf8.encode(taskEvent('task_created', session: other)));
        async.elapse(Duration.zero);
        expect(events.map(describe), ['changed', 'created:000010']);
      }, policy: const EventsPolicy(maxLineBytes: 800));
    });

    test('a stream that closes is opened again after 3 s, with a reload', () {
      final first = StreamController<List<int>>();
      final second = StreamController<List<int>>();
      following(Attempts([opens(first), opens(second)]), (async, events, adapter, _) {
        events.clear();
        unawaited(first.close());
        async.elapse(Duration.zero);
        async.elapse(Duration.zero);
        async.flushMicrotasks();
        expect(events.map(describe), ['down:dropped']);
        async.elapse(const Duration(seconds: 2, milliseconds: 900));
        expect(adapter.seen, hasLength(1));
        async.elapse(const Duration(milliseconds: 200));
        expect(adapter.seen, hasLength(2));
        expect(events.map(describe), ['down:dropped', 'connected', 'changed']);
      });
    });

    test('a stream with nothing for 40 s is taken as dead and cancelled', () {
      final first = StreamController<List<int>>();
      final second = StreamController<List<int>>();
      following(Attempts([opens(first), opens(second)]), (async, events, adapter, _) {
        events.clear();
        async.elapse(const Duration(seconds: 30));
        first.add(utf8.encode(': keep-alive\n\n'));
        async.elapse(const Duration(seconds: 39));
        expect(events, isEmpty);
        async.elapse(const Duration(seconds: 2));
        expect(events.map(describe), ['down:dropped']);
        expect(adapter.cancelled, hasLength(1));
        async.elapse(const Duration(seconds: 3));
        expect(adapter.seen, hasLength(2));
      });
    });

    test('failures back off from 3 s to 60 s, and a stream that spoke resets it', () {
      final speaking = StreamController<List<int>>();
      final attempts = Attempts([
        fails(500, 'internal'),
        fails(500, 'internal'),
        fails(500, 'internal'),
        fails(500, 'internal'),
        fails(500, 'internal'),
        fails(500, 'internal'),
        fails(500, 'internal'),
        opens(speaking),
        fails(500, 'internal'),
      ]);
      following(attempts, (async, events, adapter, _) {
        // The first attempt failed at once; the pauses that follow are 3, 6, 12, 24, 48, 60 and 60.
        var last = adapter.seen.length;
        for (final seconds in [3, 6, 12, 24, 48, 60, 60]) {
          async.elapse(Duration(seconds: seconds) - const Duration(milliseconds: 1));
          expect(adapter.seen.length, last, reason: 'before $seconds s');
          async.elapse(const Duration(milliseconds: 1));
          expect(adapter.seen.length, ++last, reason: 'after $seconds s');
        }
        expect(events.whereType<LiveDisconnected>(), hasLength(7));
        // The stream opened; it speaks and closes: the pause starts again at 3 s.
        speaking.add(utf8.encode(': hi\n\n'));
        unawaited(speaking.close());
        async.elapse(Duration.zero);
        async.elapse(const Duration(seconds: 3, milliseconds: 1));
        expect(adapter.seen.length, last + 1);
        expect(events.map(describe), contains('down:status500'));
      });
    });

    test('a token that is refused is retried every 30 s', () {
      following(Attempts([fails(401, 'unauthorized')]), (async, events, adapter, _) {
        expect(events.map(describe), ['down:unauthorized']);
        async.elapse(const Duration(seconds: 29));
        expect(adapter.seen, hasLength(1));
        async.elapse(const Duration(seconds: 2));
        expect(adapter.seen, hasLength(2));
        async.elapse(const Duration(seconds: 31));
        expect(adapter.seen, hasLength(3));
      });
      following(Attempts([fails(403, 'forbidden')]), (async, events, adapter, _) {
        expect(events.map(describe), ['down:forbidden']);
        async.elapse(const Duration(seconds: 31));
        expect(adapter.seen, hasLength(2));
      });
      following(Attempts([fails(429, 'too_many_attempts')]), (async, events, adapter, _) {
        expect(events.map(describe), ['down:blocked']);
        async.elapse(const Duration(seconds: 31));
        expect(adapter.seen, hasLength(2));
      });
    });

    test('a revoked session ends the stream, and the app is told', () {
      final told = <NudoApiExceptionKind>[];
      fakeAsync((async) {
        final adapter = FakeAdapter((_) => FakeResponse.error(401, 'session_revoked'));
        final client = clientOver(adapter, onSessionRevoked: told.add);
        final events = <LiveEvent>[];
        var done = false;
        client.events(random: _Middle()).listen(events.add, onDone: () => done = true);
        async.elapse(const Duration(minutes: 5));
        expect(events.map(describe), ['down:revoked']);
        expect(adapter.seen, hasLength(1));
        expect(done, isTrue);
        expect(told, [NudoApiExceptionKind.sessionRevoked]);
      });
    });

    test('other statuses and an unreachable server back off', () {
      following(Attempts([fails(502, 'x')]), (async, events, _, _) {
        expect(events.map(describe), ['down:status502']);
      });
      fakeAsync((async) {
        final adapter = FakeAdapter((request) {
          throw DioException(
            requestOptions: request.options,
            type: DioExceptionType.connectionError,
          );
        });
        final events = <LiveEvent>[];
        final subscription = clientOver(adapter).events(random: _Middle()).listen(events.add);
        async.elapse(const Duration(seconds: 4));
        expect(events.map(describe), ['down:unreachable', 'down:unreachable']);
        unawaited(subscription.cancel());
      });
    });

    test('an exception of the native adapter is an unreachable server', () {
      fakeAsync((async) {
        final adapter = FakeAdapter((_) => throw FakeClientException());
        final events = <LiveEvent>[];
        final subscription = clientOver(adapter).events(random: _Middle()).listen(events.add);
        async.elapse(Duration.zero);
        expect(events.map(describe), ['down:unreachable']);
        unawaited(subscription.cancel());
      });
    });

    test('a server that does not answer in 10 s is unreachable', () {
      final never = Completer<FakeResponse>();
      fakeAsync((async) {
        final adapter = FakeAdapter((_) => never.future);
        final events = <LiveEvent>[];
        final subscription = clientOver(adapter).events(random: _Middle()).listen(events.add);
        async.elapse(const Duration(seconds: 9));
        expect(events, isEmpty);
        async.elapse(const Duration(seconds: 2));
        expect(events.map(describe), ['down:unreachable']);
        unawaited(subscription.cancel());
      });
    });

    test('cancelling the subscription closes the connection and stops reconnecting', () {
      final body = StreamController<List<int>>();
      following(Attempts([opens(body)]), (async, events, adapter, subscription) {
        events.clear();
        unawaited(subscription.cancel());
        async.elapse(Duration.zero);
        expect(adapter.cancelled, hasLength(1));
        async.elapse(const Duration(minutes: 5));
        expect(adapter.seen, hasLength(1));
        expect(events, isEmpty);
      });
    });

    test('cancelling during the pause stops reconnecting', () {
      following(Attempts([fails(500, 'internal')]), (async, events, adapter, subscription) {
        unawaited(subscription.cancel());
        async.elapse(const Duration(minutes: 5));
        expect(adapter.seen, hasLength(1));
      });
    });
  });

  group('resuming', () {
    const resumable = 'nudo-events-resumable';
    const head = 'nudo-events-cursor';

    /// A server that resumes, with [cursor] as the newest event of its log.
    FakeResponse Function() resumes(StreamController<List<int>> body, [String? cursor]) =>
        () => FakeResponse(200, stream: body.stream, headers: {resumable: '1', head: ?cursor});

    /// A `task_updated` of [session] at [cursor].
    String at(String cursor, {String? session}) =>
        sse('task_updated', {'task': taskJson(), 'cursor': cursor}, session: session);

    /// Closes [body], which the client opens again 3 s later.
    void cut(FakeAsync async, StreamController<List<int>> body) {
      unawaited(body.close());
      async.elapse(const Duration(seconds: 10));
    }

    List<String> sent(FakeAdapter adapter) => [
      for (final request in adapter.seen) request.header('Last-Event-ID'),
    ];

    test('adopts the cursor of the header, sends it back and does not ask for a reload', () {
      final first = StreamController<List<int>>();
      final second = StreamController<List<int>>();
      following(Attempts([resumes(first, '5.1'), resumes(second, '5.1')]), (
        async,
        events,
        adapter,
        _,
      ) {
        expect(events.map(describe), ['connected', 'changed']);
        expect((events.first as LiveConnected).resumed, isFalse);
        events.clear();

        cut(async, first);

        expect(sent(adapter), ['', '5.1']);
        expect(events.map(describe), ['down:dropped', 'connected']);
        final connected = events.last as LiveConnected;
        expect((connected.resumed, connected.behind), (true, false));
      });
    });

    test('a head that moved with no events is behind, once', () {
      final bodies = List.generate(3, (_) => StreamController<List<int>>());
      following(
        Attempts([resumes(bodies[0], '5.1'), resumes(bodies[1], '7.1'), resumes(bodies[2], '7.1')]),
        (async, events, adapter, _) {
          events.clear();
          cut(async, bodies[0]);
          cut(async, bodies[1]);

          expect(sent(adapter), ['', '5.1', '7.1']);
          expect(
            [for (final e in events.whereType<LiveConnected>()) (e.resumed, e.behind)],
            [(true, true), (true, false)],
          );
        },
      );
    });

    test('every event with a cursor advances it, also those that say nothing', () {
      final bodies = List.generate(4, (_) => StreamController<List<int>>());
      following(Attempts([for (final body in bodies) resumes(body, '5.1')]), (
        async,
        events,
        adapter,
        _,
      ) {
        events.clear();
        bodies[0].add(utf8.encode(at('6.1', session: other)));
        async.elapse(Duration.zero);
        cut(async, bodies[0]);

        bodies[1].add(utf8.encode(at('7.1', session: own)));
        async.elapse(Duration.zero);
        cut(async, bodies[1]);

        final comment = {
          'id': '0190a8a0-0000-7000-8000-000000000020',
          'task_id': taskId,
          'short_id': '000020',
          'body_md': 'hello',
          'author': 'someone',
          'created_at': '2026-12-09T10:00:00Z',
          'kind': 'note',
          'options': <String>[],
        };
        bodies[2].add(
          utf8.encode(
            sse('comment_added', {
              'comment': comment,
              'project_id': projectId,
              'parent_id': null,
              'cursor': '8.1',
            }),
          ),
        );
        async.elapse(Duration.zero);
        cut(async, bodies[2]);

        expect(sent(adapter), ['', '6.1', '7.1', '8.1']);
        expect(events.whereType<LiveTaskChanged>(), hasLength(1));
      });
    });

    test('an event without a session is one that may be sent again', () {
      final body = StreamController<List<int>>();
      following(Attempts([resumes(body)]), (async, events, _, _) {
        events.clear();
        body.add(utf8.encode(at('6.1')));
        body.add(utf8.encode(at('7.1', session: other)));
        async.elapse(Duration.zero);

        expect([for (final e in events.cast<LiveTaskChanged>()) e.replayed], [true, false]);
      });
    });

    test('a resync is a change, and the stream goes on from the head', () {
      final first = StreamController<List<int>>();
      final second = StreamController<List<int>>();
      final third = StreamController<List<int>>();
      following(Attempts([resumes(first, '5.1'), resumes(second, '9.2'), resumes(third, '9.2')]), (
        async,
        events,
        adapter,
        _,
      ) {
        cut(async, first);
        events.clear();
        second.add(utf8.encode(sse('resync', {})));
        async.elapse(Duration.zero);
        expect((events.single as LiveChanged).resynced, isTrue);

        cut(async, second);

        expect(sent(adapter), ['', '5.1', '9.2']);
      });
    });

    test('a server without the header gets a reload each time, and no cursor is kept', () {
      final first = StreamController<List<int>>();
      final second = StreamController<List<int>>();
      final third = StreamController<List<int>>();
      following(Attempts([resumes(first, '5.1'), opens(second), opens(third)]), (
        async,
        events,
        adapter,
        _,
      ) {
        cut(async, first);
        events.clear();

        cut(async, second);

        expect(sent(adapter), ['', '5.1', '']);
        expect(events.map(describe), ['down:dropped', 'connected', 'changed']);
      });
    });

    test('the client resumes where its last stream got to, if it was delivered', () {
      fakeAsync((async) {
        final bodies = <StreamController<List<int>>>[];
        final adapter = FakeAdapter((_) {
          bodies.add(StreamController<List<int>>());
          return resumes(bodies.last, '5.1')();
        });
        final client = clientOver(adapter);
        StreamSubscription<LiveEvent> listen() => client.events(random: _Middle()).listen((_) {});

        final first = listen();
        async.elapse(Duration.zero);
        bodies.last.add(utf8.encode(at('6.1', session: other)));
        async.elapse(Duration.zero);
        // Cancelled before this one reaches its listener.
        bodies.last.add(utf8.encode(at('7.1', session: other)));
        unawaited(first.cancel());
        async.elapse(Duration.zero);

        final second = listen();
        async.elapse(Duration.zero);
        unawaited(second.cancel());

        expect(sent(adapter), ['', '6.1']);
      });
    });
  });

  group('splitLines', () {
    Future<List<String>> lines(List<List<int>> chunks, [int max = 1000]) =>
        splitLines(Stream.fromIterable(chunks), max).toList();

    test('splits on newlines across chunks and trims the carriage return', () async {
      expect(await lines([utf8.encode('a\nb'), utf8.encode('c\r\n\nd\n')]), ['a', 'bc', '', 'd']);
    });

    test('keeps a multi-byte character cut between chunks', () async {
      final bytes = utf8.encode('€\n');
      expect(await lines([bytes.sublist(0, 1), bytes.sublist(1)]), ['€']);
    });

    test('a last line without newline is kept', () async {
      expect(await lines([utf8.encode('a\nb')]), ['a', 'b']);
    });

    test('a line over the limit is dropped up to its end', () async {
      expect(
        await lines([utf8.encode('ok\n${'x' * 20}'), utf8.encode('${'y' * 20}\nafter\n')], 10),
        ['ok', 'after'],
      );
    });

    test('ends at a line that is not UTF-8', () async {
      expect(
        await lines([
          utf8.encode('a\n'),
          [0xff, 10],
          utf8.encode('b\n'),
        ]),
        ['a'],
      );
    });
  });
}
