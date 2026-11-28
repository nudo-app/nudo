import 'package:json_annotation/json_annotation.dart';

/// The fraction of a second as the server writes it (chrono's `AutoSi`): nothing for a
/// whole second, 3 digits for whole milliseconds, otherwise 6.
String fractionOfSecond(int microsecond) {
  if (microsecond == 0) return '';
  final digits = microsecond.toString().padLeft(6, '0');
  return microsecond % 1000 == 0 ? '.${digits.substring(0, 3)}' : '.$digits';
}

/// [value] in UTC as the server writes a `DateTime<Utc>`: `2026-11-09T10:20:30.123456Z`.
/// Dart keeps microseconds and the server nanoseconds: the loss is accepted (ADR 0067).
String formatUtc(DateTime value) {
  final utc = value.toUtc();
  String pad(int n, [int width = 2]) => n.toString().padLeft(width, '0');
  final microsecond = utc.millisecond * 1000 + utc.microsecond;
  return '${pad(utc.year, 4)}-${pad(utc.month)}-${pad(utc.day)}'
      'T${pad(utc.hour)}:${pad(utc.minute)}:${pad(utc.second)}${fractionOfSecond(microsecond)}Z';
}

/// Reads a timestamp into UTC. `DateTime.parse` drops the digits below a microsecond.
DateTime parseUtc(String text) => DateTime.parse(text).toUtc();

/// A `DateTime<Utc>` on the wire.
class UtcConverter implements JsonConverter<DateTime, String> {
  const UtcConverter();

  @override
  DateTime fromJson(String json) => parseUtc(json);

  @override
  String toJson(DateTime object) => formatUtc(object);
}

/// An `Option<DateTime<Utc>>` on the wire.
class NullableUtcConverter implements JsonConverter<DateTime?, String?> {
  const NullableUtcConverter();

  @override
  DateTime? fromJson(String? json) => json == null ? null : parseUtc(json);

  @override
  String? toJson(DateTime? object) => object == null ? null : formatUtc(object);
}
