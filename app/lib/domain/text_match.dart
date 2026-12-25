/// Forgiving matching of a name against what was typed, with the same rules as the pickers of
/// the TUI: case and accents do not count.
library;

const _accents = {
  'á': 'a', 'à': 'a', 'ä': 'a', 'â': 'a', //
  'é': 'e', 'è': 'e', 'ë': 'e', 'ê': 'e',
  'í': 'i', 'ì': 'i', 'ï': 'i', 'î': 'i',
  'ó': 'o', 'ò': 'o', 'ö': 'o', 'ô': 'o',
  'ú': 'u', 'ù': 'u', 'ü': 'u', 'û': 'u',
  'ñ': 'n',
};

final _accented = RegExp('[${_accents.keys.join()}]');

/// Lowercase without accents.
String fold(String text) =>
    text.toLowerCase().replaceAllMapped(_accented, (match) => _accents[match[0]]!);

/// How well [query] matches [name]: `null` unless the query is a subsequence of the name, 0
/// when the match starts at the start of a word, and otherwise one more than where it starts.
int? rank(String name, String query) {
  final chars = fold(name).runes.toList();
  final wanted = fold(query).runes.toList();
  if (wanted.isEmpty) return 0;
  bool fits(int start) {
    var found = 0;
    for (var i = start; i < chars.length && found < wanted.length; i++) {
      if (chars[i] == wanted[found]) found++;
    }
    return found == wanted.length;
  }

  bool wordStart(int i) => i == 0 || ' -_/.'.runes.contains(chars[i - 1]);
  final starts = [
    for (var i = 0; i < chars.length; i++)
      if (chars[i] == wanted.first) i,
  ];
  if (starts.any((i) => wordStart(i) && fits(i))) return 0;
  for (final i in starts) {
    if (fits(i)) return i + 1;
  }
  return null;
}

/// How well [query] matches [name] word by word: the words of the query, split on spaces,
/// must each match as [rank] says, and the result is the worst of their ranks. `null` when a
/// word does not match, and 0 when the query has no words.
int? rankWords(String name, String query) {
  var worst = 0;
  for (final word in query.split(' ')) {
    if (word.isEmpty) continue;
    final wordRank = rank(name, word);
    if (wordRank == null) return null;
    if (wordRank > worst) worst = wordRank;
  }
  return worst;
}

/// The [items] whose [name] matches [query] ([rankWords]), the best first and, among equals,
/// in the order they come.
List<T> matchingByName<T>(Iterable<T> items, String query, String Function(T item) name) {
  final ranked = [
    for (final (index, item) in items.indexed)
      if (rankWords(name(item), query) case final rank?) (rank: rank, index: index, item: item),
  ];
  ranked.sort((a, b) => a.rank != b.rank ? a.rank - b.rank : a.index - b.index);
  return [for (final match in ranked) match.item];
}
