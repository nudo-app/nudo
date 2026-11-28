import 'dart:math' as math;

import 'package:material_ui/material_ui.dart';

/// A label as a chip: its own color as the background and white or black text, whichever
/// contrasts more (WCAG 2, as `color.rs` does in the CLI). A color that cannot be read is
/// shown as the theme's neutral chip.
class LabelChip extends StatelessWidget {
  const LabelChip({super.key, required this.name, required this.color});

  final String name;

  /// `rrggbb` or `#rrggbb`, as the server sends it.
  final String? color;

  @override
  Widget build(BuildContext context) {
    final background = parseLabelColor(color);
    final scheme = Theme.of(context).colorScheme;
    return DecoratedBox(
      decoration: BoxDecoration(
        color: background ?? scheme.surfaceContainerHighest,
        borderRadius: BorderRadius.circular(12),
      ),
      child: Padding(
        padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 4),
        child: Text(
          name,
          style: Theme.of(context).textTheme.labelMedium?.copyWith(
            color: background == null ? scheme.onSurfaceVariant : labelTextColor(background),
          ),
        ),
      ),
    );
  }
}

/// The color of a label from its wire text, or null if it is not six hex digits.
Color? parseLabelColor(String? text) {
  if (text == null) return null;
  final hex = text.startsWith('#') ? text.substring(1) : text;
  final value = hex.length == 6 && !hex.startsWith('+') ? int.tryParse(hex, radix: 16) : null;
  return value == null || value < 0 ? null : Color(0xFF000000 | value);
}

/// Black or white, whichever contrasts more with [background] (black on a tie).
Color labelTextColor(Color background) {
  final luminance = _luminance(background);
  final black = (luminance + 0.05) / 0.05;
  final white = 1.05 / (luminance + 0.05);
  return black >= white ? const Color(0xFF000000) : const Color(0xFFFFFFFF);
}

/// The WCAG 2 relative luminance, from 0 (black) to 1 (white).
double _luminance(Color color) {
  double linear(double c) =>
      c <= 0.03928 ? c / 12.92 : math.pow((c + 0.055) / 1.055, 2.4).toDouble();
  return 0.2126 * linear(color.r) + 0.7152 * linear(color.g) + 0.0722 * linear(color.b);
}
