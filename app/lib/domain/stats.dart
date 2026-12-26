/// What the statistics count: the tasks completed on each local day, out of the quarter hours
/// the server gives (ADR 0088, ADR 0123). The port of the TUI's `dashboard/stats.rs`. Days
/// are [LocalDate]s, never 24 hours apart, because of the clock changes.
library;

import 'package:nudo/domain/tasks/due_patch.dart' show addDays;
import 'package:nudo_api/nudo_api.dart';

/// The weeks of the heat map: the current one and the 52 before it.
const heatWeeks = 53;

/// The Monday of the week of [day].
LocalDate weekStart(LocalDate day) =>
    addDays(day, 1 - DateTime.utc(day.year, day.month, day.day).weekday);

/// The first day of the month of [day].
LocalDate monthStart(LocalDate day) => LocalDate(day.year, day.month, 1);

/// The Monday the heat map starts at.
LocalDate heatStart(LocalDate today) => addDays(weekStart(today), -7 * (heatWeeks - 1));

/// The first day completions are needed from: the oldest of [heatStart] and day 1 of the month
/// 11 months ago, as in the TUI.
LocalDate statsWindowStart(LocalDate today) {
  final weeks = heatStart(today);
  final months = LocalDate.fromDateTime(DateTime.utc(today.year, today.month - 11));
  return weeks.compareTo(months) < 0 ? weeks : months;
}

/// The tasks completed on each local day.
class Stats {
  const Stats(this._days);

  /// Each quarter hour of [history] on the day it starts in the time zone of the device.
  factory Stats.fromHistory(CompletionHistory history) {
    final days = <LocalDate, int>{};
    for (final slot in history.slots) {
      final day = LocalDate.fromDateTime(slot.start.toLocal());
      days[day] = (days[day] ?? 0) + slot.count;
    }
    return Stats(days);
  }

  final Map<LocalDate, int> _days;

  /// Whether no task was ever completed in the window.
  bool get isEmpty => _days.values.every((count) => count == 0);

  /// The tasks completed on [day].
  int completedOn(LocalDate day) => _days[day] ?? 0;

  /// The tasks completed on each day from [from] to [to], both included, zeros too.
  List<int> daily(LocalDate from, LocalDate to) => [
    for (var day = from; day.compareTo(to) <= 0; day = addDays(day, 1)) completedOn(day),
  ];

  /// The tasks completed from [from] to [to], both included.
  int completedBetween(LocalDate from, LocalDate to) =>
      daily(from, to).fold(0, (sum, count) => sum + count);

  /// The days from [from] to [to], both included, with at least one completion.
  int activeDays(LocalDate from, LocalDate to) =>
      daily(from, to).where((count) => count > 0).length;

  /// The days in a row with a completion, counted back from [today], or from yesterday while
  /// today has none yet.
  int streak(LocalDate today) {
    var day = completedOn(today) > 0 ? today : addDays(today, -1);
    var streak = 0;
    while (completedOn(day) > 0) {
      streak++;
      day = addDays(day, -1);
    }
    return streak;
  }
}

/// The cuts between the heat levels: the quartiles of the days with at least one completion in
/// [daily].
(int, int, int) heatCuts(List<int> daily) {
  final busy = daily.where((count) => count > 0).toList()..sort();
  if (busy.isEmpty) return (0, 0, 0);
  int cut(int quarter) => busy[(busy.length * quarter / 4).ceil() - 1];
  return (cut(1), cut(2), cut(3));
}

/// The heat level of a day with [count] completions: 0 for none, 1 to 4 by [cuts].
int heat(int count, (int, int, int) cuts) {
  if (count == 0) return 0;
  if (count <= cuts.$1) return 1;
  if (count <= cuts.$2) return 2;
  return count <= cuts.$3 ? 3 : 4;
}
