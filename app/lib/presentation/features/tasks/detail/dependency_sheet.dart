import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/providers/tasks_snapshot.dart';
import 'package:nudo/domain/text_match.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/l10n/project_name.dart';
import 'package:nudo_api/nudo_api.dart';

/// Opens the sheet that picks a task for [task] to depend on, and returns it; `null` if the
/// sheet is dismissed.
Future<Task?> showDependencySheet(BuildContext context, {required Task task}) {
  return showModalBottomSheet<Task>(
    context: context,
    isScrollControlled: true,
    showDragHandle: true,
    useSafeArea: true,
    builder: (context) => DependencySheet(task: task),
  );
}

/// The loaded open tasks that [task] can be made to depend on: not itself and not one it
/// depends on already. Typing filters them by title or short id. The server refuses the ones
/// that would close a cycle.
class DependencySheet extends ConsumerStatefulWidget {
  const DependencySheet({super.key, required this.task});

  final Task task;

  @override
  ConsumerState<DependencySheet> createState() => _DependencySheetState();
}

class _DependencySheetState extends ConsumerState<DependencySheet> {
  var _query = '';

  @override
  Widget build(BuildContext context) {
    final t = context.t;
    final task = widget.task;
    final data = ref.watch(tasksSnapshotProvider).value;
    final taken = {task.id, for (final dependency in task.dependsOn) dependency.id};
    final found = matchingByName(
      (data?.tasks ?? const <Task>[]).where(
        (other) => other.completedAt == null && !taken.contains(other.id),
      ),
      _query,
      (other) => '${other.title} ${other.shortId}', // i18n-ignore: what the typing matches
    );
    String? projectOf(Task other) {
      if (other.projectId == task.projectId) return null;
      final project = data?.project(other.projectId);
      if (project == null) return null;
      return projectName(t, isInbox: project.kind == ProjectKind.inbox, name: project.name);
    }

    return Padding(
      // Above the keyboard.
      padding: EdgeInsets.only(bottom: MediaQuery.viewInsetsOf(context).bottom),
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          Padding(
            padding: const EdgeInsets.fromLTRB(20, 0, 20, 8),
            child: TextField(
              key: const Key('dependency-search'),
              autofocus: true,
              decoration: InputDecoration(hintText: t.tasks.dependencySearch),
              onChanged: (query) => setState(() => _query = query),
            ),
          ),
          Flexible(
            child: found.isEmpty
                ? Padding(
                    padding: const EdgeInsets.all(20),
                    child: Text(t.tasks.noDependencyCandidates),
                  )
                : ListView.builder(
                    shrinkWrap: true,
                    itemCount: found.length,
                    itemBuilder: (context, i) {
                      final other = found[i];
                      final project = projectOf(other);
                      return ListTile(
                        key: Key('dependency-candidate-${other.id.value}'),
                        contentPadding: const EdgeInsets.symmetric(horizontal: 20),
                        title: Text(other.title),
                        subtitle: project == null ? null : Text(project),
                        onTap: () => Navigator.of(context).pop(other),
                      );
                    },
                  ),
          ),
        ],
      ),
    );
  }
}
