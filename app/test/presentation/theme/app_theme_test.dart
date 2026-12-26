import 'dart:math' as math;

import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/presentation/theme/app_theme.dart';

/// The WCAG 2 contrast between two opaque colours.
double _contrast(Color a, Color b) {
  final x = a.computeLuminance();
  final y = b.computeLuminance();
  return (math.max(x, y) + 0.05) / (math.min(x, y) + 0.05);
}

void main() {
  test('the light texts keep their contrast', () {
    final scheme = nudoLightTheme.colorScheme;
    final colors = nudoLightTheme.extension<NudoColors>()!;
    final texts = {
      'text': scheme.onSurface,
      'secondary': scheme.onSurfaceVariant,
      'primary': scheme.primary,
      'error': scheme.error,
      'overdue': colors.overdue,
      'warning': colors.warning,
      'subtask': colors.subtask,
    };

    for (final MapEntry(key: name, value: color) in texts.entries) {
      expect(_contrast(color, scheme.surface), greaterThanOrEqualTo(4.5), reason: name);
    }
    expect(_contrast(scheme.onPrimary, scheme.primary), greaterThanOrEqualTo(4.5));
    // A completed task is dimmed on purpose.
    expect(_contrast(colors.completed, scheme.surface), greaterThanOrEqualTo(3));
  });
}
