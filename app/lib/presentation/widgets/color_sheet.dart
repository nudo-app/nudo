import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/tasks/labels/label_chip.dart';

/// What the hexadecimal field takes.
final _hexInput = RegExp('[#0-9a-fA-F]'); // i18n-ignore: a pattern, not text

/// A color as it can be typed: one optional `#` and six hexadecimal digits.
final _hexColor = RegExp(r'^#?([0-9a-fA-F]{6})$'); // i18n-ignore: a pattern, not text

/// Opens a sheet to choose a color among [swatches], as `#rrggbb`, with [current] marked even
/// if it is not one of them. With [hex], any other can be typed. Null if it was dismissed.
Future<String?> showColorSheet(
  BuildContext context, {
  required String current,
  required List<String> swatches,
  bool hex = false,
}) => showModalBottomSheet<String>(
  context: context,
  isScrollControlled: true,
  showDragHandle: true,
  builder: (_) => _ColorSheet(current: current, swatches: swatches, hex: hex),
);

/// A round sample of [color], with a check when [selected].
class ColorDot extends StatelessWidget {
  const ColorDot({super.key, required this.color, this.selected = false, this.size = 40});

  final String color;
  final bool selected;
  final double size;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final fill = parseLabelColor(color) ?? scheme.surfaceContainerHighest;
    return Container(
      width: size,
      height: size,
      decoration: BoxDecoration(
        color: fill,
        shape: BoxShape.circle,
        border: Border.all(
          color: selected ? scheme.onSurface : scheme.outlineVariant,
          width: selected ? 2 : 1,
        ),
      ),
      child: selected ? Icon(Icons.check, size: size / 2, color: labelTextColor(fill)) : null,
    );
  }
}

class _ColorSheet extends StatefulWidget {
  const _ColorSheet({required this.current, required this.swatches, required this.hex});

  final String current;
  final List<String> swatches;
  final bool hex;

  @override
  State<_ColorSheet> createState() => _ColorSheetState();
}

class _ColorSheetState extends State<_ColorSheet> {
  final _hex = TextEditingController();

  @override
  void dispose() {
    _hex.dispose();
    super.dispose();
  }

  /// The color typed, as the server takes it; null while it is not six hexadecimal digits.
  String? get _typed {
    final digits = _hexColor.firstMatch(_hex.text.trim())?.group(1);
    return digits == null ? null : '#${digits.toLowerCase()}';
  }

  void _useTyped() {
    final typed = _typed;
    if (typed != null) Navigator.of(context).pop(typed);
  }

  @override
  Widget build(BuildContext context) {
    final t = context.t.common;
    final current = parseLabelColor(widget.current);
    final known = widget.swatches.any((color) => parseLabelColor(color) == current);
    return SafeArea(
      child: SingleChildScrollView(
        padding: EdgeInsets.fromLTRB(16, 0, 16, 16 + MediaQuery.viewInsetsOf(context).bottom),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(t.chooseColor, style: Theme.of(context).textTheme.titleMedium),
            const SizedBox(height: 16),
            Wrap(
              spacing: 12,
              runSpacing: 12,
              children: [
                for (final color in [if (!known) widget.current, ...widget.swatches])
                  Semantics(
                    button: true,
                    selected: parseLabelColor(color) == current,
                    label: color,
                    child: InkWell(
                      key: ValueKey('color-$color'),
                      customBorder: const CircleBorder(),
                      onTap: () => Navigator.of(context).pop(color),
                      child: ColorDot(color: color, selected: parseLabelColor(color) == current),
                    ),
                  ),
              ],
            ),
            if (widget.hex) ...[
              const SizedBox(height: 16),
              Row(
                children: [
                  Expanded(
                    child: TextField(
                      key: const Key('color-hex'),
                      controller: _hex,
                      autocorrect: false,
                      enableSuggestions: false,
                      inputFormatters: [FilteringTextInputFormatter.allow(_hexInput)],
                      textInputAction: TextInputAction.done,
                      decoration: InputDecoration(
                        labelText: t.hexColor,
                        helperText: t.hexColorHelp,
                      ),
                      onChanged: (_) => setState(() {}),
                      onSubmitted: (_) => _useTyped(),
                    ),
                  ),
                  const SizedBox(width: 12),
                  FilledButton(
                    key: const Key('color-use'),
                    onPressed: _typed == null ? null : _useTyped,
                    child: Text(t.useColor),
                  ),
                ],
              ),
            ],
          ],
        ),
      ),
    );
  }
}
