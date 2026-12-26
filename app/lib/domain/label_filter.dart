import 'package:flutter/foundation.dart';
import 'package:nudo/domain/tasks/labels_provider.dart';
import 'package:nudo_api/nudo_api.dart';

/// A label of the filter: its name and the colour it was chosen with.
typedef FilterLabel = ({String name, String color});

/// The labels the lists are filtered by, as in the TUI: by name ignoring ASCII case, so that
/// the labels with one name in two projects are one.
@immutable
class LabelFilter {
  const LabelFilter([this.labels = const []]);

  /// In the order they were chosen.
  final List<FilterLabel> labels;

  bool get isEmpty => labels.isEmpty;

  bool contains(String name) {
    final lower = asciiLower(name);
    return labels.any((label) => asciiLower(label.name) == lower);
  }

  /// With [label] added, or taken out when it is already in it.
  LabelFilter toggled(FilterLabel label) =>
      contains(label.name) ? without(label.name) : LabelFilter([...labels, label]);

  /// Without the label called [name].
  LabelFilter without(String name) {
    final lower = asciiLower(name);
    return LabelFilter([
      for (final label in labels)
        if (asciiLower(label.name) != lower) label,
    ]);
  }

  /// With the label called [from] replaced by [to], in its place: renamed or recoloured, it
  /// keeps filtering as the same one. Another of the filter with the new name is dropped.
  LabelFilter edited(String from, FilterLabel to) {
    final old = asciiLower(from);
    if (!contains(from)) return this;
    final renamed = asciiLower(to.name);
    return LabelFilter([
      for (final label in labels)
        if (asciiLower(label.name) == old) to else if (asciiLower(label.name) != renamed) label,
    ]);
  }

  /// Whether a list shows a task: it has every label of the filter, or one above it does.
  /// The ones above are looked for in [loaded], which should be everything loaded.
  bool Function(Task task) passing(Iterable<Task> loaded) {
    if (isEmpty) return (_) => true;
    final byId = {for (final task in loaded) task.id: task};
    final wanted = [for (final label in labels) asciiLower(label.name)];
    bool matches(Task task) {
      final own = {for (final label in task.labels) asciiLower(label.name)};
      return wanted.every(own.contains);
    }

    return (task) {
      final seen = <TaskId>{};
      Task? current = task;
      while (current != null && seen.add(current.id)) {
        if (matches(current)) return true;
        current = byId[current.parentId];
      }
      return false;
    };
  }

  /// The labels to choose from: those of [tasks], one per name with the first colour seen,
  /// and those of the filter that none of them has, so that they can be unchecked. By name.
  List<FilterLabel> choices(Iterable<Task> tasks) {
    final byName = <String, FilterLabel>{};
    for (final task in tasks) {
      for (final label in task.labels) {
        byName.putIfAbsent(asciiLower(label.name), () => (name: label.name, color: label.color));
      }
    }
    for (final label in labels) {
      byName.putIfAbsent(asciiLower(label.name), () => label);
    }
    return [for (final name in byName.keys.toList()..sort()) byName[name]!];
  }
}
