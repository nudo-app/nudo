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

  /// Replaces the stages of [project]. It reloads after a failure too: what the list was
  /// computed from may be out of date.
  Future<void> setStages(ProjectId project, SetStages stages) async {
    try {
      await ref.read(nudoClientProvider).api.setStages(project, stages);
    } finally {
      await _reload();
    }
  }

  /// The server announces the change, but waiting for it would show the old data meanwhile.
  Future<void> _reload() => ref.read(tasksSnapshotProvider.notifier).reloadTasks();
}

/// The edits of the stages of a project, one at a time: each sends the list whole, so one
/// computed before the previous is back would undo it. The state is the list being sent,
/// `null` when there is none.
@Riverpod(keepAlive: true)
class StageEdits extends _$StageEdits {
  @override
  List<StageDef>? build(ProjectId project) => null;

  /// Sends what [change] makes of the stages of the latest reload; `null` from it sends
  /// nothing. False, without asking [change], while another edit or a reload is on, or
  /// after a reload that failed.
  Future<bool> apply(SetStages? Function(List<StageDef> current) change) async {
    final snapshot = ref.read(tasksSnapshotProvider);
    final current = snapshot.value?.project(project)?.stages;
    if (state != null || snapshot.isLoading || snapshot.hasError || current == null) return false;
    final edit = change(current);
    if (edit == null) return true;
    final writer = ref.read(projectWriterProvider.notifier);
    state = edit.stages;
    try {
      await writer.setStages(project, edit);
    } finally {
      state = null;
    }
    return true;
  }
}
