import 'package:flutter_test/flutter_test.dart';
import 'package:nudo/domain/search_results.dart';
import 'package:nudo_api/nudo_api.dart';

import '../support/fakes.dart';

void main() {
  test('open tasks keep the server order, completed ones go last completed first', () {
    final results = searchResults([
      aHit(aTask('old', completedAt: DateTime.utc(2026, 1, 2))),
      aHit(aTask('b')),
      aHit(aTask('new', completedAt: DateTime.utc(2026, 11, 2))),
      aHit(aTask('a')),
    ], const []);

    expect([for (final task in results.open) task.id.value], ['b', 'a']);
    expect([for (final task in results.completed) task.id.value], ['new', 'old']);
  });

  test('a loaded task replaces its hit, and one that is not loaded is built from it', () {
    final loaded = aTask('a', title: 'Renamed', completedAt: DateTime.utc(2026, 11, 2));
    final other = aTask(
      'b',
      title: 'Only found',
      parent: 'a',
      due: const LocalDate(2026, 11, 3),
      stage: 'ready',
    );

    final results = searchResults([aHit(aTask('a')), aHit(other)], [loaded]);

    expect(results.completed.single, same(loaded));
    expect(results.open.single, other);
  });
}
