import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_riverpod/misc.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/last_view.dart';
import 'package:nudo/domain/pairing.dart';
import 'package:nudo/domain/providers/app_startup_provider.dart';
import 'package:nudo/domain/providers/tasks_snapshot.dart';
import 'package:nudo/domain/tasks/older_completed_provider.dart';
import 'package:nudo/domain/tasks/labels_provider.dart';
import 'package:nudo/domain/tasks/move_targets.dart';
import 'package:nudo/domain/tasks/pending_writes_provider.dart';
import 'package:nudo/domain/tasks/selection.dart';
import 'package:nudo/domain/tasks/selection_provider.dart';
import 'package:nudo/domain/tasks/stage.dart';
import 'package:nudo/domain/tasks/task_writer.dart';
import 'package:nudo/domain/tasks/undo.dart';
import 'package:nudo/domain/tasks_data.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/tasks/labels/label_sheet.dart';
import 'package:nudo/presentation/features/tasks/move/move_sheet.dart';
import 'package:nudo/presentation/l10n/error_message.dart';
import 'package:nudo/presentation/l10n/stage_name.dart';
import 'package:nudo/presentation/widgets/undo_notice.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;

/// The actions on the tasks marked in [view], at the foot of its page. They do nothing with
/// none marked or while a write is on its way.
class SelectionBar extends ConsumerWidget {
  const SelectionBar({super.key, required this.view});

  final LastView view;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final marked = ref.watch(selectionProvider(view)) ?? const <TaskId>{};
    ref.watch(tasksSnapshotProvider);
    final writing = ref.watch(pendingWritesProvider.select((pending) => pending.isNotEmpty));
    final idle = marked.isNotEmpty && !writing;
    final targets = handOverMany(markedTasks(_known(ref.read, view), marked)).targets;
    final takesBack = targets.isNotEmpty && targets.every((target) => target.$2.stage == null);
    final t = context.t.tasks;
    return Material(
      color: Theme.of(context).colorScheme.surfaceContainer,
      child: SafeArea(
        top: false,
        child: Padding(
          padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
          child: SizedBox(
            width: double.infinity,
            // Wraps with large text, instead of overflowing.
            child: Wrap(
              alignment: WrapAlignment.spaceEvenly,
              spacing: 8,
              children: [
                TextButton.icon(
                  key: const Key('selection-move'),
                  icon: const Icon(Icons.drive_file_move_outlined),
                  label: Text(t.selection.move),
                  onPressed: idle ? () => unawaited(_Action(context, ref, view).move()) : null,
                ),
                TextButton.icon(
                  key: const Key('selection-labels'),
                  icon: const Icon(Icons.label_outline),
                  label: Text(t.labels),
                  onPressed: idle ? () => unawaited(_Action(context, ref, view).label()) : null,
                ),
                TextButton.icon(
                  key: const Key('selection-delete'),
                  icon: const Icon(Icons.delete_outline),
                  label: Text(t.delete),
                  onPressed: idle ? () => unawaited(_Action(context, ref, view).delete()) : null,
                ),
                TextButton.icon(
                  key: const Key('selection-hand-over'),
                  icon: const Icon(Icons.smart_toy_outlined),
                  label: Text(takesBack ? t.takeBack : t.handOver),
                  onPressed: idle ? () => unawaited(_Action(context, ref, view).handOver()) : null,
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}

/// The tasks a list of [view] can show: those of the snapshot and, when they are shown, the
/// older completed ones.
List<Task> _known(T Function<T>(ProviderListenable<T> provider) read, LastView view) {
  final older = olderCompletedProvider(view is ProjectView ? view.project : null);
  return [
    ...?read(tasksSnapshotProvider).value?.tasks,
    if (read(older.exists)) ...?read(older).value?.tasks,
  ];
}

/// One action on the marked tasks. It reads all it needs before writing, as the bar, the mode
/// and the page may all be gone when the server answers.
class _Action {
  _Action(this._context, WidgetRef ref, this._view)
    : t = _context.t,
      _container = ProviderScope.containerOf(_context, listen: false),
      _messenger = ScaffoldMessenger.of(_context),
      _startup = ref.read(appStartupProvider.notifier),
      _pairing = ref.read(appStartupProvider).value?.pairing,
      _writer = ref.read(taskWriterProvider.notifier),
      _selection = ref.read(selectionProvider(_view).notifier),
      _session = ref.read(selectionProvider(_view).notifier).session(),
      _marked = ref.read(selectionProvider(_view)) ?? const {},
      _data = ref.read(tasksSnapshotProvider).value,
      _tasks = _known(ref.read, _view);

  /// Only to open a sheet, before anything is written.
  final BuildContext _context;
  final LastView _view;

  /// Reads what there is once a sheet closes or between its writes, when the bar may be gone.
  final ProviderContainer _container;

  final Translations t;
  final ScaffoldMessengerState _messenger;
  final AppStartup _startup;
  final Pairing? _pairing;
  final TaskWriter _writer;
  final Selection _selection;
  final int _session;
  final Set<TaskId> _marked;
  final TasksData? _data;
  final List<Task> _tasks;

  /// Whether the server written to is no longer the one of the app: then nothing is said.
  /// Leaving the page does not count, as the result and its Undo are still of use.
  bool get _unpaired => !_startup.holds(_pairing);

  void _say(String text) => _messenger
    ..hideCurrentSnackBar()
    ..showSnackBar(SnackBar(content: Text(text)));

  Future<void> delete() async {
    final roots = [for (final task in selectionRoots(_tasks, _marked)) task.id];
    final written = await _writer.many(roots, (api, id) async {
      await api.deleteTask(id);
      return null;
    });
    final done = written.done.keys.toList();
    final gone = markedWith(_tasks, _marked, done.toSet());
    final error = written.error;
    if (error == null) {
      _selection.finish(_marked, _session);
    } else {
      _selection.unmark(gone);
    }
    if (_unpaired) return;
    final writer = _writer;
    showUndoNotice(
      _messenger,
      t,
      error == null
          ? t.tasks.selection.deleted(n: gone.length)
          : t.tasks.selection.partial(
              done: gone.length,
              total: _marked.length,
              reason: errorMessage(t, error),
            ),
      undo: done.isEmpty
          ? null
          : () => writer.undo(UndoMany([for (final id in done) UndoDeleted(id)])),
    );
  }

  /// The tasks as they are now, by id: one deleted elsewhere is not in it.
  Map<TaskId, Task> _now() => {for (final task in _known(_container.read, _view)) task.id: task};

  Future<void> move() async {
    List<MoveTarget> targets(TasksData data) {
      final now = _now().values.toList();
      // What hangs from them, also through an older completed task that the reload lacks.
      final below = markedWith(now, {for (final task in now) task.id}, _marked);
      return commonMoveTargets(data, selectionRoots(now, _marked), below: below);
    }

    final nowhere = t.tasks.selection.nowhereToMove;
    if (_data case final data? when targets(data).isEmpty) {
      _say(nowhere);
      return;
    }
    final target = await showMoveSheet(_context, targets: targets, empty: nowhere);
    if (target == null) return;
    final before = {
      for (final task in selectionRoots(_now().values, _marked))
        if (!isAt(task, target)) task.id: task,
    };
    if (before.isEmpty) return;
    final written = await _writer.editMany({for (final id in before.keys) id: target.patch});
    final done = written.done.keys.toSet();
    final gone = markedWith(_tasks, _marked, done);
    final error = written.error;
    if (error == null) {
      _selection.finish(_marked, _session);
    } else {
      _selection.unmark(gone);
    }
    if (_unpaired) return;
    final field = target is ToProject ? UndoField.project : UndoField.parent;
    final undos = [
      for (final MapEntry(key: id, value: after) in written.done.entries)
        ?undoBetween(field, before[id]!, after!),
    ];
    final writer = _writer;
    showUndoNotice(
      _messenger,
      t,
      error == null
          ? t.tasks.selection.moved(n: gone.length)
          : t.tasks.selection.partial(
              done: gone.length,
              total: markedWith(_tasks, _marked, before.keys.toSet()).length,
              reason: errorMessage(t, error),
            ),
      undo: undos.isEmpty ? null : () => writer.undo(UndoMany(undos)),
    );
  }

  Future<void> label() async {
    final marked = markedTasks(_tasks, _marked);
    final projects = {for (final task in marked) task.projectId};
    if (projects.length != 1) {
      _say(t.tasks.selection.labelsOfOneProject);
      return;
    }
    bool has(Task task, String name) =>
        task.labels.any((label) => asciiLower(label.name) == asciiLower(name));
    final names = {
      for (final task in marked)
        for (final label in task.labels) label.name,
    };
    final onAll = {
      for (final name in names)
        if (marked.every((task) => has(task, name))) name,
    };

    // Per task written, the server's last answer and the labels asked for.
    final saved = <TaskId, Task>{};
    final asked = <TaskId, Set<String>>{};
    // The labels whose last change did not reach every task.
    final failed = <String, PartlyLabeled>{};
    // The sheet can be closed while a write is on its way.
    var writing = Future<void>.value();

    Future<void> change(String name, bool checked) async {
      final now = _now();
      final patches = <TaskId, TaskPatch>{};
      for (final original in marked) {
        var task = now[original.id];
        if (task == null) continue;
        // The reload after our own write may have failed.
        final answer = saved[original.id];
        if (answer != null && answer.updatedAt.isAfter(task.updatedAt)) task = answer;
        if (has(task, name) == checked) continue;
        patches[task.id] = checked ? TaskPatch(addLabels: [name]) : TaskPatch(removeLabels: [name]);
      }
      failed.remove(name);
      if (patches.isEmpty) return;
      final written = await _writer.editMany(patches);
      for (final MapEntry(key: id, value: task) in written.done.entries) {
        saved[id] = task!;
        (asked[id] ??= {}).add(name);
      }
      if (written.error case final error?) {
        throw failed[name] = PartlyLabeled(written.done.length, patches.length, error);
      }
    }

    await showLabelSheet(
      _context,
      project: projects.single,
      selected: onAll,
      partial: names.difference(onAll),
      onChange: (name, checked) {
        final write = change(name, checked);
        writing = write.onError((_, _) {});
        return write;
      },
    );
    await writing;
    final undos = [
      for (final task in marked)
        if (saved[task.id] case final after?) ?undoLabels(task, after, asked[task.id]!),
    ];
    final failure = failed.values.lastOrNull;
    if (failure == null) {
      // Nothing changed, or all is back to how it was: the mode goes on.
      if (undos.isEmpty) return;
      _selection.finish(_marked, _session);
    }
    if (_unpaired) return;
    final writer = _writer;
    showUndoNotice(
      _messenger,
      t,
      failure == null
          ? t.tasks.labelsChanged
          : t.tasks.selection.partial(
              done: failure.done,
              total: failure.total,
              reason: errorMessage(t, failure.error),
            ),
      undo: undos.isEmpty ? null : () => writer.undo(UndoMany(undos)),
    );
  }

  Future<void> handOver() async {
    final (:targets, :skipped, :blocked) = handOverMany(markedTasks(_tasks, _marked));
    if (targets.isEmpty) {
      if (blocked case (final task, final why)) _say(_reason(task, why));
      return;
    }
    final stages = {for (final (task, to) in targets) task.id: to.stage};
    final written = await _writer.many(
      stages.keys.toList(),
      (api, id) => api.editTask(
        id.value,
        TaskPatch(
          stage: switch (stages[id]) {
            null => const Patch.clear(),
            final stage => Patch.set(stage),
          },
        ),
      ),
    );
    final done = written.done.keys.toSet();
    final error = written.error;
    if (error == null) {
      _selection.finish(_marked, _session);
    } else {
      _selection.unmark(done);
    }
    if (_unpaired) return;
    if (error != null) {
      _say(
        t.tasks.selection.partial(
          done: done.length,
          total: targets.length,
          reason: errorMessage(t, error),
        ),
      );
      return;
    }
    final notices = t.tasks.selection;
    final cleared = stages.values.where((stage) => stage == null).length;
    final held = stages.values.where((stage) => stage == StageId.needsInput).length;
    final opened = stages.length - cleared - held;
    _say(
      [
        if (opened > 0) notices.opened(n: opened),
        if (held > 0) notices.held(n: held),
        if (cleared > 0) notices.cleared(n: cleared),
        if (skipped > 0) notices.skipped(n: skipped),
      ].join(' · '),
    );
  }

  /// Why [task] cannot be toggled.
  String _reason(Task task, Handover why) {
    final notices = t.tasks.handover;
    if (why case HandoverInStage(:final stage)) {
      final def = stageDefOf(_data?.project(task.projectId), stage);
      return notices.inStage(stage: stageName(t, stage, def));
    }
    return notices.completed;
  }
}
