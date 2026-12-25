import 'package:nudo_api/nudo_api.dart';

/// The tasks a search found: the [open] ones in the server order (by relevance), then the
/// [completed] ones, the last completed first. A task that is among [loaded] is taken from
/// there, which is as new as the last reload.
({List<Task> open, List<Task> completed}) searchResults(
  List<SearchHit> hits,
  Iterable<Task> loaded,
) {
  final byId = {for (final task in loaded) task.id: task};
  final tasks = [for (final hit in hits) byId[hit.id] ?? _taskOf(hit)];
  return (
    open: [
      for (final task in tasks)
        if (task.completedAt == null) task,
    ],
    completed: [
      for (final task in tasks)
        if (task.completedAt != null) task,
    ]..sort((a, b) => b.completedAt!.compareTo(a.completedAt!)),
  );
}

/// The task of a hit, which has all of its fields and a snippet.
Task _taskOf(SearchHit hit) => Task(
  id: hit.id,
  shortId: hit.shortId,
  projectId: hit.projectId,
  title: hit.title,
  notesMd: hit.notesMd,
  notesHash: hit.notesHash,
  position: hit.position,
  createdAt: hit.createdAt,
  updatedAt: hit.updatedAt,
  labels: hit.labels,
  comments: hit.comments,
  links: hit.links,
  dependsOn: hit.dependsOn,
  blocks: hit.blocks,
  blocked: hit.blocked,
  completedAt: hit.completedAt,
  completedBy: hit.completedBy,
  completedFrom: hit.completedFrom,
  createdBy: hit.createdBy,
  deletedAt: hit.deletedAt,
  dueDate: hit.dueDate,
  dueTime: hit.dueTime,
  parentId: hit.parentId,
  stage: hit.stage,
  stageEnteredAt: hit.stageEnteredAt,
);
