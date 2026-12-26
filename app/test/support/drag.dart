import 'package:flutter/gestures.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:patrol_finders/patrol_finders.dart';

/// Long presses the title [from] and takes it past the title [to]; [drop] lifts the finger
/// and settles.
Future<TestGesture> dragTask(PatrolTester $, String from, String to, {bool drop = true}) async {
  final start = $.tester.getCenter(find.text(from));
  final end = $.tester.getCenter(find.text(to));
  final gesture = await $.tester.startGesture(start);
  await $.pump(kLongPressTimeout + const Duration(milliseconds: 100));
  // In steps: the list moves its gap one item at a time as the finger goes.
  final target = end + Offset(0, end.dy > start.dy ? 20 : -20);
  for (var step = 1; step <= 10; step++) {
    await gesture.moveTo(Offset.lerp(start, target, step / 10)!);
    await $.pump(const Duration(milliseconds: 100));
  }
  if (drop) {
    await gesture.up();
    await $.pumpAndSettle();
  }
  return gesture;
}

/// The titles of [titles] from top to bottom.
List<String> paintedOrder(PatrolTester $, List<String> titles) => [...titles]
  ..sort(
    (a, b) => $.tester.getTopLeft(find.text(a)).dy.compareTo($.tester.getTopLeft(find.text(b)).dy),
  );
