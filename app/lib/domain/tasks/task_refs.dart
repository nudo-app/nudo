import 'package:flutter/foundation.dart';
import 'package:nudo_api/nudo_api.dart';

/// A word that reads as a short id: exactly six lowercase hex digits with no ASCII letter,
/// digit or `_` right before or after them, so that a UUID or a git SHA is not one.
final _shortId = RegExp(r'(?<![A-Za-z0-9_])[0-9a-f]{6}(?![A-Za-z0-9_])');

/// The short ids of a text that name a task, each with that task. Equal when they name the
/// same tasks, so that a text is only parsed again when its links change.
@immutable
class TaskRefs {
  const TaskRefs([this.ids = const {}]);

  final Map<String, TaskId> ids;

  @override
  bool operator ==(Object other) => other is TaskRefs && mapEquals(other.ids, ids);

  @override
  int get hashCode =>
      Object.hashAllUnordered(ids.entries.map((entry) => Object.hash(entry.key, entry.value)));
}

/// The words of [text] that read as a short id.
Set<String> shortIdsIn(String text) => {for (final match in _shortId.allMatches(text)) match[0]!};

/// The short ids in [text] that name one of [tasks] other than [self]. One that names no
/// task, more than one, or [self] is left out, as in the TUI.
TaskRefs taskRefs(String text, Iterable<Task> tasks, TaskId self) {
  final words = shortIdsIn(text);
  if (words.isEmpty) return const TaskRefs();
  // Null once a second task has the same short id.
  final found = <String, TaskId?>{};
  for (final task in tasks) {
    if (!words.contains(task.shortId)) continue;
    found[task.shortId] = found.containsKey(task.shortId) ? null : task.id;
  }
  return TaskRefs({
    for (final MapEntry(:key, :value) in found.entries)
      if (value != null && value != self) key: value,
  });
}
