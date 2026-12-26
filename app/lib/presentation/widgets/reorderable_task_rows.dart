import 'dart:async';

import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/task_tree.dart';
import 'package:nudo/domain/tasks/reorder.dart';
import 'package:nudo/domain/tasks/task_writer.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/l10n/error_message.dart';
import 'package:nudo/presentation/widgets/undo_notice.dart';
import 'package:nudo_api/nudo_api.dart';

/// Wraps the part of a row that starts its drag with a long press.
typedef DragHandle = Widget Function(Widget child);

/// A sliver of sibling tasks that are reordered by a long press and a drag. The new order
/// shows on dropping, before the server answers (ADR 0026), and stays until the save and its
/// reload end; if the save fails, the rows go back and a notice says why.
class ReorderableTaskRows extends ConsumerStatefulWidget {
  const ReorderableTaskRows({
    super.key,
    required this.rows,
    this.reversed = false,
    required this.saving,
    this.canDrag,
    this.reload,
    required this.itemBuilder,
  });

  final List<TaskRow> rows;

  /// Whether [rows] go against the server's order.
  final bool reversed;

  /// Whether a move is being saved, which stops every other drag. The lists of a page share
  /// it.
  final ValueNotifier<bool> saving;

  /// Which rows can be moved; all of them when `null`.
  final bool Function(TaskRow row)? canDrag;

  /// Reads [rows] again, when the reload of the tasks does not bring them.
  final Future<void> Function()? reload;

  /// A row; [dragHandle] is `null` when it cannot be dragged.
  final Widget Function(TaskRow row, DragHandle? dragHandle) itemBuilder;

  @override
  ConsumerState<ReorderableTaskRows> createState() => _ReorderableTaskRowsState();
}

class _ReorderableTaskRowsState extends ConsumerState<ReorderableTaskRows> {
  /// The rows as they were when the drag started, then as it left them: shown instead of the
  /// widget's ones, so that a reload does not move them under the finger. Held while a drag or
  /// a save of this list is on, and let go only by [_release].
  List<TaskRow>? _held;

  /// Where the row being dragged started; `null` with no drag on.
  int? _from;

  /// Where the row being dragged was dropped; `null` until it is.
  int? _to;

  bool _sending = false;

  bool _canDrag(TaskRow row) => widget.canDrag?.call(row) ?? true;

  void _start(int index) {
    unawaited(HapticFeedback.mediumImpact());
    _from = index;
    _to = null;
    setState(() => _held ??= widget.rows);
  }

  /// [gap] is where the row was dropped, counted with the row still in its place.
  void _drop(int gap) {
    final from = _from;
    if (from == null) return;
    final to = gap > from ? gap - 1 : gap;
    _to = to;
    // Nothing else is called for a row that lands where it was.
    if (to == from) unawaited(_move(from, to));
  }

  /// The list dropped the drag without any call: its pointer was cancelled, or another touch
  /// landed on one of its rows. A row that was already dropped still moves.
  void _cancelled() {
    if (_from case final from?) unawaited(_move(from, _to ?? from));
  }

  /// The end of every drag, and what the accessibility actions to move call with none.
  Future<void> _move(int from, int to) async {
    _from = null;
    _to = null;
    final saving = widget.saving;
    final rows = _held ?? widget.rows;
    final request = !saving.value && _canDrag(rows[from])
        ? reorderRequest(rows, from, to, reversed: widget.reversed)
        : null;
    if (request == null) return _release();
    final writer = ref.read(taskWriterProvider.notifier);
    final messenger = ScaffoldMessenger.of(context);
    final t = context.t;
    final reload = widget.reload;
    final id = rows[from].task.id;
    _sending = true;
    setState(() => _held = movedRows(rows, from, to));
    saving.value = true;
    try {
      await _save(writer, id, request, reload);
    } on Object catch (error) {
      showUndoNotice(messenger, t, errorMessage(t, error));
    }
    // Also with this list gone: the page and its other lists may still be there.
    saving.value = false;
    _sending = false;
    if (mounted) _release();
  }

  void _release() {
    if (_from == null && !_sending && _held != null) setState(() => _held = null);
  }

  Future<void> _save(
    TaskWriter writer,
    TaskId id,
    ReorderRequest request,
    Future<void> Function()? reload,
  ) async {
    await writer.reorder(id, request);
    try {
      if (mounted) await reload?.call();
    } on Object {
      // The move is saved: what could not be read again is for its own section to say.
    }
  }

  @override
  Widget build(BuildContext context) {
    final rows = _held ?? widget.rows;
    return SliverReorderableList(
      itemCount: rows.length,
      onReorderStart: _start,
      onReorderEnd: _drop,
      onReorderItem: (from, to) => unawaited(_move(from, to)),
      proxyDecorator: (child, index, animation) => Material(
        color: Theme.of(context).colorScheme.surfaceContainerHigh,
        elevation: 6,
        borderRadius: BorderRadius.circular(12),
        child: child,
      ),
      itemBuilder: (context, index) {
        final row = rows[index];
        return KeyedSubtree(
          key: ValueKey(row.task.id.value),
          child: ValueListenableBuilder(
            valueListenable: widget.saving,
            builder: (context, saving, _) => widget.itemBuilder(
              row,
              _canDrag(row)
                  ? (child) => Listener(
                      // After the list has seen the touch, which is inside this one.
                      onPointerDown: saving ? null : (_) => _cancelled(),
                      onPointerCancel: (_) => _cancelled(),
                      child: ReorderableDelayedDragStartListener(
                        index: index,
                        enabled: !saving,
                        child: child,
                      ),
                    )
                  : null,
            ),
          ),
        );
      },
    );
  }
}
