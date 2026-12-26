import 'dart:async';

import 'package:auto_route/auto_route.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/providers/project_writer.dart';
import 'package:nudo/domain/providers/tasks_snapshot.dart';
import 'package:nudo/domain/stage_list.dart';
import 'package:nudo/domain/tasks/stage.dart';
import 'package:nudo/domain/tasks_data.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/stages/stage_sheets.dart';
import 'package:nudo/presentation/l10n/error_message.dart';
import 'package:nudo/presentation/l10n/project_name.dart';
import 'package:nudo/presentation/l10n/stage_name.dart';
import 'package:nudo/presentation/navigation/leave_gone_project.dart';
import 'package:nudo/presentation/widgets/color_sheet.dart';
import 'package:nudo/presentation/widgets/undo_notice.dart';
import 'package:nudo/presentation/widgets/view_frame.dart';
import 'package:nudo_api/nudo_api.dart';

/// The stages of a project, in order, to add, change, reorder and delete them. Only its
/// owner may.
@RoutePage()
class StagesPage extends ConsumerWidget {
  const StagesPage({super.key, @PathParam('projectId') required this.projectId});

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
        return _Stages(project: project, data: data);
      },
    );
  }
}

class _Stages extends ConsumerStatefulWidget {
  const _Stages({required this.project, required this.data});

  final ProjectSummary project;
  final TasksData data;

  @override
  ConsumerState<_Stages> createState() => _StagesState();
}

class _StagesState extends ConsumerState<_Stages> {
  /// The list as it was when a drag started, shown until it ends: a reload must not move
  /// the rows under the finger.
  List<StageDef>? _held;

  /// Where the row being dragged started.
  var _from = 0;

  ProjectId get _id => widget.project.id;

  /// Sends a change made from the page itself, and says why it did not go through.
  Future<void> _apply(SetStages? Function(List<StageDef>) change) async {
    final messenger = ScaffoldMessenger.of(context);
    final t = context.t;
    final edits = ref.read(stageEditsProvider(_id).notifier);
    try {
      if (!await edits.apply(change)) showUndoNotice(messenger, t, t.stages.busy);
    } on Object catch (error) {
      showUndoNotice(messenger, t, errorMessage(t, error));
    }
  }

  void _release() {
    if (_held != null) setState(() => _held = null);
  }

  void _move(List<StageDef> shown, int from, int to) {
    _release();
    if (from == to) return;
    final rest = [...shown];
    final id = rest.removeAt(from).id;
    final after = to == 0 ? null : rest[to - 1].id;
    unawaited(
      _apply((current) {
        final stages = movedAfter(current, id, after);
        return identical(stages, current) ? null : SetStages(stages: stages);
      }),
    );
  }

  Future<void> _template() async {
    final custom = widget.project.stages.any((stage) => !isMandatoryStage(stage.id));
    if (custom && !await showTemplateDialog(context)) return;
    if (mounted) await _apply(templateChange);
  }

  @override
  Widget build(BuildContext context) {
    final t = context.t.stages;
    final theme = Theme.of(context);
    final project = widget.project;
    final snapshot = ref.watch(tasksSnapshotProvider);
    final sending = ref.watch(stageEditsProvider(_id));
    final owner = project.role == Role.owner;
    final locked = !owner || sending != null || snapshot.isLoading || snapshot.hasError;
    final stages = _held ?? sending ?? project.stages;
    return CustomScrollView(
      physics: const AlwaysScrollableScrollPhysics(),
      slivers: [
        SliverList.list(
          children: [
            Padding(
              padding: const EdgeInsets.fromLTRB(20, 8, 20, 4),
              child: Text(t.title, style: theme.textTheme.displaySmall),
            ),
            Padding(
              padding: const EdgeInsets.fromLTRB(20, 0, 20, 12),
              child: Text(
                projectName(
                  context.t,
                  isInbox: project.kind == ProjectKind.inbox,
                  name: project.name,
                ),
                style: theme.textTheme.titleMedium,
              ),
            ),
          ],
        ),
        SliverReorderableList(
          itemCount: stages.length,
          onReorderStart: (index) {
            _from = index;
            setState(() => _held = stages);
          },
          // [gap] counts the row still in its place. Nothing else is called for a row
          // that lands where it was.
          onReorderEnd: (gap) {
            if (gap == _from || gap == _from + 1) _release();
          },
          onReorderItem: (from, to) => _move(stages, from, to),
          proxyDecorator: (child, index, animation) =>
              Material(color: theme.colorScheme.surfaceContainerHigh, elevation: 4, child: child),
          itemBuilder: (context, index) {
            final stage = stages[index];
            final row = _StageRow(
              stage: stage,
              index: index,
              open: widget.data.tasks
                  .where(
                    (task) =>
                        task.projectId == _id && task.stage == stage.id && task.completedAt == null,
                  )
                  .length,
              locked: locked,
              onTap: () => unawaited(showStageSheet(context, _id, stage)),
            );
            // The list drops a drag without any call when its pointer is cancelled or
            // another touch lands on a row.
            return Listener(
              key: ValueKey('stage-row-${stage.id}'),
              onPointerDown: (_) => _release(),
              onPointerCancel: (_) => _release(),
              child: row,
            );
          },
        ),
        SliverPadding(
          padding: const EdgeInsets.fromLTRB(20, 12, 20, 32),
          sliver: SliverList.list(
            children: [
              OutlinedButton.icon(
                key: const Key('stage-add'),
                icon: const Icon(Icons.add),
                label: Text(t.add),
                onPressed: locked || stages.length >= maxStages
                    ? null
                    : () => unawaited(showAddStageSheet(context, _id)),
              ),
              if (templateChange(stages) != null)
                TextButton(
                  key: const Key('stage-template'),
                  onPressed: locked ? null : () => unawaited(_template()),
                  child: Text(t.template),
                ),
            ],
          ),
        ),
      ],
    );
  }
}

class _StageRow extends StatelessWidget {
  const _StageRow({
    required this.stage,
    required this.index,
    required this.open,
    required this.locked,
    required this.onTap,
  });

  final StageDef stage;
  final int index;

  /// The open tasks in the stage.
  final int open;
  final bool locked;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    return Material(
      type: MaterialType.transparency,
      child: ListTile(
        leading: ColorDot(color: paintedColor(stage, scheme.brightness), size: 20),
        title: Text(
          stageName(context.t, stage.id, stage),
          style: TextStyle(color: stageColor(stage, scheme)),
        ),
        subtitle: Text(stage.id),
        trailing: Row(
          mainAxisSize: MainAxisSize.min,
          children: [
            Text(context.t.projects.openTasks(n: open)),
            // `open` is always first, so it has no handle; the space keeps the counts in
            // line.
            if (stage.id == StageId.open)
              const SizedBox(width: 40)
            else
              ReorderableDragStartListener(
                index: index,
                enabled: !locked,
                child: Semantics(
                  label: context.t.stages.drag,
                  child: Padding(
                    key: ValueKey('stage-handle-${stage.id}'),
                    padding: const EdgeInsets.only(left: 16),
                    child: const Icon(Icons.drag_handle),
                  ),
                ),
              ),
          ],
        ),
        onTap: locked ? null : onTap,
      ),
    );
  }
}
