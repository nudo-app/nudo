import 'package:flutter/foundation.dart';
import 'package:nudo_api/nudo_api.dart';

/// A change, with what is needed to revert it: the twin of the TUI's `Undo`. Each one names a
/// single field of a task, so that reverting it leaves what others changed meanwhile.
@immutable
sealed class Undo {
  const Undo();
}

/// The task was completed or reopened; [completedAt] is its completion time before.
final class UndoDone extends Undo {
  const UndoDone(this.id, {required this.completedAt});

  final TaskId id;
  final DateTime? completedAt;
}

/// The task was deleted, with its subtasks.
final class UndoDeleted extends Undo {
  const UndoDeleted(this.id);

  final TaskId id;
}

/// The task changed project; [project] is where it was. It goes back to the end of it.
final class UndoMoved extends Undo {
  const UndoMoved(this.id, {required this.project});

  final TaskId id;
  final ProjectId project;
}

/// The task changed parent; [parent] is the one it had, null for the first level.
final class UndoReparented extends Undo {
  const UndoReparented(this.id, {required this.parent});

  final TaskId id;
  final TaskId? parent;
}

/// The due date or time changed; [date] and [time] are the ones before.
final class UndoDue extends Undo {
  const UndoDue(this.id, {required this.date, required this.time});

  final TaskId id;
  final LocalDate? date;
  final LocalTime? time;
}

/// The labels a change took off the task, to [add] back, and those it put on, to [remove],
/// by name.
final class UndoLabels extends Undo {
  const UndoLabels(this.id, {this.add = const [], this.remove = const []});

  final TaskId id;
  final List<String> add;
  final List<String> remove;
}

/// Several changes made at once, reverted together in the order they were made.
final class UndoMany extends Undo {
  const UndoMany(this.entries);

  final List<Undo> entries;
}

/// What of a task [undoBetween] can put back.
enum UndoField { completion, due, project, parent }

/// What puts [field] back from [after] to [before], or null if the change did not move it.
/// Only the field the change asked for is compared: [before] may be behind changes made
/// elsewhere, which must not be reverted.
Undo? undoBetween(UndoField field, Task before, Task after) {
  final id = before.id;
  return switch (field) {
    UndoField.completion when before.completedAt != after.completedAt => UndoDone(
      id,
      completedAt: before.completedAt,
    ),
    UndoField.due when before.dueDate != after.dueDate || before.dueTime != after.dueTime =>
      UndoDue(id, date: before.dueDate, time: before.dueTime),
    UndoField.project when before.projectId != after.projectId => UndoMoved(
      id,
      project: before.projectId,
    ),
    UndoField.parent when before.parentId != after.parentId => UndoReparented(
      id,
      parent: before.parentId,
    ),
    _ => null,
  };
}

/// What puts back the labels a change [asked] for (by name, either way, ignoring case), from
/// [after] to [before], or null if it moved none. As in [undoBetween], only those count: a
/// label changed elsewhere is not the change's to revert.
UndoLabels? undoLabels(Task before, Task after, Iterable<String> asked) {
  final names = {for (final name in asked) name.trim().toLowerCase()};
  // The labels of `from` that `to` lacks, among those asked for.
  List<String> gone(Task from, Task to) => [
    for (final label in from.labels)
      if (names.contains(label.name.toLowerCase()) && !to.labels.any((l) => l.id == label.id))
        label.name,
  ];
  final add = gone(before, after);
  final remove = gone(after, before);
  if (add.isEmpty && remove.isEmpty) return null;
  return UndoLabels(before.id, add: add, remove: remove);
}
