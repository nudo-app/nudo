import 'package:dio/dio.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo_api/nudo_api.dart';
import 'package:patrol_finders/patrol_finders.dart';

import '../../../../support/app_harness.dart';
import '../../../../support/fakes.dart';

void main() {
  final projects = [aProject('inbox', kind: ProjectKind.inbox), aProject('p2', name: 'Home')];
  final milk = aTask('t1', project: 'inbox', title: 'Buy milk', due: const LocalDate(2026, 11, 28));
  final other = aTask('t2', project: 'inbox', title: 'Errands');

  /// [under] is what the server has under the moved task.
  AppHarness setup({
    Task? moved,
    List<Task>? tasks,
    List<ProjectSummary>? withProjects,
    List<Task> under = const [],
  }) {
    registerFallbackValue(const TaskPatch());
    final task = moved ?? milk;
    final harness = AppHarness(projects: withProjects ?? projects);
    when(() => harness.api.tasks(any())).thenAnswer((call) async {
      final filter = call.positionalArguments.first as TaskFilter;
      return filter.parentId == null ? tasks ?? [task, other] : under;
    });
    when(() => harness.api.task(any())).thenAnswer((_) async => task);
    when(() => harness.api.editTask(any(), any())).thenAnswer((_) async => task);
    return harness;
  }

  Future<void> openSheet(PatrolTester $, AppHarness harness) async {
    await harness.pump($);
    await $('Buy milk').tap();
    await $.pumpAndSettle();
    await $(const Key('task-move')).tap();
    await $.pumpAndSettle();
  }

  TaskPatch sentPatch(AppHarness harness) =>
      verify(() => harness.api.editTask('t1', captureAny())).captured.single as TaskPatch;

  Future<void> pick(PatrolTester $, String key) async {
    await $(Key(key)).tap();
    await $.pumpAndSettle();
  }

  patrolWidgetTest('under another task sends only the parent, and says it', ($) async {
    final harness = setup();
    await openSheet($, harness);
    await pick($, 'move-task-t2');

    expect(sentPatch(harness), const TaskPatch(parentId: Patch.set(TaskId('t2'))));
    expect(find.text('Now a subtask of “Errands”'), findsOneWidget);
    expect(find.byKey(const Key('task-title')), findsOneWidget);
  });

  patrolWidgetTest('to another project sends only the project, and says it', ($) async {
    final harness = setup();
    await openSheet($, harness);
    await pick($, 'move-project-p2');

    expect(sentPatch(harness), const TaskPatch(projectId: ProjectId('p2')));
    expect(find.text('Moved to Home'), findsOneWidget);
  });

  patrolWidgetTest('no parent task clears the parent, and says it', ($) async {
    final subtask = milk.copyWith(parentId: const TaskId('t2'));
    final harness = setup(moved: subtask, tasks: [other, subtask]);
    await harness.pump($);
    // A subtask is drawn under its parent, so its line opens it.
    await $('Buy milk').tap();
    await $.pumpAndSettle();
    await $(const Key('task-move')).tap();
    await $.pumpAndSettle();
    await pick($, 'move-top-level');

    expect(sentPatch(harness), const TaskPatch(parentId: Patch.clear()));
    expect(find.text('Now a top-level task'), findsOneWidget);
  });

  patrolWidgetTest('a destination that is gone is said and the detail stays open', ($) async {
    final harness = setup();
    when(() => harness.api.editTask(any(), any())).thenThrow(
      NudoApiException(
        requestOptions: RequestOptions(path: '/'),
        kind: NudoApiExceptionKind.invalid,
        body: const ErrorBody(
          error: 'not found',
          code: 'not_found',
          entity: 'project',
          reference: 'p2',
        ),
      ),
    );
    await openSheet($, harness);
    await pick($, 'move-project-p2');

    expect(find.text('Project not found: p2'), findsOneWidget);
    expect(find.byKey(const Key('task-title')), findsOneWidget);
    expect(find.text('This task no longer exists'), findsNothing);
  });

  patrolWidgetTest('what is under an old completed subtask is not offered', ($) async {
    final done = aTask(
      't3',
      project: 'inbox',
      parent: 't1',
      completedAt: DateTime.utc(2026, 11, 1),
    );
    final below = aTask('t4', project: 'inbox', title: 'Deep', parent: 't3');
    // The reload has the open task but not its completed parent.
    final harness = setup(tasks: [milk, other, below], under: [done, below]);
    await openSheet($, harness);

    expect(find.byKey(const Key('move-task-t2')), findsOneWidget);
    expect(find.byKey(const Key('move-task-t4')), findsNothing);
  });

  patrolWidgetTest('with nowhere to go it only says so', ($) async {
    final harness = setup(tasks: [milk], withProjects: [projects.first]);
    await openSheet($, harness);

    expect(find.text('There is nowhere to move it to'), findsOneWidget);
    expect(find.byKey(const Key('move-search')), findsNothing);
  });
}
