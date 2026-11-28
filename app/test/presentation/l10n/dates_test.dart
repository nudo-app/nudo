import 'package:flutter_test/flutter_test.dart';
import 'package:intl/date_symbol_data_local.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/l10n/dates.dart';

void main() {
  late final Translations tEn;
  late final Translations tEs;
  setUpAll(() async {
    await initializeDateFormatting();
    tEn = await AppLocale.en.build();
    tEs = await AppLocale.es.build();
  });

  // Saturday.
  final today = DateTime(2026, 11, 28);

  String en(DateTime d) => relativeDate(tEn, 'en', d, today);
  String es(DateTime d) => relativeDate(tEs, 'es', d, today);

  test('today, tomorrow and yesterday', () {
    expect(en(DateTime(2026, 11, 28)), 'Today');
    expect(en(DateTime(2026, 11, 29)), 'Tomorrow');
    expect(en(DateTime(2026, 11, 27)), 'Yesterday');
    expect(es(DateTime(2026, 11, 28)), 'Hoy');
    expect(es(DateTime(2026, 11, 29)), 'Mañana');
    expect(es(DateTime(2026, 11, 27)), 'Ayer');
  });

  test('the weekday for the next 2 to 6 days', () {
    expect(en(DateTime(2026, 11, 30)), 'Monday');
    expect(es(DateTime(2026, 11, 30)), 'lunes');
    expect(en(DateTime(2026, 12, 4)), 'Friday');
  });

  test('the date otherwise', () {
    expect(en(DateTime(2026, 12, 5)), 'Sat, Dec 5');
    expect(es(DateTime(2026, 12, 5)), 'sáb, 5 dic');
    expect(en(DateTime(2026, 11, 20)), 'Fri, Nov 20');
  });

  test('the time of day is ignored and a month change still counts', () {
    expect(en(DateTime(2026, 11, 28, 23, 59)), 'Today');
    expect(en(DateTime(2026, 12, 1)), 'Tuesday');
    expect(relativeDate(tEn, 'en', DateTime(2027, 1, 1), DateTime(2026, 12, 31)), 'Tomorrow');
  });

  test('the time follows the locale', () {
    expect(formatTime('en', 9, 5), '09:05');
    expect(formatTime('es', 18, 30), '18:30');
  });
}
