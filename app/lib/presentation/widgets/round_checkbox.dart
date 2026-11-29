import 'package:material_ui/material_ui.dart';
import 'package:nudo/i18n/strings.g.dart';

/// The round checkbox of a task. With no [onChanged] it only shows the state. While [busy]
/// (a write of its task is on its way to the server) it looks disabled and ignores taps.
class RoundCheckbox extends StatelessWidget {
  const RoundCheckbox({
    super.key,
    required this.checked,
    this.onChanged,
    this.busy = false,
    this.size = defaultSize,
  });

  final bool checked;
  final ValueChanged<bool>? onChanged;
  final bool busy;

  /// The diameter of a task's checkbox.
  static const double defaultSize = 19;

  final double size;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final color = checked ? scheme.primary : scheme.outline;
    final t = context.t.views;
    return Semantics(
      checked: checked,
      enabled: !busy,
      label: checked ? t.completedTask : t.openTask,
      child: Opacity(
        opacity: busy ? 0.4 : 1,
        child: InkResponse(
          onTap: onChanged == null || busy ? null : () => onChanged!(!checked),
          radius: size,
          child: Container(
            width: size,
            height: size,
            decoration: BoxDecoration(
              shape: BoxShape.circle,
              color: checked ? scheme.primary : null,
              border: Border.all(color: color, width: 2),
            ),
            child: checked ? Icon(Icons.check, size: size * 0.63, color: scheme.onPrimary) : null,
          ),
        ),
      ),
    );
  }
}
