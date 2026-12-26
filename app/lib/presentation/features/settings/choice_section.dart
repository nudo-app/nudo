import 'dart:async';

import 'package:material_ui/material_ui.dart';
import 'package:nudo/presentation/features/settings/section_title.dart';

/// A setting with one value of a few: its title and a radio tile for each, keyed
/// `<keyPrefix>-<name of the value>`.
class ChoiceSection<T extends Enum> extends StatelessWidget {
  const ChoiceSection({
    super.key,
    required this.title,
    required this.values,
    required this.selected,
    required this.keyPrefix,
    required this.label,
    required this.onSelected,
  });

  final String title;
  final List<T> values;
  final T selected;
  final String keyPrefix;
  final String Function(T value) label;
  final Future<void> Function(T value) onSelected;

  @override
  Widget build(BuildContext context) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        SectionTitle(title),
        RadioGroup<T>(
          groupValue: selected,
          onChanged: (value) {
            if (value != null) unawaited(onSelected(value));
          },
          child: Column(
            children: [
              for (final value in values)
                RadioListTile<T>(
                  key: Key('$keyPrefix-${value.name}'),
                  value: value,
                  title: Text(label(value)),
                ),
            ],
          ),
        ),
      ],
    );
  }
}
