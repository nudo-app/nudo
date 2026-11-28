import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/tasks/due_patch.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo_api/nudo_api.dart';

/// The quick choices of a due date: Today, Tomorrow, Next Monday and No date. The chip whose
/// date is [selected] (none for null) shows as chosen; [onSelected] gets the date of the chip
/// tapped, or null for No date. A null [onSelected] disables them all.
class DueChips extends StatelessWidget {
  const DueChips({
    super.key,
    required this.today,
    required this.selected,
    required this.onSelected,
  });

  final LocalDate today;
  final LocalDate? selected;
  final ValueChanged<LocalDate?>? onSelected;

  @override
  Widget build(BuildContext context) {
    final t = context.t.tasks;
    final labels = {
      DuePreset.today: context.t.common.today,
      DuePreset.tomorrow: context.t.common.tomorrow,
      DuePreset.nextMonday: t.nextMonday,
    };
    return Wrap(
      spacing: 8,
      runSpacing: 4,
      children: [
        for (final preset in DuePreset.values)
          _chip(
            key: Key('due-${preset.name}'),
            label: labels[preset]!,
            date: presetDate(preset, today),
          ),
        _chip(key: const Key('due-none'), label: t.noDate, date: null),
      ],
    );
  }

  Widget _chip({required Key key, required String label, required LocalDate? date}) {
    return ChoiceChip(
      key: key,
      label: Text(label),
      selected: selected == date,
      onSelected: onSelected == null ? null : (_) => onSelected!(date),
    );
  }
}
