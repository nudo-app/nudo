import 'package:intl/intl.dart';
import 'package:nudo/i18n/strings.g.dart';

/// A calendar day label relative to [today]: today, tomorrow, yesterday, the
/// weekday for the next 2 to 6 days (a week away would repeat today's weekday),
/// and otherwise the date.
///
/// Only the year, month and day of [date] and [today] count. [today] comes from
/// the client, in its time zone, never from the server. A `LocalDate` of the
/// wire types is passed as a `DateTime` until the Dart type exists.
String relativeDate(Translations t, String locale, DateTime date, DateTime today) {
  final days = _day(date).difference(_day(today)).inDays;
  return switch (days) {
    0 => t.common.today,
    1 => t.common.tomorrow,
    -1 => t.common.yesterday,
    >= 2 && <= 6 => DateFormat.EEEE(locale).format(date),
    _ => DateFormat.MMMEd(locale).format(date),
  };
}

/// A wall-clock time in the locale's convention.
String formatTime(String locale, int hour, int minute) {
  return DateFormat.Hm(locale).format(DateTime(2000, 1, 1, hour, minute));
}

// Midnight UTC of the calendar day, so a daylight saving change is not a day.
DateTime _day(DateTime d) => DateTime.utc(d.year, d.month, d.day);
