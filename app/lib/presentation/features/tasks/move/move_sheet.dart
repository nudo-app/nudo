import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/providers/tasks_snapshot.dart';
import 'package:nudo/domain/tasks/move_targets.dart';
import 'package:nudo/domain/tasks_data.dart';
import 'package:nudo/domain/text_match.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/l10n/project_name.dart';
import 'package:nudo_api/nudo_api.dart';

/// Opens the sheet to pick where to move to and returns the choice, or `null` if it is
/// dismissed. [targets] says what to offer, and is asked again after every reload.
Future<MoveTarget?> showMoveSheet(
  BuildContext context, {
  required List<MoveTarget> Function(TasksData data) targets,
  String? empty,
}) {
  return showModalBottomSheet<MoveTarget>(
    context: context,
    isScrollControlled: true,
    showDragHandle: true,
    builder: (context) => MoveSheet(targets: targets, empty: empty),
  );
}

/// The destinations of a move: no parent, tasks and projects, in that order. Typing filters
/// them as the pickers of the TUI do, the best match first within each of the three groups.
class MoveSheet extends ConsumerStatefulWidget {
  const MoveSheet({super.key, required this.targets, this.empty});

  final List<MoveTarget> Function(TasksData data) targets;

  /// What it says when there is nowhere to move to, when not the one of a single task.
  final String? empty;

  @override
  ConsumerState<MoveSheet> createState() => _MoveSheetState();
}

class _MoveSheetState extends ConsumerState<MoveSheet> {
  final _query = TextEditingController();

  @override
  void dispose() {
    _query.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final data = ref.watch(tasksSnapshotProvider).value;
    return SafeArea(
      child: Padding(
        padding: EdgeInsets.only(bottom: MediaQuery.viewInsetsOf(context).bottom),
        child: ConstrainedBox(
          constraints: BoxConstraints(maxHeight: MediaQuery.sizeOf(context).height * 0.7),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              Padding(
                padding: const EdgeInsets.fromLTRB(16, 0, 16, 8),
                child: TextField(
                  key: const Key('move-search'),
                  controller: _query,
                  onChanged: (_) => setState(() {}),
                  decoration: InputDecoration(hintText: context.t.tasks.moveSearch),
                ),
              ),
              Flexible(
                child: data == null
                    ? const Padding(
                        padding: EdgeInsets.all(24),
                        child: Center(child: CircularProgressIndicator()),
                      )
                    : _list(context, widget.targets(data)),
              ),
            ],
          ),
        ),
      ),
    );
  }

  Widget _list(BuildContext context, List<MoveTarget> targets) {
    final t = context.t;
    String name(MoveTarget target) => switch (target) {
      TopLevel() => t.tasks.noParent,
      Under(:final task, :final path) => path.isEmpty ? task.title : '${task.title} · $path',
      ToProject(:final project) => projectName(
        t,
        isInbox: project.kind == ProjectKind.inbox,
        name: project.name,
      ),
    };
    final query = _query.text.trim();
    final shown = [
      ...matchingByName(targets.whereType<TopLevel>(), query, name),
      ...matchingByName(targets.whereType<Under>(), query, name),
      ...matchingByName(targets.whereType<ToProject>(), query, name),
    ];
    if (shown.isEmpty) {
      return Padding(
        padding: const EdgeInsets.all(24),
        // Without a filter, the destinations went away while the sheet was open.
        child: Text(
          query.isEmpty ? widget.empty ?? t.tasks.nowhereToMove : t.views.search.noMatches,
        ),
      );
    }
    return ListView.builder(
      shrinkWrap: true,
      itemCount: shown.length,
      itemBuilder: (context, index) {
        final target = shown[index];
        final (Key key, IconData icon, String title, String path) = switch (target) {
          TopLevel() => (const Key('move-top-level'), Icons.vertical_align_top, name(target), ''),
          Under(:final task, :final path) => (
            Key('move-task-${task.id.value}'),
            Icons.subdirectory_arrow_right,
            task.title,
            path,
          ),
          ToProject(:final project) => (
            Key('move-project-${project.id.value}'),
            Icons.folder_outlined,
            name(target),
            '',
          ),
        };
        return ListTile(
          key: key,
          leading: Icon(icon),
          title: Text(title),
          subtitle: path.isEmpty ? null : Text(path),
          onTap: () => Navigator.of(context).pop(target),
        );
      },
    );
  }
}
