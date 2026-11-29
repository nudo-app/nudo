import 'dart:async';

import 'package:auto_route/auto_route.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/providers/today_provider.dart';
import 'package:nudo/domain/views.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/l10n/project_name.dart';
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
    return ViewFrame(
      adder: QuickAddField(project: id),
      builder: (context, data) {
        final project = data.project(id);
        if (project == null) {
          // Deleted or archived (the server does not list archived ones): forget it and go
          // to Today. Only with data, so offline never gets here.
          WidgetsBinding.instance.addPostFrameCallback((_) {
            if (!context.mounted) return;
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
