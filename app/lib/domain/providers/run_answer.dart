import 'dart:async';

import 'package:riverpod_annotation/riverpod_annotation.dart';

/// What [action] answers, or no answer ever if the providers of [ref] are gone by then: the
/// app went to another server, and whoever waits has nothing to change and nothing to say.
/// The writers run through this.
Future<T> answerWhileMounted<T>(Ref ref, Future<T> Function() action) async {
  try {
    final result = await action();
    if (ref.mounted) return result;
  } on Object {
    if (ref.mounted) rethrow;
  }
  return Completer<T>().future;
}
