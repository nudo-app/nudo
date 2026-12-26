import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/providers/view_settings_provider.dart';
import 'package:nudo/domain/view_settings.dart';
import 'package:nudo/i18n/strings.g.dart';

/// The app bar button that opens the [ViewOptionsSheet].
class ViewOptionsButton extends StatelessWidget {
  const ViewOptionsButton({super.key});

  @override
  Widget build(BuildContext context) {
    return IconButton(
      key: const Key('view-options'),
      icon: const Icon(Icons.tune),
      tooltip: context.t.views.options,
      onPressed: () => unawaited(
        showModalBottomSheet<void>(
          context: context,
          isScrollControlled: true,
          showDragHandle: true,
          builder: (_) => const ViewOptionsSheet(),
        ),
      ),
    );
  }
}

/// How the lists are shown: which completed tasks.
class ViewOptionsSheet extends ConsumerWidget {
  const ViewOptionsSheet({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final t = context.t;
    final theme = Theme.of(context);
    final settings = ref.watch(viewSettingsControllerProvider).value ?? const ViewSettings();
    return SafeArea(
      child: SingleChildScrollView(
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Padding(
              padding: const EdgeInsets.fromLTRB(20, 0, 20, 8),
              child: Text(t.views.completedHeading, style: theme.textTheme.titleMedium),
            ),
            RadioGroup<CompletedFilter>(
              groupValue: settings.completed,
              onChanged: (choice) {
                if (choice == null) return;
                unawaited(ref.read(viewSettingsControllerProvider.notifier).showCompleted(choice));
              },
              child: Column(
                children: [
                  for (final choice in CompletedFilter.values)
                    RadioListTile<CompletedFilter>(
                      key: Key('completed-${choice.name}'),
                      value: choice,
                      title: Text(switch (choice) {
                        CompletedFilter.today => t.views.completedToday,
                        CompletedFilter.todayAndYesterday => t.views.completedTodayAndYesterday,
                        CompletedFilter.all => t.views.completedAll,
                        CompletedFilter.none => t.views.completedNone,
                      }),
                    ),
                ],
              ),
            ),
          ],
        ),
      ),
    );
  }
}
