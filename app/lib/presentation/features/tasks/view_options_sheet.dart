import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/providers/label_filter_provider.dart';
import 'package:nudo/domain/providers/tasks_snapshot.dart';
import 'package:nudo/domain/providers/view_settings_provider.dart';
import 'package:nudo/domain/tasks/older_completed_provider.dart';
import 'package:nudo/domain/view_settings.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/tasks/labels/label_sheet.dart';
import 'package:nudo_api/nudo_api.dart';

/// The app bar button that opens the [ViewOptionsSheet].
class ViewOptionsButton extends StatelessWidget {
  const ViewOptionsButton({super.key, this.project, this.completedChoices = true});

  /// The project of the view, whose labels are offered; `null` for those of all of them.
  final ProjectId? project;

  /// Whether the view has completed sections to choose about.
  final bool completedChoices;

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
          builder: (_) => ViewOptionsSheet(project: project, completedChoices: completedChoices),
        ),
      ),
    );
  }
}

/// How the lists are shown: which completed tasks, and the labels they are filtered by.
class ViewOptionsSheet extends ConsumerWidget {
  const ViewOptionsSheet({super.key, this.project, this.completedChoices = true});

  final ProjectId? project;
  final bool completedChoices;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final t = context.t;
    final theme = Theme.of(context);
    final settings = ref.watch(viewSettingsControllerProvider).value ?? const ViewSettings();
    final filter = ref.watch(labelFilterControllerProvider);
    // The older ones only where the view already shows them, so nothing more is asked.
    final older = completedChoices && settings.completed == CompletedFilter.all
        ? ref.watch(olderCompletedProvider(project)).value?.tasks
        : null;
    final tasks = ref.watch(tasksSnapshotProvider).value?.tasks ?? const <Task>[];
    final labels = filter.choices(
      [...tasks, ...?older].where((task) => project == null || task.projectId == project),
    );
    Widget heading(String text) => Padding(
      padding: const EdgeInsets.fromLTRB(20, 0, 20, 8),
      child: Text(text, style: theme.textTheme.titleMedium),
    );
    return SafeArea(
      child: SingleChildScrollView(
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            if (completedChoices) ...[
              heading(t.views.completedHeading),
              RadioGroup<CompletedFilter>(
                groupValue: settings.completed,
                onChanged: (choice) {
                  if (choice == null) return;
                  unawaited(
                    ref.read(viewSettingsControllerProvider.notifier).showCompleted(choice),
                  );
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
              const SizedBox(height: 12),
            ],
            SwitchListTile(
              key: const Key('show-ids'),
              value: settings.showIds,
              title: Text(t.views.showIds),
              onChanged: (value) =>
                  unawaited(ref.read(viewSettingsControllerProvider.notifier).showIds(value)),
            ),
            const SizedBox(height: 12),
            heading(t.views.labelsHeading),
            Padding(
              padding: const EdgeInsets.fromLTRB(20, 0, 20, 16),
              child: labels.isEmpty
                  ? Text(t.views.noLabels)
                  : Wrap(
                      spacing: 8,
                      runSpacing: 8,
                      children: [
                        for (final label in labels)
                          LabelToggleChip(
                            key: Key('filter-${label.name}'),
                            name: label.name,
                            color: label.color,
                            checked: filter.contains(label.name),
                            onTap: () =>
                                ref.read(labelFilterControllerProvider.notifier).toggle(label),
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
