import 'dart:io';

import 'package:flutter_test/flutter_test.dart';
import 'package:nudo/domain/app_version.dart';

void main() {
  test('appVersion is the version of pubspec.yaml, without the build number', () {
    final pubspec = File('pubspec.yaml').readAsStringSync();
    final version = RegExp(r'^version:\s*([^+\s]+)', multiLine: true).firstMatch(pubspec)![1];

    expect(appVersion, version);
  });
}
