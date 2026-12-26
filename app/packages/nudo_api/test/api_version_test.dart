import 'dart:io';

import 'package:nudo_api/nudo_api.dart';
import 'package:test/test.dart';

void main() {
  test('apiVersionLatest is the highest level of api_version.dart', () {
    final source = File('lib/src/api_version.dart').readAsStringSync();
    final levels = [
      for (final match in RegExp(r'const apiVersion\w+\s*=\s*(\d+);').allMatches(source))
        int.parse(match[1]!),
    ];
    // One per constant: none is written in a way that the pattern misses.
    final aliases = RegExp(r'const apiVersion\w+\s*=\s*apiVersion').allMatches(source);
    expect(levels.length + aliases.length, 'const apiVersion'.allMatches(source).length);
    expect(apiVersionLatest, levels.reduce((a, b) => a > b ? a : b));
  });
}
