import 'package:flutter_test/flutter_test.dart';
import 'package:nudo/domain/stats.dart';
import 'package:nudo_api/nudo_api.dart';

/// The quarter hour of a time on the device's clock, as the server gives it: in UTC.
CompletionSlot _slot(DateTime local, [int count = 1]) =>
    CompletionSlot(start: local.toUtc(), count: count);

Stats _stats(Map<LocalDate, int> days) => Stats(days);

void main() {
  const saturday = LocalDate(2026, 11, 28);

  test('the window starts at the Monday 52 weeks ago, or at day 1 of 11 months ago', () {
    // 52 weeks before Monday 23 November 2026 is older than 1 December 2025.
    expect(statsWindowStart(saturday), const LocalDate(2025, 11, 24));
    expect(heatStart(saturday), const LocalDate(2025, 11, 24));
    expect(statsWindowStart(const LocalDate(2027, 1, 31)), const LocalDate(2026, 1, 26));
    // Monday 31 December 2040, at the end of a leap year: 1 January is further back.
    expect(statsWindowStart(const LocalDate(2040, 12, 31)), const LocalDate(2040, 1, 1));
    expect(heatStart(const LocalDate(2040, 12, 31)), const LocalDate(2040, 1, 2));
  });

  test('weeks start on Monday, also across a month and a year', () {
    expect(weekStart(const LocalDate(2026, 11, 23)), const LocalDate(2026, 11, 23));
    expect(weekStart(const LocalDate(2026, 11, 29)), const LocalDate(2026, 11, 23));
    expect(weekStart(const LocalDate(2027, 1, 2)), const LocalDate(2026, 12, 28));
    expect(monthStart(saturday), const LocalDate(2026, 11, 1));
  });

  test('totals and active days cover both ends', () {
    final stats = _stats({
      const LocalDate(2026, 12, 31): 2,
      const LocalDate(2027, 1, 1): 3,
      const LocalDate(2027, 1, 3): 0,
    });
    const from = LocalDate(2026, 12, 31);
    const to = LocalDate(2027, 1, 3);
    expect(stats.daily(from, to), [2, 3, 0, 0]);
    expect(stats.completedBetween(from, to), 5);
    expect(stats.activeDays(from, to), 2);
    expect(stats.completedBetween(const LocalDate(2027, 1, 1), to), 3);
    expect(stats.completedBetween(to, from), 0);
    expect(stats.isEmpty, isFalse);
    expect(_stats({const LocalDate(2027, 1, 3): 0}).isEmpty, isTrue);
  });

  test('the streak counts from today, or from yesterday while today has none', () {
    final stats = _stats({
      const LocalDate(2026, 12, 30): 1,
      const LocalDate(2026, 12, 31): 1,
      const LocalDate(2027, 1, 1): 4,
    });
    // Across the change of year, with and without today.
    expect(stats.streak(const LocalDate(2027, 1, 1)), 3);
    expect(stats.streak(const LocalDate(2027, 1, 2)), 3);
    expect(stats.streak(const LocalDate(2027, 1, 3)), 0);
    expect(_stats({}).streak(saturday), 0);
  });

  // The days are the device's. These hold in every time zone; run with a `TZ` that changes its
  // clock (Europe/Madrid, America/Santiago), they cross the changes of 2026.
  test('each slot falls on its local day, also around the changes of clock', () {
    final history = CompletionHistory(
      slots: [
        for (final (month, day) in const [(3, 29), (4, 5), (9, 6), (10, 25)]) ...[
          _slot(DateTime(2026, month, day, 1)),
          _slot(DateTime(2026, month, day, 23, 45), 2),
          _slot(DateTime(2026, month, day + 1, 1), 4),
        ],
      ],
    );
    final stats = Stats.fromHistory(history);
    for (final (month, day) in const [(3, 29), (4, 5), (9, 6), (10, 25)]) {
      expect(stats.completedOn(LocalDate(2026, month, day)), 3, reason: '$month-$day');
      expect(stats.completedOn(LocalDate(2026, month, day + 1)), 4, reason: '$month-$day');
    }
    // Two days in a row on each side of a change are a streak of two, not of one or three.
    expect(stats.streak(const LocalDate(2026, 3, 30)), 2);
    expect(stats.streak(const LocalDate(2026, 10, 26)), 2);
    expect(stats.daily(const LocalDate(2026, 3, 28), const LocalDate(2026, 3, 31)), [0, 3, 4, 0]);
    expect(stats.daily(const LocalDate(2026, 10, 24), const LocalDate(2026, 10, 27)), [0, 3, 4, 0]);
  });

  test('the heat levels are the quartiles of the days with completions', () {
    final daily = [0, 1, 2, 3, 4, 5, 6, 7, 8, 0];
    final cuts = heatCuts(daily);
    expect(cuts, (2, 4, 6));
    expect([for (final count in daily) heat(count, cuts)], [0, 1, 1, 2, 2, 3, 3, 4, 4, 0]);
    expect(heatCuts([0, 0]), (0, 0, 0));
    expect(heat(5, heatCuts([5])), 1);
  });
}
