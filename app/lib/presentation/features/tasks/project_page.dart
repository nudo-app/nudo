import 'dart:async';

import 'package:auto_route/auto_route.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/providers/members_provider.dart';
import 'package:nudo/domain/providers/tasks_snapshot.dart';
import 'package:nudo/domain/providers/today_provider.dart';
import 'package:nudo/domain/views.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/l10n/project_name.dart';
import 'package:nudo/presentation/features/search/search_button.dart';
import 'package:nudo/presentation/features/tasks/quick_add/quick_add_field.dart';
import 'package:nudo/presentation/navigation/app_router.dart';
import 'package:nudo/presentation/widgets/task_sections.dart';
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
    final kind = ref.watch(tasksSnapshotProvider).value?.project(id)?.kind;
    final shareable = kind != null && kind != ProjectKind.inbox;
    return ViewFrame(
      adder: QuickAddField(project: id),
      actions: [
        SearchButton(project: id),
        if (canShare && shareable)
          IconButton(
            key: const Key('members'),
            icon: const Icon(Icons.group_outlined),
            tooltip: context.t.members.action,
            onPressed: () => unawaited(context.router.push(MembersRoute(projectId: projectId))),
          ),
      ],
      builder: (context, data) {
        final project = data.project(id);
        if (project == null) {
          // Deleted or archived (the server does not list archived ones): forget it and go
          // to Today. Only with data, so offline never gets here.
          WidgetsBinding.instance.addPostFrameCallback((_) {
            // Not while the members page is over it: that one takes the way out.
            if (!context.mounted || ModalRoute.of(context)?.isCurrent != true) return;
            ref
                .read(storageServiceProvider)
                .setLastView(null)
                .then<void>((_) {}, onError: (Object _) {});
            unawaited(context.router.replace(const TodayRoute()));
          });
        }
        return TaskSections(
          title: project == null
              ? ''
              : projectName(
                  context.t,
                  isInbox: project.kind == ProjectKind.inbox,
                  name: project.name,
                ),
          sections: projectView(data, id, today),
          data: data,
          today: today,
          empty: context.t.views.emptyProject,
        );
      },
    );
  }
}
