import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/providers/highlights_provider.dart';
import 'package:nudo_api/nudo_api.dart';

/// A soft background behind [child] while the task [id] stands out as changed elsewhere,
/// fading in and out, or at once when the system asks for no animations. It takes no room
/// and no taps.
class Highlight extends ConsumerWidget {
  const Highlight({super.key, required this.id, required this.child, this.bleed = 0});

  /// The task of the row, or `null` in a place where nothing stands out.
  final TaskId? id;

  /// How far above and below [child] the background goes.
  final double bleed;

  final Widget child;

  static const _fade = Duration(milliseconds: 300);

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final on = ref.watch(highlightsProvider.select((ids) => ids.contains(id)));
    final color = Theme.of(context).colorScheme.primary;
    return TweenAnimationBuilder<double>(
      tween: Tween(end: on ? 1 : 0),
      duration: MediaQuery.disableAnimationsOf(context) ? Duration.zero : _fade,
      // Always here, so that the child keeps its state as the background comes and goes.
      builder: (context, strength, child) => CustomPaint(
        painter: HighlightPainter(
          color: color.withValues(alpha: 0.16 * strength),
          bleed: bleed,
        ),
        child: child,
      ),
      child: child,
    );
  }
}

/// The background of [Highlight]: it reaches a little past the row, into the margin of the
/// list, so that the text does not touch its edge.
class HighlightPainter extends CustomPainter {
  const HighlightPainter({required this.color, required this.bleed});

  final Color color;
  final double bleed;

  static const double _side = 8;

  @override
  void paint(Canvas canvas, Size size) {
    if (color.a == 0) return;
    final rect = Rect.fromLTRB(-_side, -bleed, size.width + _side, size.height + bleed);
    canvas.drawRRect(
      RRect.fromRectAndRadius(rect, const Radius.circular(8)),
      Paint()..color = color,
    );
  }

  @override
  bool hitTest(Offset position) => false;

  @override
  bool shouldRepaint(HighlightPainter old) => old.color != color || old.bleed != bleed;
}
