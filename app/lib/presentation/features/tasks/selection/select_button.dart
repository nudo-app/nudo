import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/last_view.dart';
import 'package:nudo/domain/tasks/selection_provider.dart';
import 'package:nudo/i18n/strings.g.dart';

/// The button of the bar of a list that enters its selection mode. A project has it in its
/// menu instead.
class SelectButton extends ConsumerWidget {
  const SelectButton({super.key, required this.view});

  final LastView view;

  @override
  Widget build(BuildContext context, WidgetRef ref) => IconButton(
    key: const Key('select'),
    icon: const Icon(Icons.checklist),
    tooltip: context.t.tasks.selection.select,
    onPressed: () => ref.read(selectionProvider(view).notifier).enter(),
  );
}
