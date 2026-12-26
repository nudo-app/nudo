import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/providers/label_filter_provider.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/tasks/labels/label_chip.dart';

/// The labels the lists are filtered by, each with a ✕ that takes it out; nothing without
/// a filter.
class LabelFilterPills extends ConsumerWidget {
  const LabelFilterPills({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final filter = ref.watch(labelFilterControllerProvider);
    if (filter.isEmpty) return const SizedBox.shrink();
    final scheme = Theme.of(context).colorScheme;
    return Padding(
      padding: const EdgeInsets.fromLTRB(20, 0, 20, 4),
      child: Wrap(
        spacing: 8,
        children: [
          for (final label in filter.labels)
            _pill(
              context,
              scheme,
              name: label.name,
              color: parseLabelColor(label.color),
              onRemove: () => ref.read(labelFilterControllerProvider.notifier).remove(label.name),
            ),
        ],
      ),
    );
  }

  Widget _pill(
    BuildContext context,
    ColorScheme scheme, {
    required String name,
    required Color? color,
    required VoidCallback onRemove,
  }) {
    final text = color == null ? scheme.onSurface : labelTextColor(color);
    return InputChip(
      key: Key('pill-$name'),
      label: Text(name),
      labelStyle: Theme.of(context).textTheme.labelLarge?.copyWith(color: text),
      backgroundColor: color ?? scheme.surfaceContainerHighest,
      // As in [LabelChip]: an almost white label would be lost on the light surface.
      side: scheme.brightness == Brightness.light
          ? BorderSide(color: scheme.outlineVariant)
          : BorderSide.none,
      deleteIcon: const Icon(Icons.close, size: 16),
      deleteIconColor: text,
      deleteButtonTooltipMessage: context.t.views.removeLabel(name: name),
      onDeleted: onRemove,
    );
  }
}
