/// A calendar date with no time and no time zone (`2026-11-28`), as the server writes a
/// `NaiveDate`. Never a `DateTime`: a date is not an instant (ADR 0054).
final class LocalDate implements Comparable<LocalDate> {
  const LocalDate(this.year, this.month, this.day);

  /// Reads `YYYY-MM-DD`.
  factory LocalDate.parse(String text) {
    final match = _pattern.firstMatch(text);
    if (match == null) {
      throw FormatException('Not a date (YYYY-MM-DD)', text);
    }
    return LocalDate(
      int.parse(match.group(1)!),
      int.parse(match.group(2)!),
      int.parse(match.group(3)!),
    );
  }

  factory LocalDate.fromJson(String json) => LocalDate.parse(json);

  /// The date that the wall clock of [value]'s own time zone shows.
  factory LocalDate.fromDateTime(DateTime value) => LocalDate(value.year, value.month, value.day);

  static final _pattern = RegExp(r'^(\d{4})-(\d{2})-(\d{2})$');

  final int year;
  final int month;
  final int day;

  String toJson() => toString();

  @override
  int compareTo(LocalDate other) {
    final byYear = year.compareTo(other.year);
    if (byYear != 0) return byYear;
    final byMonth = month.compareTo(other.month);
    return byMonth != 0 ? byMonth : day.compareTo(other.day);
  }

  @override
  bool operator ==(Object other) =>
      other is LocalDate && other.year == year && other.month == month && other.day == day;

  @override
  int get hashCode => Object.hash(year, month, day);

  @override
  String toString() {
    String pad(int n, int width) => n.toString().padLeft(width, '0');
    return '${pad(year, 4)}-${pad(month, 2)}-${pad(day, 2)}';
  }
}
