import 'package:material_ui/material_ui.dart';
import 'package:nudo/i18n/strings.g.dart';

/// The round checkbox of a task. With no [onChanged] it only shows the state: the lists draw
/// it and the writes wire it.
class RoundCheckbox extends StatelessWidget {
  const RoundCheckbox({super.key, required this.checked, this.onChanged});

  final bool checked;
  final ValueChanged<bool>? onChanged;

  static const double size = 26;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final color = checked ? scheme.primary : scheme.outline;
    final t = context.t.views;
    return Semantics(
      checked: checked,
      label: checked ? t.completedTask : t.openTask,
      child: InkResponse(
        onTap: onChanged == null ? null : () => onChanged!(!checked),
        radius: size,
        child: Container(
          width: size,
          height: size,
          decoration: BoxDecoration(
            shape: BoxShape.circle,
            color: checked ? scheme.primary : null,
            border: Border.all(color: color, width: 2),
          ),
          child: checked ? Icon(Icons.check, size: 16, color: scheme.onPrimary) : null,
        ),
      ),
    );
  }
}
