// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'package:freezed_annotation/freezed_annotation.dart';

import 'event.dart';

part 'event_envelope.freezed.dart';

/// The `data` of every `/events` message: the event's own fields, flat, and the session
/// of the request that caused it, if that request sent [`SESSION_HEADER`].
@Freezed(fromJson: false, toJson: false)
abstract class EventEnvelope with _$EventEnvelope {
  const EventEnvelope._();

  const factory EventEnvelope({required Event event, String? cursor, String? sessionId}) =
      _EventEnvelope;

  /// Reads the event from the same map, which also carries the other keys.
  factory EventEnvelope.fromJson(Map<String, dynamic> json) => EventEnvelope(
    event: Event.fromJson(json),
    cursor: json['cursor'] as String?,
    sessionId: json['session_id'] as String?,
  );

  Map<String, dynamic> toJson() => {...event.toJson(), 'cursor': ?cursor, 'session_id': ?sessionId};
}
