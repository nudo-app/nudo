import 'package:nudo/domain/providers/nudo_client_provider.dart';
import 'package:nudo/domain/providers/tasks_snapshot.dart';
import 'package:nudo_api/nudo_api.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

part 'project_writer.g.dart';

/// The open and completed tasks of a project.
typedef ProjectTaskCounts = ({int open, int completed});

/// The writes on a project. A failure is thrown for the page to word.
@Riverpod(keepAlive: true)
class ProjectWriter extends _$ProjectWriter {
  @override
  void build() {}

  Future<void> rename(ProjectId project, String name) async {
    await ref.read(nudoClientProvider).api.renameProject(project, name);
    await _reload();
  }

  /// What deleting [project] takes with it, counted by the server: the snapshot only has
  /// the recently completed tasks.
  Future<ProjectTaskCounts> counts(ProjectId project) async {
    final api = ref.read(nudoClientProvider).api;
    Future<int> count(StatusFilter status) async =>
        (await api.countTasks(TaskFilter(projectId: project, status: status))).total;
    return (open: await count(StatusFilter.open), completed: await count(StatusFilter.completed));
  }

  /// Deletes [project] and its tasks for good.
  Future<void> delete(ProjectId project) async {
    await ref.read(nudoClientProvider).api.deleteProject(project);
    await _reload();
  }

  /// The server announces the change, but waiting for it would show the old data meanwhile.
  Future<void> _reload() => ref.read(tasksSnapshotProvider.notifier).reloadTasks();
}
