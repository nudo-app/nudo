import 'package:flutter_test/flutter_test.dart';
import 'package:nudo/domain/text_match.dart';

void main() {
  test('case and accents do not count', () {
    expect(fold('Árbol, Pingüino y ÑANDÚ'), 'arbol, pinguino y nandu');
    expect(rank('Sección', 'SECCION'), 0);
    expect(rank('seccion', 'sécc'), 0);
  });

  test('a match at the start of a word ranks 0, another one by where it starts', () {
    expect(rank('nudo-app', 'app'), 0);
    expect(rank('a/web.site_new one', 'site'), 0);
    expect(rank('webapp', 'app'), 4);
    expect(rank('abc', 'ac'), 0);
    expect(rank('abc', 'ca'), isNull);
    expect(rank('abc', ''), 0);
  });

  test('every word must match, and the worst rank counts', () {
    expect(rankWords('Home server', 'ser ho'), 0);
    expect(rankWords('Home server', 'home erver'), 4);
    expect(rankWords('Home server', 'home xyz'), isNull);
    expect(rankWords('Home server', '  '), 0);
  });

  test('matching names come best first, equals in the order they came', () {
    final names = ['webapp', 'apple', 'other', 'app two'];
    expect(matchingByName(names, 'app', (name) => name), ['apple', 'app two', 'webapp']);
  });
}
