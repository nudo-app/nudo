import 'wire_time.dart';

/// A wall-clock time with no date and no time zone (`09:30:00`), as the server writes a
/// `NaiveTime` (ADR 0054). Never a `DateTime`.
final class LocalTime implements Comparable<LocalTime> {
  const LocalTime(this.hour, this.minute, [this.second = 0, this.microsecond = 0]);

  /// Reads `HH:MM[:SS[.fraction]]`. Digits below a microsecond are dropped.
  factory LocalTime.parse(String text) {
    final match = _pattern.firstMatch(text);
    if (match == null) {
      throw FormatException('Not a time (HH:MM:SS)', text);
    }
    final fraction = match.group(4);
    return LocalTime(
      int.parse(match.group(1)!),
      int.parse(match.group(2)!),
      int.parse(match.group(3) ?? '0'),
      fraction == null ? 0 : int.parse(fraction.padRight(6, '0').substring(0, 6)),
    );
  }

  factory LocalTime.fromJson(String json) => LocalTime.parse(json);

  static final _pattern = RegExp(r'^(\d{2}):(\d{2})(?::(\d{2})(?:\.(\d{1,9}))?)?$');

  final int hour;
  final int minute;
  final int second;
  final int microsecond;

  String toJson() => toString();

  @override
  int compareTo(LocalTime other) {
    final mine = [hour, minute, second, microsecond];
    final theirs = [other.hour, other.minute, other.second, other.microsecond];
    for (var i = 0; i < mine.length; i++) {
      final byPart = mine[i].compareTo(theirs[i]);
      if (byPart != 0) return byPart;
    }
    return 0;
  }

  @override
  bool operator ==(Object other) =>
      other is LocalTime &&
      other.hour == hour &&
      other.minute == minute &&
      other.second == second &&
      other.microsecond == microsecond;

  @override
  int get hashCode => Object.hash(hour, minute, second, microsecond);

  @override
  String toString() {
    String pad(int n) => n.toString().padLeft(2, '0');
    return '${pad(hour)}:${pad(minute)}:${pad(second)}${fractionOfSecond(microsecond)}';
  }
}
