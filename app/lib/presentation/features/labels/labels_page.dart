import 'dart:async';

import 'package:auto_route/auto_route.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/tasks/labels_provider.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/labels/label_edit_sheet.dart';
import 'package:nudo/presentation/features/tasks/labels/label_chip.dart';
import 'package:nudo/presentation/l10n/error_message.dart';
import 'package:nudo/presentation/l10n/project_name.dart';
import 'package:nudo/presentation/navigation/leave_gone_project.dart';
import 'package:nudo/presentation/widgets/view_frame.dart';
import 'package:nudo_api/nudo_api.dart';

/// The labels of a project, each with its open tasks; a tap edits one. Any member may.
@RoutePage()
class LabelsPage extends ConsumerWidget {
  const LabelsPage({super.key, @PathParam('projectId') required this.projectId});

  final String projectId;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final id = ProjectId(projectId);
    return ViewFrame(
      builder: (context, data) {
        final project = data.project(id);
        if (project == null) {
          // Lost while the page was open (removed from it, or deleted).
          WidgetsBinding.instance.addPostFrameCallback((_) {
            if (context.mounted) unawaited(leaveGoneProject(context, ref));
          });
          return ListView();
        }
        return _Labels(project: project);
      },
    );
  }
}

class _Labels extends ConsumerWidget {
  const _Labels({required this.project});

  final ProjectSummary project;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final t = context.t.labels;
    final theme = Theme.of(context);
    final supported = ref.watch(labelEditSupportedProvider);
    final labels = ref.watch(projectLabelsProvider(project.id));
    // What is already shown stays while a later read fails: offline has its own banner.
    final failed = supported.hasError && !supported.hasValue
        ? supported.error
        : labels.hasError && !labels.hasValue
        ? labels.error
        : null;
    return ListView(
      physics: const AlwaysScrollableScrollPhysics(),
      padding: const EdgeInsets.only(bottom: 32),
      children: [
        Padding(
          padding: const EdgeInsets.fromLTRB(20, 8, 20, 4),
          child: Text(t.title, style: theme.textTheme.displaySmall),
        ),
        Padding(
          padding: const EdgeInsets.fromLTRB(20, 0, 20, 12),
          child: Text(
            projectName(context.t, isInbox: project.kind == ProjectKind.inbox, name: project.name),
            style: theme.textTheme.titleMedium,
          ),
        ),
        if (failed != null)
          ListTile(key: const Key('labels-error'), title: Text(errorMessage(context.t, failed)))
        else if (!supported.hasValue || !labels.hasValue)
          const Padding(
            padding: EdgeInsets.all(24),
            child: Center(child: CircularProgressIndicator()),
          )
        else if (labels.requireValue.isEmpty)
          ListTile(title: Text(t.empty))
        else
          for (final label in labels.requireValue)
            ListTile(
              key: ValueKey('label-row-${label.name}'),
              title: Align(
                alignment: Alignment.centerLeft,
                child: LabelChip(name: label.name, color: label.color),
              ),
              trailing: Text(context.t.projects.openTasks(n: label.openTasks)),
              onTap: () => unawaited(showLabelEditSheet(context, label)),
            ),
      ],
    );
  }
}
