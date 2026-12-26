import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/last_view.dart';
import 'package:nudo/domain/pairing.dart';
import 'package:nudo/domain/providers/app_startup_provider.dart';
import 'package:nudo/domain/providers/tasks_snapshot.dart';
import 'package:nudo/domain/tasks/older_completed_provider.dart';
import 'package:nudo/domain/tasks/pending_writes_provider.dart';
import 'package:nudo/domain/tasks/selection.dart';
import 'package:nudo/domain/tasks/selection_provider.dart';
import 'package:nudo/domain/tasks/stage.dart';
import 'package:nudo/domain/tasks/task_writer.dart';
import 'package:nudo/domain/tasks/undo.dart';
import 'package:nudo/domain/tasks_data.dart';
import 'package:nudo/i18n/strings.g.dart';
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
    final targets = handOverMany(markedTasks(_known(ref, view), marked)).targets;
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
List<Task> _known(WidgetRef ref, LastView view) {
  final older = olderCompletedProvider(view is ProjectView ? view.project : null);
  return [
    ...?ref.read(tasksSnapshotProvider).value?.tasks,
    if (ref.read(older.exists)) ...?ref.read(older).value?.tasks,
  ];
}

/// One action on the marked tasks. It reads all it needs before writing, as the bar, the mode
/// and the page may all be gone when the server answers.
class _Action {
  _Action(BuildContext context, WidgetRef ref, LastView view)
    : t = context.t,
      _messenger = ScaffoldMessenger.of(context),
      _startup = ref.read(appStartupProvider.notifier),
      _pairing = ref.read(appStartupProvider).value?.pairing,
      _writer = ref.read(taskWriterProvider.notifier),
      _selection = ref.read(selectionProvider(view).notifier),
      _session = ref.read(selectionProvider(view).notifier).session(),
      _marked = ref.read(selectionProvider(view)) ?? const {},
      _data = ref.read(tasksSnapshotProvider).value,
      _tasks = _known(ref, view);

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
