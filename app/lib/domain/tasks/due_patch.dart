import 'package:nudo_api/nudo_api.dart';

/// The quick choices of a due date, relative to the device's today.
enum DuePreset { today, tomorrow, nextMonday }

/// The date of [preset] when today is [today]. "Next Monday" is the first Monday after today:
/// said on a Monday it is 7 days away, never today.
LocalDate presetDate(DuePreset preset, LocalDate today) => switch (preset) {
  DuePreset.today => today,
  DuePreset.tomorrow => addDays(today, 1),
  DuePreset.nextMonday => addDays(today, _daysToNextMonday(today)),
};

int _daysToNextMonday(LocalDate today) {
  final gap = (DateTime.monday - _weekday(today)) % 7;
  return gap == 0 ? 7 : gap;
}

int _weekday(LocalDate date) => DateTime.utc(date.year, date.month, date.day).weekday;

/// [date] moved by [days] calendar days. It goes through UTC, so a daylight saving change is
/// not a day.
LocalDate addDays(LocalDate date, int days) =>
    LocalDate.fromDateTime(DateTime.utc(date.year, date.month, date.day + days));

/// The date a task due on [due] (or on no date) is postponed to: one day after it or after
/// [today], whichever is later, so an overdue task goes to tomorrow.
LocalDate postponed(LocalDate? due, LocalDate today) =>
    addDays(due == null || due.compareTo(today) < 0 ? today : due, 1);

/// The date a task due on [due] is brought forward to. It can leave the task overdue.
LocalDate broughtForward(LocalDate due) => addDays(due, -1);

/// What the due sheet decided: a new date (or none), or a change to the time on its own.
final class DueChange {
  const DueChange._(this.patch);

  /// The task is due [date], or has no date if it is null. The time stays (keep); a task
  /// with no date has no time either, because the server clears it with the date.
  factory DueChange.date(LocalDate? date) =>
      DueChange._(TaskPatch(dueDate: date == null ? const Patch.clear() : Patch.set(date)));

  /// The task is due at [time] on its date.
  factory DueChange.time(LocalTime time) => DueChange._(TaskPatch(dueTime: Patch.set(time)));

  /// The task keeps its date and loses its time.
  factory DueChange.removeTime() => const DueChange._(TaskPatch(dueTime: Patch.clear()));

  final TaskPatch patch;
}

/// The patch for [change] on a task that was [date] and [time] when the sheet opened, or null
/// if it would change nothing (the same date, no date on a task with none, the same time,
/// removing a time that is not set).
TaskPatch? dueDiff(DueChange change, {required LocalDate? date, required LocalTime? time}) {
  final patch = change.patch;
  final same = switch ((patch.dueDate, patch.dueTime)) {
    (SetValue<LocalDate>(:final value), _) => value == date,
    (Clear<LocalDate>(), _) => date == null,
    (_, SetValue<LocalTime>(:final value)) => value == time,
    (_, Clear<LocalTime>()) => time == null,
    _ => true,
  };
  return same ? null : patch;
}
