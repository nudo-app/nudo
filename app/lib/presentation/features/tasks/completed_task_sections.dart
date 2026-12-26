import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/label_filter.dart';
import 'package:nudo/domain/providers/label_filter_provider.dart';
import 'package:nudo/domain/providers/view_settings_provider.dart';
import 'package:nudo/domain/tasks/older_completed_provider.dart';
import 'package:nudo/domain/tasks_data.dart';
import 'package:nudo/domain/view_settings.dart';
import 'package:nudo/domain/views.dart';
import 'package:nudo/presentation/widgets/task_sections.dart';
import 'package:nudo_api/nudo_api.dart';

/// The [TaskSections] of a view that has completed tasks: [sections] forms them with the
/// filter the user chose and, with every completed task shown, the older ones loaded so far.
class CompletedTaskSections extends ConsumerWidget {
  const CompletedTaskSections({
    super.key,
    this.project,
    required this.title,
    this.subtitle,
    required this.sections,
    required this.data,
    required this.today,
    required this.empty,
    this.showProject = false,
    this.reorderable = false,
  });

  /// The project of the view, which bounds the older tasks; `null` for all of them.
  final ProjectId? project;
  final String title;
  final String? subtitle;
  final List<TaskSection> Function(CompletedFilter completed, List<Task> older, LabelFilter labels)
  sections;
  final TasksData data;
  final LocalDate today;
  final String empty;
  final bool showProject;
  final bool reorderable;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final completed =
        ref.watch(viewSettingsControllerProvider).value?.completed ??
        const ViewSettings().completed;
    // Watched only when shown, so that nothing is asked otherwise.
    final older = completed == CompletedFilter.all
        ? ref.watch(olderCompletedProvider(project))
        : null;
    return TaskSections(
      title: title,
      subtitle: subtitle,
      sections: sections(
        completed,
        older?.value?.tasks ?? const [],
        ref.watch(labelFilterControllerProvider),
      ),
      data: data,
      today: today,
      empty: empty,
      showProject: showProject,
      project: project,
      reorderable: reorderable,
      older: older == null
          ? null
          : OlderTasksFooter(
              left: older.value?.left ?? 0,
              loading: older.isLoading,
              firstLoad: older.isLoading && !older.hasValue,
              error: older.error,
              onLoadMore: () => ref.read(olderCompletedLimitProvider(project).notifier).loadMore(),
              onRetry: () => ref.invalidate(olderCompletedProvider(project)),
            ),
    );
  }
}
