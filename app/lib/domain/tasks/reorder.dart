import 'package:nudo/domain/task_tree.dart';
import 'package:nudo_api/nudo_api.dart';

/// What moving the row at [from] to [to] asks of the server, both being places in [rows] as
/// painted: a place right after or right before one of its siblings, or `null` when the move
/// changes no order among them. The neighbour is the sibling next to where the row lands, on
/// the side it comes from, so the siblings that [rows] does not show stay where they were.
/// Rows of another parent are not siblings. [reversed] says that the rows are painted against
/// the server's order, as No date is.
ReorderRequest? reorderRequest(List<TaskRow> rows, int from, int to, {bool reversed = false}) {
  final moved = rows[from].task;
  final down = to > from;
  final passed = down ? rows.sublist(from + 1, to + 1).reversed : rows.sublist(to, from);
  for (final row in passed) {
    if (row.task.parentId != moved.parentId) continue;
    return down == reversed
        ? ReorderRequest(before: row.task.id)
        : ReorderRequest(after: row.task.id);
  }
  return null;
}

/// [rows] with the one at [from] moved to [to].
List<TaskRow> movedRows(List<TaskRow> rows, int from, int to) {
  final moved = [...rows];
  moved.insert(to, moved.removeAt(from));
  return moved;
}
