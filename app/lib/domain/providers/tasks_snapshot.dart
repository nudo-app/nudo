import 'dart:async' as core;

import 'package:nudo/domain/providers/app_startup_provider.dart';
import 'package:nudo/domain/providers/highlights_provider.dart';
import 'package:nudo/domain/providers/no_retry.dart';
import 'package:nudo/domain/providers/nudo_client_provider.dart';
import 'package:nudo/domain/providers/today_provider.dart';
import 'package:nudo/domain/result_unknown.dart';
import 'package:nudo/domain/tasks_data.dart';
import 'package:nudo_api/nudo_api.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

part 'tasks_snapshot.g.dart';

/// Since when the snapshot brings the completed tasks, and so before when a task is one of
/// the older ones: the start of yesterday on the device's clock [now].
DateTime completedCut(DateTime now) => DateTime(now.year, now.month, now.day - 1).toUtc();

/// The one snapshot of the server that every view reads (ADR 0026): a full reload, the same
/// as the TUI's, and no optimistic updates. Writes call [reloadTasks] after the server
/// answers, and so does the live stream when someone else changes something.
///
/// The pages that show it keep it alive. Unpairing removes them all, and with them the
/// tasks: kept alive, it would show them over the next server while that one loads.
@Riverpod(retry: noRetry)
class TasksSnapshot extends _$TasksSnapshot {
  var _started = 0;
  var _loaded = 0;
  var _needed = 0;

  /// The number of the last load started. A change announced now is sure to be shown only
  /// by a later one.
  int get startedGeneration => _started;

  /// Takes note of a change announced now, and returns the number of the first load sure to
  /// show it.
  int noteChange() => _needed = _started + 1;

  /// Whether what is shown misses something known: a change noted that no load has brought,
  /// or a load that has not come in, because it failed or is on its way.
  bool get isStale => _loaded < _needed || _loaded < _started;

  /// Runs [write], one of something the snapshot shows. Without an answer of the server it
  /// may have been applied, and nothing will say so: its event names this session, which
  /// drops it.
  Future<T> noteIfUnknown<T>(Future<T> Function() write) async {
    try {
      return await write();
    } on Object catch (error) {
      if (ref.mounted && isResultUnknown(error)) noteChange();
      rethrow;
    }
  }

  /// Gives what is shown again as new data, so that what is read beside the snapshot (a
  /// detail, a search, the statistics) is read again, as after a reload.
  void announceAgain() {
    final data = state.value;
    if (data == null || state.isLoading) return;
    state = AsyncData(TasksData(projects: data.projects, tasks: data.tasks));
  }

  @override
  Future<TasksData> build() {
    final api = ref.watch(nudoClientProvider).api;
    final today = ref.watch(todayProvider);
    final mine = ++_started;
    return _fetch(api, today).then((data) {
      // A later load may have taken its place while this one was on its way.
      if (ref.mounted && mine == _started) _markLoaded(mine);
      return data;
    });
  }

  /// Loads everything again, keeping what is shown until the answer comes. When reloads
  /// overlap only the last one counts. A failure keeps the previous data and is in the
  /// state; it does not throw.
  Future<void> reloadTasks() async {
    // A write may end after unpairing: there is nothing to load, and it did not fail.
    if (ref.read(appStartupProvider).value?.pairing == null) return;
    final mine = ++_started;
    final api = ref.read(nudoClientProvider).api;
    final today = ref.read(todayProvider);
    if (state.hasValue) state = const AsyncLoading<TasksData>();
    try {
      final data = await _fetch(api, today);
      if (ref.mounted && mine == _started) {
        state = AsyncData(data);
        _markLoaded(mine);
      }
    } on Object catch (error, stack) {
      if (ref.mounted && mine == _started) state = AsyncError<TasksData>(error, stack);
    }
  }

  void _markLoaded(int generation) {
    _loaded = generation;
    ref.read(highlightsProvider.notifier).loaded(generation);
  }

  /// What the TUI reloads: the projects with their counters, the inbox if it is missing, and
  /// the tasks, open or completed since the start of yesterday (so that what was completed at
  /// 23:59 can still be undone after midnight).
  Future<TasksData> _fetch(NudoApi api, LocalDate today) async {
    final since = completedCut(ref.read(clockProvider)());
    final (List<ProjectSummary> projects, List<Task> tasks) = await _both(
      api.projects(ProjectsQuery(today: today)),
      api.tasks(TaskFilter(status: StatusFilter.all, completedSince: since)),
    );
    if (projects.any((project) => project.kind == ProjectKind.inbox)) {
      return TasksData(projects: projects, tasks: tasks);
    }
    final inbox = await api.inbox();
    final summary = ProjectSummary(
      id: inbox.id,
      key: inbox.key,
      name: inbox.name,
      kind: inbox.kind,
      createdAt: inbox.createdAt,
      updatedAt: inbox.updatedAt,
      openTasks: 0,
    );
    return TasksData(projects: [summary, ...projects], tasks: tasks);
  }
}

/// Both answers at once. A failure is the original error, not the `ParallelWaitError` that
/// wraps it, as `errorMessage` needs to see the `NudoApiException`.
Future<(A, B)> _both<A, B>(Future<A> a, Future<B> b) async {
  try {
    return await (a, b).wait;
  } on ParallelWaitError<dynamic, dynamic> catch (failure) {
    final errors = failure.errors as (core.AsyncError?, core.AsyncError?);
    final first = errors.$1 ?? errors.$2!;
    Error.throwWithStackTrace(first.error, first.stackTrace);
  }
}
