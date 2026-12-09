import 'dart:async';
import 'dart:convert';
import 'dart:math';
import 'dart:typed_data';

import 'package:dio/dio.dart';

import 'nudo_api_exception.dart';
import 'wire/wire.dart';

/// Why the live connection is down (the twin of `Offline` in the TUI).
enum OfflineReason {
  /// The server rejected the token (401).
  unauthorized,

  /// The server knows the token and its session was revoked (401 `session_revoked`). It does
  /// not pass: the stream stops trying.
  revoked,

  /// The server refused access (403).
  forbidden,

  /// The server blocked this address for failing too often (429).
  blocked,

  /// No response at all: connection refused, DNS failure or timeout.
  unreachable,

  /// Any other non-success status, in [LiveDisconnected.status].
  status,

  /// The stream was open and then closed or went silent.
  dropped,
}

/// What the stream tells; the app turns it into state.
sealed class LiveEvent {
  const LiveEvent();
}

/// The stream is open. Always followed by a [LiveChanged]: reload what the app shows.
final class LiveConnected extends LiveEvent {
  const LiveConnected();
}

/// The stream is down, for [reason]; it is opened again after a pause unless the reason is
/// [OfflineReason.revoked], which ends the stream.
final class LiveDisconnected extends LiveEvent {
  const LiveDisconnected(this.reason, {this.status});

  final OfflineReason reason;

  /// The HTTP status, for [OfflineReason.status].
  final int? status;
}

/// Something changed on the server; reload. It says nothing about what, which is also the
/// case for a resync and for the reload after connecting.
final class LiveChanged extends LiveEvent {
  const LiveChanged();
}

/// How a task changed.
enum ChangeKind { created, updated, deleted }

/// Another session created, updated or deleted a task; reload. Which task and how is only
/// for a highlight.
final class LiveTaskChanged extends LiveEvent {
  const LiveTaskChanged({required this.id, required this.projectId, required this.kind});

  final TaskId id;
  final ProjectId projectId;
  final ChangeKind kind;
}

/// Pauses and limits of the stream (the constants of `tui/runtime/live.rs`), apart so that
/// tests can use short ones.
class EventsPolicy {
  const EventsPolicy({
    this.retry = const Duration(seconds: 3),
    this.maxRetry = const Duration(seconds: 60),
    this.authRetry = const Duration(seconds: 30),
    this.connectTimeout = const Duration(seconds: 10),
    this.silenceLimit = const Duration(seconds: 40),
    this.maxLineBytes = 4 << 20,
  });

  /// The first pause between two attempts to connect; it doubles with every failure in a row.
  final Duration retry;

  /// The longest pause between two attempts to connect.
  final Duration maxRetry;

  /// The pause when the token is refused: it keeps failing until the token is fixed.
  final Duration authRetry;

  /// How long to wait for the server to answer.
  final Duration connectTimeout;

  /// The server sends a keep-alive every 15 s. A network that vanishes closes nothing, so
  /// after this long without a single byte the connection is taken as dead.
  final Duration silenceLimit;

  /// The longest line that is kept; a longer one is dropped, and the event it belonged to
  /// counts as a change.
  final int maxLineBytes;
}

/// Follows `/events` over [dio] (which adds the headers and converts the errors), and opens
/// it again whenever it fails or ends, until the subscription is cancelled or the server says
/// the session is revoked. The events of session [ownSession] are dropped: the reload after a
/// write shows them already. Reconnection follows `tui/runtime/live.rs`, without its renewal
/// every 600 s (cancelling the request closes the socket here).
///
/// [random] draws the jitter of the pauses.
Stream<LiveEvent> followEvents(
  Dio dio, {
  required String ownSession,
  EventsPolicy policy = const EventsPolicy(),
  Random? random,
}) {
  final follower = _Follower(dio, ownSession, policy, random ?? Random());
  late final StreamController<LiveEvent> controller;
  controller = StreamController<LiveEvent>(
    onListen: () => unawaited(follower.run(controller)),
    onCancel: follower.stop,
  );
  return controller.stream;
}

class _Follower {
  _Follower(this._dio, this._own, this._policy, this._random);

  final Dio _dio;
  final String _own;
  final EventsPolicy _policy;
  final Random _random;

  var _stopped = false;
  CancelToken? _request;
  Completer<void>? _sleeping;
  Timer? _timer;

  void stop() {
    _stopped = true;
    _request?.cancel();
    _timer?.cancel();
    final sleeping = _sleeping;
    if (sleeping != null && !sleeping.isCompleted) sleeping.complete();
  }

  Future<void> run(StreamController<LiveEvent> out) async {
    var failures = 0;
    while (!_stopped) {
      LiveDisconnected down;
      final request = _request = CancelToken();
      try {
        final body = await _open(request);
        out.add(const LiveConnected());
        out.add(const LiveChanged());
        final broughtBytes = _Counter();
        try {
          await _read(body, request, out, broughtBytes);
        } on Object {
          // A stream that fails in the middle, or that was cancelled for its silence, is a
          // stream that closed.
        }
        if (_stopped) break;
        if (broughtBytes.any) failures = 0;
        down = const LiveDisconnected(OfflineReason.dropped);
      } on NudoApiException catch (error) {
        if (_stopped) break;
        down = _disconnection(error);
      } on Object {
        if (_stopped) break;
        down = const LiveDisconnected(OfflineReason.unreachable);
      }
      request.cancel();
      out.add(down);
      if (down.reason == OfflineReason.revoked) break;
      final pause = switch (down.reason) {
        OfflineReason.unauthorized ||
        OfflineReason.forbidden ||
        OfflineReason.blocked => _policy.authRetry,
        _ => _backoff(failures++),
      };
      await _sleep(_jittered(pause));
    }
    if (!out.isClosed) await out.close();
  }

  Future<ResponseBody> _open(CancelToken request) async {
    final response = await _dio
        .get<ResponseBody>(
          '/events',
          options: Options(
            responseType: ResponseType.stream,
            // No timeout between chunks: the silence is watched by `_read`.
            receiveTimeout: Duration.zero,
            headers: {'Accept': 'text/event-stream'},
          ),
          cancelToken: request,
        )
        .timeout(
          _policy.connectTimeout,
          onTimeout: () {
            request.cancel();
            throw NudoApiException(
              requestOptions: RequestOptions(path: '/events', baseUrl: _dio.options.baseUrl),
              kind: NudoApiExceptionKind.timeout,
            );
          },
        );
    return response.data!;
  }

  Duration _backoff(int failures) {
    final pause = _policy.retry * pow(2, min(failures, 30)).toInt();
    return pause > _policy.maxRetry ? _policy.maxRetry : pause;
  }

  /// [pause] plus or minus up to a fifth of it: clients that lost the network together
  /// would otherwise all come back together.
  Duration _jittered(Duration pause) =>
      Duration(microseconds: (pause.inMicroseconds * (0.8 + 0.4 * _random.nextDouble())).round());

  Future<void> _sleep(Duration pause) {
    if (_stopped) return Future.value();
    final sleeping = _sleeping = Completer<void>();
    _timer = Timer(pause, sleeping.complete);
    return sleeping.future;
  }

  LiveDisconnected _disconnection(NudoApiException error) => switch (error.kind) {
    NudoApiExceptionKind.sessionRevoked => const LiveDisconnected(OfflineReason.revoked),
    NudoApiExceptionKind.unauthorized => const LiveDisconnected(OfflineReason.unauthorized),
    NudoApiExceptionKind.forbidden => const LiveDisconnected(OfflineReason.forbidden),
    NudoApiExceptionKind.tooManyAttempts => const LiveDisconnected(OfflineReason.blocked),
    NudoApiExceptionKind.unreachable ||
    NudoApiExceptionKind.timeout => const LiveDisconnected(OfflineReason.unreachable),
    _ => LiveDisconnected(OfflineReason.status, status: error.statusCode),
  };

  /// Sends the events of an open stream until it ends, fails or goes silent.
  Future<void> _read(
    ResponseBody body,
    CancelToken request,
    StreamController<LiveEvent> out,
    _Counter counter,
  ) async {
    final parser = _Parser(_own);
    // Cancelling the request ends the stream with an error, which the caller takes as a
    // stream that closed.
    Timer? watchdog;
    void rearm() {
      watchdog?.cancel();
      watchdog = Timer(_policy.silenceLimit, request.cancel);
    }

    rearm();
    final bytes = body.stream.map((chunk) {
      counter.any = true;
      rearm();
      return chunk;
    });
    try {
      await for (final line in splitLines(bytes, _policy.maxLineBytes)) {
        if (_stopped) return;
        final event = parser.line(line);
        if (event != null) out.add(event);
      }
    } finally {
      watchdog?.cancel();
    }
  }
}

class _Counter {
  var any = false;
}

/// The lines of [chunks], without their end (`\n` or `\r\n`). A line of more than [max] bytes
/// is dropped, so that a peer that never sends a newline cannot make one grow without limit:
/// the parser reads the empty line that ends its event as a change. The stream ends at the
/// first line that is not UTF-8, as at a failure.
Stream<String> splitLines(Stream<List<int>> chunks, int max) async* {
  final line = BytesBuilder(copy: false);
  var dropping = false;
  await for (final chunk in chunks) {
    var start = 0;
    while (start < chunk.length) {
      final end = chunk.indexOf(10, start);
      final stop = end < 0 ? chunk.length : end;
      if (!dropping) {
        line.add(
          chunk is Uint8List
              ? Uint8List.sublistView(chunk, start, stop)
              : chunk.sublist(start, stop),
        );
        if (line.length > max) {
          line.clear();
          dropping = true;
        }
      }
      if (end < 0) break;
      if (dropping) {
        dropping = false;
      } else {
        var bytes = line.takeBytes();
        if (bytes.isNotEmpty && bytes.last == 13) {
          bytes = Uint8List.sublistView(bytes, 0, bytes.length - 1);
        }
        try {
          yield utf8.decode(bytes);
        } on FormatException {
          return;
        }
      }
      start = end + 1;
    }
  }
  // The end of the stream, in the middle of a line.
  if (!dropping && line.length > 0) {
    try {
      yield utf8.decode(line.takeBytes());
    } on FormatException {
      return;
    }
  }
}

/// Turns the lines of the stream into events. The `event:` line comes first and its `data:`
/// line follows.
class _Parser {
  _Parser(this._own);

  /// This session, whose events are dropped.
  final String _own;

  /// The name of the event whose data has not come yet.
  String? _name;

  LiveEvent? line(String line) {
    if (line.startsWith('event:')) {
      // A name whose data never came still means something changed.
      final previous = _name;
      _name = line.substring('event:'.length).trim();
      return previous == null ? null : const LiveChanged();
    } else if (line.startsWith('data:')) {
      final name = _name;
      _name = null;
      return name == null ? null : _event(name, line.substring('data:'.length).trim());
    } else if (line.isEmpty) {
      final name = _name;
      _name = null;
      return name == null ? null : const LiveChanged();
    }
    return null; // A comment (the keep-alive) or a field nobody uses.
  }

  /// Turns an event of the stream into what the app cares about, or into nothing if this
  /// session caused it. An event without a session is someone else's. Anything that is not a
  /// task event, or does not parse (a newer server's, for one), is just a [LiveChanged]; a
  /// `comment_added` is nothing, as the `task_updated` before it already said (ADR 0100).
  LiveEvent? _event(String name, String data) {
    final EventEnvelope envelope;
    try {
      envelope = EventEnvelope.fromJson(jsonDecode(data) as Map<String, dynamic>);
    } on Object {
      return const LiveChanged();
    }
    if (envelope.sessionId == _own) return null;
    return switch (envelope.event) {
      EventTaskCreated(:final task) when name == 'task_created' => LiveTaskChanged(
        id: task.id,
        projectId: task.projectId,
        kind: ChangeKind.created,
      ),
      EventTaskUpdated(:final task) when name == 'task_updated' => LiveTaskChanged(
        id: task.id,
        projectId: task.projectId,
        kind: ChangeKind.updated,
      ),
      EventTaskDeleted(:final id, :final projectId) when name == 'task_deleted' => LiveTaskChanged(
        id: id,
        projectId: projectId,
        kind: ChangeKind.deleted,
      ),
      // The `task_updated` of the same write already told the app to reload.
      EventCommentAdded() when name == 'comment_added' => null,
      _ => const LiveChanged(),
    };
  }
}
