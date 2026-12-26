import 'package:flutter/foundation.dart';
import 'package:nudo/domain/providers/nudo_client_provider.dart';
import 'package:nudo/domain/providers/run_answer.dart';
import 'package:nudo/domain/providers/tasks_snapshot.dart';
import 'package:nudo/domain/providers/today_provider.dart';
import 'package:nudo_api/nudo_api.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';
import 'package:uuid/uuid.dart';

part 'project_writer.g.dart';

/// The open and completed tasks of a project.
typedef ProjectTaskCounts = ({int open, int completed});

/// The writes on a project. A failure is thrown for the page to word.
@Riverpod(keepAlive: true)
class ProjectWriter extends _$ProjectWriter {
  @override
  void build() {}

  /// Throws unless the server can create a list: an older one has no route for it.
  Future<void> checkCanCreate() => answerWhileMounted(
    ref,
    () => ref.read(nudoClientProvider).requireApiVersion(apiVersionCreateProject),
  );

  /// The id of a list to be created, a UUID v7 as the server asks.
  ProjectId newId() => ProjectId(const Uuid().v7());

  /// Creates a list, a project without keys, called [name]. Sent again with the same [id]
  /// it creates nothing more, so a send that got no answer can be repeated. The id of a
  /// project that was deleted is not found.
  Future<void> create(ProjectId id, String name) => answerWhileMounted(ref, () async {
    await ref
        .read(tasksSnapshotProvider.notifier)
        .noteIfUnknown(() => ref.read(nudoClientProvider).api.createProject(id, name));
    await reload();
  });

  Future<void> rename(ProjectId project, String name) => answerWhileMounted(ref, () async {
    await ref
        .read(tasksSnapshotProvider.notifier)
        .noteIfUnknown(() => ref.read(nudoClientProvider).api.renameProject(project, name));
    await reload();
  });

  /// What deleting [project] takes with it, counted by the server: the snapshot only has
  /// the recently completed tasks.
  Future<ProjectTaskCounts> counts(ProjectId project) => answerWhileMounted(ref, () async {
    final api = ref.read(nudoClientProvider).api;
    Future<int> count(StatusFilter status) async =>
        (await api.countTasks(TaskFilter(projectId: project, status: status))).total;
    return (open: await count(StatusFilter.open), completed: await count(StatusFilter.completed));
  });

  /// Deletes [project] and its tasks for good.
  Future<void> delete(ProjectId project) => answerWhileMounted(ref, () async {
    await ref
        .read(tasksSnapshotProvider.notifier)
        .noteIfUnknown(() => ref.read(nudoClientProvider).api.deleteProject(project));
    await reload();
  });

  /// The stages the server has now, which the snapshot may be behind; null when the
  /// project is gone.
  Future<List<StageDef>?> stages(ProjectId project) => answerWhileMounted(ref, () async {
    final query = ProjectsQuery(today: ref.read(todayProvider));
    final projects = await ref.read(nudoClientProvider).api.projects(query);
    return projects.where((other) => other.id == project).firstOrNull?.stages;
  });

  /// Replaces the stages of [project]. It reloads after a failure too: what the list was
  /// computed from may be out of date.
  Future<void> setStages(ProjectId project, SetStages stages) => answerWhileMounted(ref, () async {
    try {
      await ref
          .read(tasksSnapshotProvider.notifier)
          .noteIfUnknown(() => ref.read(nudoClientProvider).api.setStages(project, stages));
    } finally {
      await reload();
    }
  });

  /// The server announces the change, but waiting for it would show the old data meanwhile.
  Future<void> reload() => ref.read(tasksSnapshotProvider.notifier).reloadTasks();
}

/// How an edit of the stages ended.
enum StageEdit {
  /// Sent, or it left the stages as the server has them.
  done,

  /// Another edit is on.
  busy,

  /// The stages had changed and it no longer applies: nothing was sent.
  outdated,
}

/// The edits of the stages of a project, one at a time: each sends the list whole, so it
/// is computed from the stages the server has just before. The state is the list shown
/// while one is on, `null` when there is none.
@Riverpod(keepAlive: true)
class StageEdits extends _$StageEdits {
  @override
  List<StageDef>? build(ProjectId project) => null;

  /// Reads the stages and sends what [change] makes of them; `null` from it says that it
  /// no longer applies. [change] is also asked about the stages of the snapshot, to show
  /// the result at once. Nothing is sent if the read fails, which is thrown.
  Future<StageEdit> apply(SetStages? Function(List<StageDef> stages) change) =>
      answerWhileMounted(ref, () => _apply(change));

  Future<StageEdit> _apply(SetStages? Function(List<StageDef> stages) change) async {
    if (state != null) return StageEdit.busy;
    final shown = ref.read(tasksSnapshotProvider).value?.project(project)?.stages ?? const [];
    final writer = ref.read(projectWriterProvider.notifier);
    state = change(shown)?.stages ?? shown;
    try {
      final current = await writer.stages(project);
      final edit = current == null ? null : change(current);
      if (edit != null && (edit.moves.isNotEmpty || !listEquals(edit.stages, current))) {
        state = edit.stages;
        await writer.setStages(project, edit);
      } else {
        // The snapshot may be behind what was just read.
        await writer.reload();
      }
      return edit == null ? StageEdit.outdated : StageEdit.done;
    } finally {
      state = null;
    }
  }
}
