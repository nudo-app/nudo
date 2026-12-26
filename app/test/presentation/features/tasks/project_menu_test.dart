import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo/domain/last_view.dart';
import 'package:nudo/presentation/features/search/search_button.dart';
import 'package:nudo/presentation/features/tasks/project_page.dart';
import 'package:nudo/presentation/features/tasks/today_page.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;
import 'package:patrol_finders/patrol_finders.dart';

import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';

final _menu = find.byKey(const Key('project-menu'));
final _labels = find.byKey(const ValueKey('project-labels'));
final _rename = find.byKey(const ValueKey('project-rename'));
final _delete = find.byKey(const ValueKey('project-delete'));
final _confirm = find.byKey(const Key('confirm'));
final _name = find.byKey(const Key('project-name'));
const _project = ProjectId('p1');

/// A paired app opened on [open], with the project `p1` as [role] and [shared] say. The
/// server counts [openTasks] and [completedTasks] in it, and forgets it once deleted.
Future<AppHarness> _pumpProject(
  PatrolTester $, {
  Role role = Role.owner,
  bool shared = false,
  int openTasks = 0,
  int completedTasks = 0,
  ProjectId open = _project,
}) async {
  final harness = AppHarness(lastView: ProjectView(open));
  var projects = [
    aProject('inbox', kind: ProjectKind.inbox),
    aProject('p1', name: 'Home', role: role, shared: shared),
  ];
  registerFallbackValue(const ProjectId('p'));
  when(() => harness.api.projects(any())).thenAnswer((_) async => projects);
  when(() => harness.api.countTasks(any())).thenAnswer((invocation) async {
    final filter = invocation.positionalArguments.single as TaskFilter;
    expect(filter.projectId, _project);
    final total = switch (filter.status) {
      StatusFilter.open => openTasks,
      StatusFilter.completed => completedTasks,
      _ => fail('Unexpected status ${filter.status}'),
    };
    return TaskCount(total: total, byProject: const {});
  });
  when(() => harness.api.renameProject(any(), any())).thenAnswer((invocation) async {
    final name = invocation.positionalArguments[1] as String;
    projects = [projects.first, aProject('p1', name: name, role: role)];
    return Project(
      id: _project,
      key: 'p1',
      name: name,
      kind: ProjectKind.dir,
      createdAt: testNow,
      updatedAt: testNow,
    );
  });
  when(() => harness.api.deleteProject(any())).thenAnswer((_) async {
    projects = [projects.first];
  });
  await harness.pump($);
  expect($(ProjectPage), findsOneWidget);
  return harness;
}

Future<void> _choose(PatrolTester $, Finder action) async {
  await $(_menu).tap();
  await $(action).tap();
}

void main() {
  patrolWidgetTest('the owner gets labels, rename and delete in the menu', ($) async {
    await _pumpProject($);
    // Next to the search of the project.
    expect($(SearchButton), findsOneWidget);
    expect(_menu, findsOneWidget);

    await $(_menu).tap();
    expect(_labels, findsOneWidget);
    expect(_rename, findsOneWidget);
    expect(_delete, findsOneWidget);
  });

  patrolWidgetTest('a member only gets the labels in the menu', ($) async {
    await _pumpProject($, role: Role.editor, shared: true);

    await $(_menu).tap();
    expect(_labels, findsOneWidget);
    expect(_rename, findsNothing);
    expect(_delete, findsNothing);
  });

  patrolWidgetTest('the inbox only gets the labels in the menu', ($) async {
    await _pumpProject($, open: const ProjectId('inbox'));

    await $(_menu).tap();
    expect(_labels, findsOneWidget);
    expect(_rename, findsNothing);
    expect(_delete, findsNothing);
  });

  patrolWidgetTest('renaming writes the trimmed name and shows it', ($) async {
    final harness = await _pumpProject($);

    await _choose($, _rename);
    expect($.tester.widget<TextField>(_name).controller!.text, 'Home');
    await $(_name).enterText('  House  ');
    await $(_confirm).tap();

    verify(() => harness.api.renameProject(_project, 'House')).called(1);
    expect($('House'), findsOneWidget);
  });

  patrolWidgetTest('a name that is empty, too long or the same is not written', ($) async {
    final harness = await _pumpProject($);

    await _choose($, _rename);
    await $(_name).enterText('   ');
    expect($.tester.widget<FilledButton>(_confirm).onPressed, isNull);
    // One code point over the limit, in fewer characters than it.
    await $(_name).enterText('e\u0301' * 100);
    expect($.tester.widget<FilledButton>(_confirm).onPressed, isNull);
    await $(_name).enterText(' Home ');
    await $(_confirm).tap();

    expect(_name, findsNothing);
    verifyNever(() => harness.api.renameProject(any(), any()));
  });

  patrolWidgetTest('a rename the server refuses says why', ($) async {
    final harness = await _pumpProject($);
    when(() => harness.api.renameProject(any(), any()))
        .thenThrow(apiFailure(NudoApiExceptionKind.unreachable));

    await _choose($, _rename);
    await $(_name).enterText('House');
    await $(_confirm).tap();

    expect($(SnackBar), findsOneWidget);
    expect($('Home'), findsOneWidget);
  });

  patrolWidgetTest('deleting asks also without tasks, and can be cancelled', ($) async {
    final harness = await _pumpProject($);

    await _choose($, _delete);
    expect($('Delete Home?'), findsOneWidget);
    expect(
      $(
        'The project, 0 open tasks and 0 completed tasks will be deleted for good. '
        'This cannot be undone.',
      ),
      findsOneWidget,
    );
    await $('Cancel').tap();

    verifyNever(() => harness.api.deleteProject(any()));
    expect($(ProjectPage), findsOneWidget);
  });

  patrolWidgetTest('deleting counts what goes, warns when shared and leads to Today', ($) async {
    final harness = await _pumpProject($, shared: true, openTasks: 1, completedTasks: 7);

    await _choose($, _delete);
    expect(
      $(
        'The project, 1 open task and 7 completed tasks will be deleted for good. '
        'This cannot be undone.\n\nIt is shared: everybody will lose it.',
      ),
      findsOneWidget,
    );
    verifyNever(() => harness.api.deleteProject(any()));
    await $(_confirm).tap();

    verify(() => harness.api.deleteProject(_project)).called(1);
    expect($(TodayPage), findsOneWidget);
    expect($(ProjectPage), findsNothing);
    expect(harness.storage.view, isNot(const ProjectView(_project)));
  });

  patrolWidgetTest('nothing is deleted if the tasks cannot be counted', ($) async {
    final harness = await _pumpProject($);
    when(() => harness.api.countTasks(any()))
        .thenThrow(apiFailure(NudoApiExceptionKind.unreachable));

    await _choose($, _delete);

    expect($(AlertDialog), findsNothing);
    expect($(SnackBar), findsOneWidget);
    verifyNever(() => harness.api.deleteProject(any()));
  });

  for (final confirm in [true, false]) {
    final answer = confirm ? 'confirming' : 'cancelling';
    patrolWidgetTest('a project deleted elsewhere while asked about, $answer', ($) async {
      final harness = await _pumpProject($);
      await _choose($, _delete);
      expect($(AlertDialog), findsOneWidget);

      when(() => harness.api.projects(any()))
          .thenAnswer((_) async => [aProject('inbox', kind: ProjectKind.inbox)]);
      when(() => harness.api.deleteProject(any()))
          .thenThrow(apiFailure(NudoApiExceptionKind.badResponse));
      harness.events.add(const LiveChanged());
      await $.pumpAndSettle();
      // The question stays; the page leaves once it is answered.
      expect($(AlertDialog), findsOneWidget);
      await (confirm ? $(_confirm) : $('Cancel')).tap();
      await $.pumpAndSettle();

      expect($(AlertDialog), findsNothing);
      expect($(TodayPage), findsOneWidget);
      expect($(ProjectPage), findsNothing);
      expect(harness.storage.view, isNot(const ProjectView(_project)));
    });
  }
}
