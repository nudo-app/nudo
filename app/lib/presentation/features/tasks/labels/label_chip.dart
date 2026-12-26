import 'dart:math' as math;

import 'package:material_ui/material_ui.dart';
import 'package:nudo_api/nudo_api.dart';

/// A label as a chip: its own color as the background and white or black text, whichever
/// contrasts more (WCAG 2, as `color.rs` does in the CLI). A color that cannot be read is
/// shown as the theme's neutral chip.
class LabelChip extends StatelessWidget {
  const LabelChip({super.key, required this.name, required this.color, this.small = false});

  final String name;

  /// The smaller chip of the task lists, under the title.
  final bool small;

  /// `rrggbb` or `#rrggbb`, as the server sends it.
  final String? color;

  @override
  Widget build(BuildContext context) {
    final background = parseLabelColor(color);
    final scheme = Theme.of(context).colorScheme;
    return DecoratedBox(
      decoration: BoxDecoration(
        color: background ?? scheme.surfaceContainerHighest,
        borderRadius: BorderRadius.circular(small ? 8 : 12),
        // An almost white label would be lost on the light surface.
        border: scheme.brightness == Brightness.light
            ? Border.all(color: scheme.outlineVariant)
            : null,
      ),
      child: Padding(
        padding: small
            ? const EdgeInsets.symmetric(horizontal: 7, vertical: 1)
            : const EdgeInsets.symmetric(horizontal: 10, vertical: 4),
        child: Text(
          name,
          style:
              (small
                      ? Theme.of(context).textTheme.labelSmall
                      : Theme.of(context).textTheme.labelMedium)
                  ?.copyWith(
                    color: background == null
                        ? scheme.onSurfaceVariant
                        : labelTextColor(background),
                  ),
        ),
      ),
    );
  }
}

/// The labels of a task in a list, as small chips under its title: dimmed when [dimmed],
/// as on a completed task. Nothing when it has none.
class TaskLabels extends StatelessWidget {
  const TaskLabels({super.key, required this.task, this.dimmed = false});

  final Task task;
  final bool dimmed;

  @override
  Widget build(BuildContext context) {
    if (task.labels.isEmpty) return const SizedBox.shrink();
    return Padding(
      padding: const EdgeInsets.only(top: 4),
      child: Opacity(
        opacity: dimmed ? 0.5 : 1,
        child: Wrap(
          spacing: 6,
          runSpacing: 4,
          children: [
            for (final label in task.labels)
              LabelChip(name: label.name, color: label.color, small: true),
          ],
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
