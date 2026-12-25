import 'package:nudo/domain/tasks/due_patch.dart';
import 'package:nudo_api/nudo_api.dart';

/// Hand-written dates, a port of `parse_due` in `crates/nudo-core/src/due.rs`: words for days
/// around today, weekdays, offsets (`+3`, `+3d`, `-1`, `+2w`, `-1s`) and ISO dates. Words are
/// accepted in English, Spanish, French, German, Portuguese, Russian, Chinese and Japanese at
/// all times, whatever language the interface is in. `test/fixtures/due_dates.json`, written by
/// the Rust tests, holds the cases both must agree on.

/// The date [input] names when today is [today], or null if it is not understood.
///
/// A weekday always means the next one, never today. Years outside 1-9999 are refused.
LocalDate? parseDue(String input, LocalDate today) {
  final text = _normalize(input);
  if (_isoDate.firstMatch(text) case final iso?) {
    return _calendarDate(int.parse(iso[1]!), int.parse(iso[2]!), int.parse(iso[3]!));
  }
  if (_relative[text] case final days?) return _moved(today, days);
  if (_weekdays[text] case final weekday?) {
    final gap = (weekday - DateTime.utc(today.year, today.month, today.day).weekday) % 7;
    return _moved(today, gap == 0 ? 7 : gap);
  }
  if (_offset.firstMatch(text) case final offset?) {
    final number = int.tryParse(offset[2]!);
    if (number == null || number > _maxOffset) return null;
    final days = offset[3] == 'w' || offset[3] == 's' ? number * 7 : number;
    return _moved(today, offset[1] == '-' ? -days : days);
  }
  return null;
}

/// What the text typed to add a task says.
sealed class DueText {
  const DueText();
}

/// The title, and the date of the `@date` that ended the text, or null if it had none.
final class TitleAndDue extends DueText {
  const TitleAndDue(this.title, this.due);

  final String title;
  final LocalDate? due;
}

/// The text ends in `@word` and [word] is not a date.
final class UnrecognizedDue extends DueText {
  const UnrecognizedDue(this.word);

  final String word;
}

/// Splits the trailing `@date` word off [text], as the TUI does. Only a last word that starts
/// with `@` and has something after it counts; anything else, including a lone `@` or an `@`
/// inside a word like `a@b.com`, belongs to the title.
DueText splitDue(String text, LocalDate today) {
  final trimmed = text.trim();
  final start = trimmed.lastIndexOf(_space) + 1;
  if (!trimmed.startsWith('@', start) || trimmed.length == start + 1) {
    return TitleAndDue(trimmed, null);
  }
  final word = trimmed.substring(start + 1);
  final due = parseDue(word, today);
  if (due == null) return UnrecognizedDue(word);
  return TitleAndDue(trimmed.substring(0, start).trim(), due);
}

final _space = RegExp(r'\s');
final _spaces = RegExp(r'\s+');
final _isoDate = RegExp(r'^(\d{1,4})-(\d{1,2})-(\d{1,2})$');
final _offset = RegExp(r'^([+-])(\d+)([dws]?)$');

/// More days than there are between the first and the last year accepted, so that
/// multiplying weeks cannot overflow.
const _maxOffset = 10000 * 366;

/// [date] moved by [days], or null if that leaves the years 1-9999.
LocalDate? _moved(LocalDate date, int days) {
  if (days.abs() > _maxOffset) return null;
  final moved = addDays(date, days);
  return moved.year < 1 || moved.year > 9999 ? null : moved;
}

LocalDate? _calendarDate(int year, int month, int day) {
  final date = LocalDate.fromDateTime(DateTime.utc(year, month, day));
  return year >= 1 && date == LocalDate(year, month, day) ? date : null;
}

const _folds = {
  'á': 'a',
  'à': 'a',
  'â': 'a',
  'ä': 'a',
  'ã': 'a',
  'ç': 'c',
  'é': 'e',
  'è': 'e',
  'ê': 'e',
  'ë': 'e',
  'í': 'i',
  'î': 'i',
  'ï': 'i',
  'ó': 'o',
  'ô': 'o',
  'ö': 'o',
  'õ': 'o',
  'ú': 'u',
  'ù': 'u',
  'û': 'u',
  'ü': 'u',
  'ñ': 'n',
  'ß': 'ss',
  'ё': 'е',
  '’': "'",
};

final _folded = RegExp('[${_folds.keys.join()}]');

String _normalize(String input) => input
    .trim()
    .toLowerCase()
    .replaceAllMapped(_folded, (match) => _folds[match[0]]!)
    .split(_spaces)
    .join(' ');

/// Relative day words as offsets from today, keyed by their normalized form.
const _relative = {
  'hoy': 0,
  'today': 0,
  "aujourd'hui": 0,
  'heute': 0,
  'hoje': 0,
  'сегодня': 0,
  '今天': 0,
  '今日': 0,
  'manana': 1,
  'tomorrow': 1,
  'demain': 1,
  'morgen': 1,
  'amanha': 1,
  'завтра': 1,
  '明天': 1,
  '明日': 1,
  'pasado manana': 2,
  'pasado': 2,
  'apres-demain': 2,
  'uebermorgen': 2,
  'ubermorgen': 2,
  'depois de amanha': 2,
  'послезавтра': 2,
  '后天': 2,
  '明後日': 2,
  'apres demain': 2,
  'ayer': -1,
  'yesterday': -1,
  'hier': -1,
  'gestern': -1,
  'ontem': -1,
  'вчера': -1,
  '昨天': -1,
  '昨日': -1,
  'anteayer': -2,
  'antes de ayer': -2,
  'avant-hier': -2,
  'avant hier': -2,
  'vorgestern': -2,
  'anteontem': -2,
  'позавчера': -2,
  '前天': -2,
  '一昨日': -2,
};

/// Weekday words, keyed by their normalized form.
const _weekdays = {
  'lunes': DateTime.monday,
  'lun': DateTime.monday,
  'monday': DateTime.monday,
  'mon': DateTime.monday,
  'lundi': DateTime.monday,
  'montag': DateTime.monday,
  'mo': DateTime.monday,
  'segunda': DateTime.monday,
  'segunda-feira': DateTime.monday,
  'seg': DateTime.monday,
  'понедельник': DateTime.monday,
  'пн': DateTime.monday,
  '星期一': DateTime.monday,
  '周一': DateTime.monday,
  '礼拜一': DateTime.monday,
  '月曜日': DateTime.monday,
  '月曜': DateTime.monday,
  'martes': DateTime.tuesday,
  'mar': DateTime.tuesday,
  'tuesday': DateTime.tuesday,
  'tue': DateTime.tuesday,
  'mardi': DateTime.tuesday,
  'dienstag': DateTime.tuesday,
  'di': DateTime.tuesday,
  'terca': DateTime.tuesday,
  'terca-feira': DateTime.tuesday,
  'ter': DateTime.tuesday,
  'вторник': DateTime.tuesday,
  'вт': DateTime.tuesday,
  '星期二': DateTime.tuesday,
  '周二': DateTime.tuesday,
  '礼拜二': DateTime.tuesday,
  '火曜日': DateTime.tuesday,
  '火曜': DateTime.tuesday,
  'miercoles': DateTime.wednesday,
  'mie': DateTime.wednesday,
  'wednesday': DateTime.wednesday,
  'wed': DateTime.wednesday,
  'mercredi': DateTime.wednesday,
  'mer': DateTime.wednesday,
  'mittwoch': DateTime.wednesday,
  'mi': DateTime.wednesday,
  'quarta': DateTime.wednesday,
  'quarta-feira': DateTime.wednesday,
  'qua': DateTime.wednesday,
  'среда': DateTime.wednesday,
  'ср': DateTime.wednesday,
  '星期三': DateTime.wednesday,
  '周三': DateTime.wednesday,
  '礼拜三': DateTime.wednesday,
  '水曜日': DateTime.wednesday,
  '水曜': DateTime.wednesday,
  'jueves': DateTime.thursday,
  'jue': DateTime.thursday,
  'thursday': DateTime.thursday,
  'thu': DateTime.thursday,
  'jeudi': DateTime.thursday,
  'jeu': DateTime.thursday,
  'donnerstag': DateTime.thursday,
  'do': DateTime.thursday,
  'quinta': DateTime.thursday,
  'quinta-feira': DateTime.thursday,
  'qui': DateTime.thursday,
  'четверг': DateTime.thursday,
  'чт': DateTime.thursday,
  '星期四': DateTime.thursday,
  '周四': DateTime.thursday,
  '礼拜四': DateTime.thursday,
  '木曜日': DateTime.thursday,
  '木曜': DateTime.thursday,
  'viernes': DateTime.friday,
  'vie': DateTime.friday,
  'friday': DateTime.friday,
  'fri': DateTime.friday,
  'vendredi': DateTime.friday,
  'ven': DateTime.friday,
  'freitag': DateTime.friday,
  'fr': DateTime.friday,
  'sexta': DateTime.friday,
  'sexta-feira': DateTime.friday,
  'sex': DateTime.friday,
  'пятница': DateTime.friday,
  'пт': DateTime.friday,
  '星期五': DateTime.friday,
  '周五': DateTime.friday,
  '礼拜五': DateTime.friday,
  '金曜日': DateTime.friday,
  '金曜': DateTime.friday,
  'sabado': DateTime.saturday,
  'sab': DateTime.saturday,
  'saturday': DateTime.saturday,
  'sat': DateTime.saturday,
  'samedi': DateTime.saturday,
  'sam': DateTime.saturday,
  'samstag': DateTime.saturday,
  'sonnabend': DateTime.saturday,
  'sa': DateTime.saturday,
  'суббота': DateTime.saturday,
  'сб': DateTime.saturday,
  '星期六': DateTime.saturday,
  '周六': DateTime.saturday,
  '礼拜六': DateTime.saturday,
  '土曜日': DateTime.saturday,
  '土曜': DateTime.saturday,
  'domingo': DateTime.sunday,
  'dom': DateTime.sunday,
  'sunday': DateTime.sunday,
  'sun': DateTime.sunday,
  'dimanche': DateTime.sunday,
  'dim': DateTime.sunday,
  'sonntag': DateTime.sunday,
  'so': DateTime.sunday,
  'воскресенье': DateTime.sunday,
  'вс': DateTime.sunday,
  '星期日': DateTime.sunday,
  '星期天': DateTime.sunday,
  '周日': DateTime.sunday,
  '周天': DateTime.sunday,
  '礼拜日': DateTime.sunday,
  '礼拜天': DateTime.sunday,
  '日曜日': DateTime.sunday,
  '日曜': DateTime.sunday,
};
