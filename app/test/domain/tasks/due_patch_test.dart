import 'package:flutter_test/flutter_test.dart';
import 'package:nudo/domain/tasks/due_patch.dart';
import 'package:nudo_api/nudo_api.dart';

void main() {
  group('presetDate', () {
    // 2026-11-23 is a Monday.
    test('Next Monday said on a Monday is 7 days away', () {
      expect(
        presetDate(DuePreset.nextMonday, const LocalDate(2026, 11, 23)),
        const LocalDate(2026, 11, 30),
      );
    });

    test('Next Monday on any other day is the Monday after', () {
      for (final day in [24, 25, 26, 27, 28, 29]) {
        expect(
          presetDate(DuePreset.nextMonday, LocalDate(2026, 11, day)),
          const LocalDate(2026, 11, 30),
          reason: 'from 2026-11-$day',
        );
      }
    });

    test('Today and Tomorrow, across a month and a year', () {
      expect(
        presetDate(DuePreset.today, const LocalDate(2026, 12, 31)),
        const LocalDate(2026, 12, 31),
      );
      expect(
        presetDate(DuePreset.tomorrow, const LocalDate(2026, 12, 31)),
        const LocalDate(2027, 1, 1),
      );
      expect(
        presetDate(DuePreset.tomorrow, const LocalDate(2028, 2, 28)),
        const LocalDate(2028, 2, 29),
      );
    });
  });

  group('the JSON of each combination', () {
    test('a new date leaves the time out', () {
      final json = DueChange.date(const LocalDate(2026, 11, 30)).patch.toJson();
      expect(json['due_date'], '2026-11-30');
      expect(json.containsKey('due_time'), isFalse);
    });

    test('No date is a null date, and says nothing of the time', () {
      final json = DueChange.date(null).patch.toJson();
      expect(json.containsKey('due_date'), isTrue);
      expect(json['due_date'], isNull);
      expect(json.containsKey('due_time'), isFalse);
    });

    test('a time is set on its own', () {
      final json = DueChange.time(const LocalTime(9, 30)).patch.toJson();
      expect(json['due_time'], '09:30:00');
      expect(json.containsKey('due_date'), isFalse);
    });

    test('removing the time is a null time and leaves the date out', () {
      final json = DueChange.removeTime().patch.toJson();
      expect(json.containsKey('due_time'), isTrue);
      expect(json['due_time'], isNull);
      expect(json.containsKey('due_date'), isFalse);
    });
  });

  group('dueDiff', () {
    const date = LocalDate(2026, 11, 28);
    const time = LocalTime(9, 0);

    test('a change that changes nothing is no patch', () {
      expect(dueDiff(DueChange.date(date), date: date, time: time), isNull);
      expect(dueDiff(DueChange.date(null), date: null, time: null), isNull);
      expect(dueDiff(DueChange.time(time), date: date, time: time), isNull);
      expect(dueDiff(DueChange.removeTime(), date: date, time: null), isNull);
    });

    test('a real change is the patch', () {
      expect(dueDiff(DueChange.date(null), date: date, time: time), isNotNull);
      expect(
        dueDiff(DueChange.date(const LocalDate(2026, 11, 29)), date: date, time: null),
        isNotNull,
      );
      expect(dueDiff(DueChange.time(const LocalTime(10, 0)), date: date, time: time), isNotNull);
      expect(dueDiff(DueChange.removeTime(), date: date, time: time), isNotNull);
    });
  });

  group('moving a date one day', () {
    const today = LocalDate(2026, 11, 28);

    test('postponing counts from the date or from today, whichever is later', () {
      expect(postponed(const LocalDate(2026, 11, 2), today), const LocalDate(2026, 11, 29));
      expect(postponed(today, today), const LocalDate(2026, 11, 29));
      expect(postponed(const LocalDate(2026, 12, 31), today), const LocalDate(2027, 1, 1));
      expect(postponed(null, today), const LocalDate(2026, 11, 29));
    });

    test('bringing forward counts from the date, even into the past', () {
      expect(broughtForward(const LocalDate(2026, 12, 1)), const LocalDate(2026, 11, 30));
      expect(broughtForward(today), const LocalDate(2026, 11, 27));
    });
  });
}
