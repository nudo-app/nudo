import 'dart:convert';
import 'dart:io';

import 'package:flutter_test/flutter_test.dart';
import 'package:nudo/domain/tasks/due_text.dart';
import 'package:nudo_api/nudo_api.dart';

void main() {
  // 2026-10-19 is a Monday.
  const today = LocalDate(2026, 10, 19);

  /// The title and date of [text], which must be understood.
  (String, LocalDate?) split(String text) => switch (splitDue(text, today)) {
    TitleAndDue(:final title, :final due) => (title, due),
    UnrecognizedDue(:final word) => fail('not understood: $word'),
  };

  test('agrees with the Rust parser on every case it wrote', () {
    final json =
        jsonDecode(File('test/fixtures/due_dates.json').readAsStringSync()) as Map<String, Object?>;
    final from = LocalDate.parse(json['today']! as String);
    final cases = (json['cases']! as List).cast<Map<String, Object?>>();

    expect(cases, isNotEmpty);
    for (final c in cases) {
      final input = c['input']! as String;
      final date = c['date'] as String?;
      expect(parseDue(input, from), date == null ? null : LocalDate.parse(date), reason: input);
    }
  });

  test('a weekday is the next one from any day of the week', () {
    const wednesday = LocalDate(2026, 10, 21);
    const sunday = LocalDate(2026, 10, 25);

    expect(parseDue('wed', wednesday), const LocalDate(2026, 10, 28));
    expect(parseDue('fri', wednesday), const LocalDate(2026, 10, 23));
    expect(parseDue('sunday', sunday), const LocalDate(2026, 11, 1));
    expect(parseDue('monday', sunday), const LocalDate(2026, 10, 26));
  });

  test('a date outside the years 1-9999 is refused', () {
    for (final input in ['0000-01-01', '+3000000', '-800000', '+999999999999w']) {
      expect(parseDue(input, today), isNull, reason: input);
    }
    expect(parseDue('+1', const LocalDate(9999, 12, 31)), isNull);
  });

  test('a trailing date comes off the title', () {
    expect(split('  buy milk   @2026-10-24 '), ('buy milk', const LocalDate(2026, 10, 24)));
    expect(split('buy milk @tomorrow'), ('buy milk', const LocalDate(2026, 10, 20)));
    expect(split('买牛奶　@明天'), ('买牛奶', const LocalDate(2026, 10, 20)));
    expect(split('x @pasado'), ('x', const LocalDate(2026, 10, 21)));
  });

  test('a text with no date is all title', () {
    for (final text in ['mail a@b.com', 'buy milk @', 'ask @ana about it', '@', '']) {
      expect(split(' $text '), (text, null));
    }
  });

  test('only a date leaves an empty title', () {
    expect(split('@today'), ('', today));
  });

  test('a date that cannot be read is told', () {
    final result = splitDue('buy milk @Someday ', today);

    expect(result, isA<UnrecognizedDue>().having((r) => r.word, 'word', 'Someday'));
  });
}
