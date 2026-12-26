import 'package:material_ui/material_ui.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo_api/nudo_api.dart';

/// What the rows under it need of the selection mode. With no scope above, or with [marked]
/// null, they are not in it.
class SelectionScope extends InheritedWidget {
  const SelectionScope({
    super.key,
    required this.marked,
    required this.onToggle,
    required this.onRetain,
    required super.child,
  });

  /// The tasks marked, or `null` outside the mode.
  final Set<TaskId>? marked;

  /// Marks or unmarks a task.
  final ValueChanged<TaskId> onToggle;

  /// Unmarks what is not among the tasks a list has.
  final ValueChanged<Set<TaskId>> onRetain;

  static SelectionScope? maybeOf(BuildContext context) =>
      context.dependOnInheritedWidgetOfExactType<SelectionScope>();

  @override
  bool updateShouldNotify(SelectionScope oldWidget) => oldWidget.marked != marked;
}

/// What a row draws instead of its checkbox in the selection mode: a square, so that it is
/// not taken for one that completes the task.
class SelectionMark extends StatelessWidget {
  const SelectionMark({super.key, required this.selected, required this.onTap, required this.size});

  final bool selected;
  final VoidCallback onTap;
  final double size;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    return Semantics(
      checked: selected,
      label: context.t.tasks.selection.select,
      child: InkResponse(
        onTap: onTap,
        radius: size,
        child: Container(
          width: size,
          height: size,
          decoration: BoxDecoration(
            borderRadius: BorderRadius.circular(size / 5),
            color: selected ? scheme.primary : null,
            border: Border.all(color: selected ? scheme.primary : scheme.outline, width: 2),
          ),
          child: selected ? Icon(Icons.check, size: size * 0.7, color: scheme.onPrimary) : null,
        ),
      ),
    );
  }
}
