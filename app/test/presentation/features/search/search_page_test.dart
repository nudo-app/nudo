import 'dart:async';

import 'package:flutter/widgets.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo/domain/last_view.dart';
import 'package:nudo/domain/providers/tasks_snapshot.dart';
import 'package:nudo/presentation/widgets/round_checkbox.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;
import 'package:patrol_finders/patrol_finders.dart';

import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';

final _field = find.byKey(const Key('search-field'));

AppHarness _harness({List<Task>? tasks, LastView? lastView}) => AppHarness(
  projects: [
    aProject('inbox', kind: ProjectKind.inbox),
    aProject('p1', name: 'Sitio web'),
    aProject('p2', name: 'Búsqueda'),
  ],
  tasks: tasks,
  lastView: lastView,
);

/// What `GET /search` answers to each query; any other query finds nothing.
void _answer(AppHarness harness, Map<String, List<Task>> results) {
  when(() => harness.api.search(any(), any())).thenAnswer((invocation) async {
    final query = invocation.positionalArguments.first as String;
    return [for (final task in results[query] ?? const <Task>[]) aHit(task)];
  });
}

/// The queries asked so far.
List<String> _asked(AppHarness harness) =>
    verify(() => harness.api.search(captureAny(), any())).captured.cast<String>();

Future<void> _open(PatrolTester $) async {
  await $(const Key('search')).tap();
}

/// Writes [text] and waits for the search to run and its answer to show.
Future<void> _search(PatrolTester $, String text) async {
  await $.tester.enterText(_field, text);
  await $.tester.pump(const Duration(milliseconds: 200));
  await $.tester.pumpAndSettle();
}

void main() {
  setUpAll(() {
    registerFallbackValue(const Completion());
    registerFallbackValue(const TaskId('x'));
  });

  for (final (name, lastView, key) in [
    ('Home', null, null),
    ('Today', const TodayView(), null),
    ('All', const AllView(), null),
    ('Project', const ProjectView(ProjectId('p1')), 'p1'),
  ]) {
    patrolWidgetTest('the magnifying glass of $name opens the search', ($) async {
      final harness = _harness(lastView: lastView);
      _answer(harness, const {});
      await harness.pump($);
      if (name == 'Home') {
        await $.tester.pageBack();
        await $.tester.pumpAndSettle();
      }

      await _open($);
      await _search($, 'web');

      final filter =
          verify(() => harness.api.search('web', captureAny())).captured.single as TaskFilter;
      expect(filter.status, StatusFilter.all);
      expect(filter.projectId?.value, key);
      expect(filter.limit, isNull);
    });
  }

  patrolWidgetTest('several keys make one request, and only spaces none', ($) async {
    final harness = _harness();
    _answer(harness, const {});
    await harness.pump($);
    await _open($);

    await $.tester.enterText(_field, '   ');
    await $.tester.pump(const Duration(seconds: 1));
    verifyNever(() => harness.api.search(any(), any()));

    for (final text in ['w', 'we', 'web ']) {
      await $.tester.enterText(_field, text);
      await $.tester.pump(const Duration(milliseconds: 100));
    }
    await $.tester.pump(const Duration(milliseconds: 100));
    await $.tester.pumpAndSettle();

    expect(_asked(harness), ['web']);
  });

  patrolWidgetTest('everywhere, projects by name go before the tasks of their project', ($) async {
    final harness = _harness();
    _answer(harness, {
      'busq': [
        aTask('done', project: 'p1', title: 'Old search', completedAt: DateTime.utc(2026, 1, 2)),
        aTask('open', project: 'p1', title: 'New search'),
      ],
    });
    await harness.pump($);
    await _open($);
    await _search($, 'busq');

    final project = $(const Key('result-project-p2'));
    expect(project.$('Búsqueda'), findsOneWidget);
    expect($(const Key('result-project-p1')), findsNothing);
    expect($(const Key('result-open')).$('Sitio web'), findsOneWidget);
    final projectY = $.tester.getTopLeft(project).dy;
    final openY = $.tester.getTopLeft($(const Key('result-open'))).dy;
    final doneY = $.tester.getTopLeft($(const Key('result-done'))).dy;
    expect(projectY < openY && openY < doneY, isTrue);

    await $(const Key('search-completed')).tap();
    expect($(const Key('result-done')), findsNothing);
    await $(const Key('search-completed')).tap();
    expect($(const Key('result-done')), findsOneWidget);
  });

  patrolWidgetTest('the inbox is found by the name it is shown with', ($) async {
    final harness = _harness();
    _answer(harness, const {});
    await harness.pump($);
    await _open($);
    await _search($, 'inb');

    await $(const Key('result-project-inbox')).tap();
    expect($(const Key('search-field')), findsNothing);
    expect($('No tasks here'), findsOneWidget);
  });

  patrolWidgetTest('from a project, only its tasks, without the name of the project', ($) async {
    final harness = _harness(lastView: const ProjectView(ProjectId('p1')));
    _answer(harness, {
      'sitio': [aTask('a', project: 'p1', title: 'Sitio map')],
    });
    await harness.pump($);
    await _open($);
    await _search($, 'sitio');

    expect($(const Key('result-a')), findsOneWidget);
    expect($(const Key('result-project-p1')), findsNothing);
    expect($(const Key('result-a')).$('Sitio web'), findsNothing);
  });

  patrolWidgetTest('a subtask found names its parent', ($) async {
    final parent = aTask('a', title: 'Web');
    final child = aTask('b', title: 'Web child', parent: 'a');
    final harness = _harness(tasks: [parent, child]);
    _answer(harness, {
      'web': [parent, child],
    });
    await harness.pump($);
    await _open($);
    await _search($, 'web');

    expect($('Subtask of Web'), findsOneWidget);
  });

  patrolWidgetTest('a parent that is found but not loaded is named too', ($) async {
    final harness = _harness();
    _answer(harness, {
      'web': [
        aTask('a', title: 'Web', completedAt: DateTime.utc(2026, 11, 2)),
        aTask('b', title: 'Web child', parent: 'a'),
      ],
    });
    await harness.pump($);
    await _open($);
    await _search($, 'web');

    expect($('Subtask of Web'), findsOneWidget);
  });

  patrolWidgetTest('a task found opens its detail', ($) async {
    final harness = _harness();
    final task = aTask('a', title: 'Found');
    _answer(harness, {
      'found': [task],
    });
    when(() => harness.api.task('a')).thenAnswer((_) async => task);
    when(() => harness.api.tasks(any())).thenAnswer((_) async => const []);
    await harness.pump($);
    await _open($);
    await _search($, 'found');

    await $(const Key('result-a')).tap();

    verify(() => harness.api.task('a')).called(1);
  });

  patrolWidgetTest('nothing found says so, and the clear button empties the field', ($) async {
    final harness = _harness();
    _answer(harness, const {});
    await harness.pump($);
    await _open($);
    expect($(const Key('search-clear')), findsNothing);

    await _search($, 'zzz');
    expect($('No matches'), findsOneWidget);

    await $(const Key('search-clear')).tap();
    expect($('No matches'), findsNothing);
    expect($.tester.widget<EditableText>(find.byType(EditableText)).controller.text, isEmpty);
  });

  patrolWidgetTest('the previous results stay while the next answer comes, and a late '
      'answer is ignored', ($) async {
    final harness = _harness();
    final slow = Completer<List<SearchHit>>();
    _answer(harness, {
      'first': [aTask('a', title: 'First')],
      'third': [aTask('c', title: 'Third')],
    });
    when(() => harness.api.search('second', any())).thenAnswer((_) => slow.future);
    await harness.pump($);
    await _open($);
    await _search($, 'first');

    await $.tester.enterText(_field, 'second');
    await $.tester.pump(const Duration(milliseconds: 200));
    await $.tester.pump();
    expect($('First'), findsOneWidget);

    await _search($, 'third');
    expect($('Third'), findsOneWidget);
    slow.complete([aHit(aTask('b', title: 'Second'))]);
    await $.tester.pumpAndSettle();

    expect($('Third'), findsOneWidget);
    expect($('Second'), findsNothing);
  });

  patrolWidgetTest('a reload of the snapshot searches again', ($) async {
    final harness = _harness();
    _answer(harness, {
      'task': [aTask('a', title: 'Before')],
    });
    await harness.pump($);
    await _open($);
    await _search($, 'task');
    expect($('Before'), findsOneWidget);

    _answer(harness, {
      'task': [aTask('a', title: 'After')],
    });
    final container = ProviderScope.containerOf($.tester.element(_field));
    await container.read(tasksSnapshotProvider.notifier).reloadTasks();
    await $.tester.pumpAndSettle();

    expect($('After'), findsOneWidget);
    expect($('Before'), findsNothing);
  });

  patrolWidgetTest('the checkbox of a task found completes it', ($) async {
    final harness = _harness(tasks: [aTask('a', title: 'Found')]);
    _answer(harness, {
      'found': [aTask('a', title: 'Found')],
    });
    when(() => harness.api.complete(any(), any())).thenAnswer((_) async {
      final done = aTask('a', title: 'Found', completedAt: DateTime.utc(2026, 11, 28, 9));
      when(() => harness.api.tasks(any())).thenAnswer((_) async => [done]);
      return done;
    });
    await harness.pump($);
    await _open($);
    await _search($, 'found');
    expect($(const Key('search-completed')), findsNothing);

    await $.tester.tap(
      find.descendant(of: find.byKey(const ValueKey('a')), matching: find.byType(RoundCheckbox)),
    );
    await $.tester.pumpAndSettle();

    verify(() => harness.api.complete(const TaskId('a'), any())).called(1);
    expect($(const Key('search-completed')), findsOneWidget);
  });

  patrolWidgetTest('a failed search shows its message and a retry', ($) async {
    final harness = _harness();
    when(() => harness.api.search(any(), any()))
        .thenAnswer((_) async => throw apiFailure(NudoApiExceptionKind.unreachable));
    await harness.pump($);
    await _open($);
    await _search($, 'x');

    expect($(find.textContaining("Can't reach the server")), findsOneWidget);

    _answer(harness, {
      'x': [aTask('a', title: 'Back')],
    });
    await $('Try again').tap();
    expect($('Back'), findsOneWidget);
  });
}
