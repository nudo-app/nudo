import 'dart:async';

import 'package:auto_route/auto_route.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/factory_view.dart';
import 'package:nudo/domain/last_view.dart';
import 'package:nudo/domain/providers/members_provider.dart';
import 'package:nudo/domain/providers/project_writer.dart';
import 'package:nudo/domain/providers/tasks_snapshot.dart';
import 'package:nudo/domain/providers/today_provider.dart';
import 'package:nudo/domain/providers/view_settings_provider.dart';
import 'package:nudo/domain/tasks/selection_provider.dart';
import 'package:nudo/domain/tasks/stage.dart';
import 'package:nudo/domain/views.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/l10n/error_message.dart';
import 'package:nudo/presentation/l10n/project_name.dart';
import 'package:nudo/presentation/features/search/search_button.dart';
import 'package:nudo/presentation/features/tasks/completed_task_sections.dart';
import 'package:nudo/presentation/features/tasks/project_dialogs.dart';
import 'package:nudo/presentation/features/tasks/quick_add/quick_add_field.dart';
import 'package:nudo/presentation/features/tasks/view_options_sheet.dart';
import 'package:nudo/presentation/navigation/app_router.dart';
import 'package:nudo/presentation/widgets/view_frame.dart';
import 'package:nudo/services/storage.dart';
import 'package:nudo_api/nudo_api.dart';

/// The tasks of one project.
@RoutePage()
class ProjectPage extends ConsumerWidget {
  const ProjectPage({super.key, @PathParam('projectId') required this.projectId});

  final String projectId;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final today = ref.watch(todayProvider);
    final id = ProjectId(projectId);
    // Sharing needs a server that has members, and the inbox is not shareable.
    final canShare = ref.watch(membersSupportedProvider).value ?? false;
    final summary = ref.watch(tasksSnapshotProvider).value?.project(id);
    final shareable = summary != null && summary.kind != ProjectKind.inbox;
    final canGroup = hasFactory(summary);
    final factory = canGroup && (ref.watch(viewSettingsControllerProvider).value?.factory ?? false);
    return ViewFrame(
      selection: ProjectView(id),
      // A new task has no stage, so the factory view would not show it.
      adder: factory ? null : QuickAddField(project: id),
      actions: [
        SearchButton(project: id),
        if (canGroup)
          IconButton(
            key: const Key('factory'),
            icon: const Icon(Icons.view_kanban_outlined),
            selectedIcon: const Icon(Icons.view_kanban),
            isSelected: factory,
            tooltip: context.t.views.factory,
            onPressed: () =>
                unawaited(ref.read(viewSettingsControllerProvider.notifier).showFactory(!factory)),
          ),
        ViewOptionsButton(project: id),
        if (canShare && shareable)
          IconButton(
            key: const Key('members'),
            icon: const Icon(Icons.group_outlined),
            tooltip: context.t.members.action,
            onPressed: () => unawaited(context.router.push(MembersRoute(projectId: projectId))),
          ),
        if (summary != null) _ProjectMenu(project: summary),
      ],
      builder: (context, data) {
        final project = data.project(id);
        if (project == null) {
          // Deleted or archived (the server does not list archived ones): forget it and go
          // to Today. Only with data, so offline never gets here.
          WidgetsBinding.instance.addPostFrameCallback((_) {
            // Not while the members, labels, stages or stats page is over it: that one takes the
            // way out.
            if (!context.mounted || ModalRoute.of(context)?.isCurrent != true) return;
            ref
                .read(storageServiceProvider)
                .setLastView(null)
                .then<void>((_) {}, onError: (Object _) {});
            unawaited(context.router.replace(const TodayRoute()));
          });
        }
        return CompletedTaskSections(
          project: id,
          title: project == null
              ? ''
              : projectName(
                  context.t,
                  isInbox: project.kind == ProjectKind.inbox,
                  name: project.name,
                ),
          sections: (completed, older, labels) => (factory ? factoryView : projectView)(
            data,
            id,
            today,
            completed: completed,
            older: older,
            labels: labels,
          ),
          data: data,
          today: today,
          empty: factory ? context.t.views.emptyFactory : context.t.views.emptyProject,
          // The stages of the factory view are not an order.
          reorderable: !factory,
        );
      },
    );
  }
}

/// What can be done with a project from its menu.
enum _ProjectAction { select, stats, labels, stages, rename, delete }

/// The `⋮` menu of a project, with what this user may do with it: selecting tasks, the
/// statistics and the labels for any member, and for the owner the stages, renaming and
/// deleting it.
class _ProjectMenu extends ConsumerWidget {
  const _ProjectMenu({required this.project});

  final ProjectSummary project;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final t = context.t.projects;
    // The inbox has a fixed name and stays.
    final owned = project.role == Role.owner && project.kind != ProjectKind.inbox;
    final actions = [
      (_ProjectAction.select, context.t.tasks.selection.select),
      (_ProjectAction.stats, context.t.stats.title),
      (_ProjectAction.labels, context.t.tasks.labels),
      // A server older than level 12 sends no stages and has no route to set them.
      if (project.role == Role.owner && project.stages.isNotEmpty)
        (_ProjectAction.stages, context.t.stages.title),
      if (owned) ...[(_ProjectAction.rename, t.rename), (_ProjectAction.delete, t.delete)],
    ];
    return PopupMenuButton<_ProjectAction>(
      key: const Key('project-menu'),
      tooltip: t.menu,
      onSelected: (action) => unawaited(switch (action) {
        _ProjectAction.select => Future.sync(
          () => ref.read(selectionProvider(ProjectView(project.id)).notifier).enter(),
        ),
        _ProjectAction.stats => context.router.push(ProjectStatsRoute(projectId: project.id.value)),
        _ProjectAction.labels => context.router.push(LabelsRoute(projectId: project.id.value)),
        _ProjectAction.stages => context.router.push(StagesRoute(projectId: project.id.value)),
        _ProjectAction.rename => _rename(context, ref),
        _ProjectAction.delete => _delete(context, ref),
      }),
      itemBuilder: (context) => [
        for (final (action, label) in actions)
          PopupMenuItem(key: ValueKey('project-${action.name}'), value: action, child: Text(label)),
      ],
    );
  }

  Future<void> _rename(BuildContext context, WidgetRef ref) async {
    final writer = ref.read(projectWriterProvider.notifier);
    final name = await showRenameProjectDialog(context, project.name);
    if (name == null || name == project.name || !context.mounted) return;
    try {
      await writer.rename(project.id, name);
    } on Object catch (error) {
      if (context.mounted) _say(context, error);
    }
  }

  /// Always asks, also without tasks: there is no undo. Nothing is deleted if what goes
  /// with the project cannot be counted.
  Future<void> _delete(BuildContext context, WidgetRef ref) async {
    final writer = ref.read(projectWriterProvider.notifier);
    try {
      final counts = await writer.counts(project.id);
      // Not over another page, if the person moved on while it was counting.
      if (!context.mounted || ModalRoute.of(context)?.isCurrent != true) return;
      final sure = await showDeleteProjectDialog(
        context,
        name: project.name,
        counts: counts,
        shared: project.shared,
      );
      // The reload takes the page to Today, as for a project deleted elsewhere.
      if (sure) await writer.delete(project.id);
    } on Object catch (error) {
      if (context.mounted) _say(context, error);
    }
  }

  void _say(BuildContext context, Object error) {
    ScaffoldMessenger.of(context)
      ..hideCurrentSnackBar()
      ..showSnackBar(SnackBar(content: Text(errorMessage(context.t, error))));
  }
}
