import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo/app.dart';
import 'package:nudo/domain/providers/tasks_snapshot.dart';
import 'package:nudo/presentation/features/tasks/detail/comment_drafts.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;
import 'package:patrol_finders/patrol_finders.dart';

import '../../../../support/app_harness.dart';
import '../../../../support/fakes.dart';

/// A page whose task is gone closes itself and nothing else.
void main() {
  const title = Key('task-title');
  const gone = 'This task no longer exists';

  TaskRef refOf(Task task) =>
      TaskRef(id: task.id, shortId: task.shortId, projectId: task.projectId, title: task.title);

  Task open(String id, String title) => aTask(id, project: 'inbox', title: title);

  final flight = open('flight', 'Book flight');

  /// `trip` depends on `flight`, which therefore blocks it.
  final trip = open(
    'trip',
    'Plan trip',
  ).copyWith(dueDate: const LocalDate(2026, 11, 28), dependsOn: [refOf(flight)]);
  final passport = open('flight', 'Book flight').copyWith(blocks: [refOf(trip)]);

  /// A server that keeps what is in [deleted] out of its answers.
  (AppHarness, Set<String>) setup() {
    registerFallbackValue(const TaskId('x'));
    final deleted = <String>{};
    final harness = AppHarness(projects: [aProject('inbox', kind: ProjectKind.inbox)]);
    final api = harness.api;
    List<Task> alive() => [
      for (final task in [trip, passport])
        if (!deleted.contains(task.id.value)) task,
    ];
    when(() => api.tasks(any())).thenAnswer((call) async {
      final filter = call.positionalArguments.single as TaskFilter;
      return filter.parentId == null ? alive() : [];
    });
    when(() => api.task(any())).thenAnswer((call) async {
      final id = call.positionalArguments.single as String;
      return alive().firstWhere(
        (task) => task.id.value == id,
        orElse: () => throw NudoApiException(
          requestOptions: RequestOptions(path: '/'),
          kind: NudoApiExceptionKind.invalid,
          body: const ErrorBody(error: 'gone', code: 'not_found', entity: 'task'),
        ),
      );
    });
    when(() => api.deleteTask(any())).thenAnswer((call) async {
      deleted.add((call.positionalArguments.single as TaskId).value);
    });
    return (harness, deleted);
  }

  /// The title of the detail in sight.
  Finder detailOf(String text) => find.widgetWithText(TextField, text).hitTestable();

  Future<void> openTrip(PatrolTester $, AppHarness harness) async {
    await harness.pump($);
    await $('Plan trip').tap();
    await $.pumpAndSettle();
  }

  Future<void> tap(PatrolTester $, Key key) async {
    await $(key).tap();
    await $.pumpAndSettle();
  }

  ProviderContainer container(PatrolTester $) =>
      ProviderScope.containerOf($.tester.element(find.byType(NudoApp)));

  Future<void> reload(PatrolTester $) async {
    await container($).read(tasksSnapshotProvider.notifier).reloadTasks();
    await $.pumpAndSettle();
  }

  patrolWidgetTest('a covered page leaves without closing the one on top of it', ($) async {
    final (harness, deleted) = setup();
    await openTrip($, harness);
    await tap($, const Key('dependency-flight'));
    await tap($, title);

    deleted.add('trip');
    await reload($);

    expect(detailOf('Book flight'), findsOneWidget);
    expect($(gone), findsNothing);
    // What is being written on top goes on.
    expect($.tester.testTextInput.isVisible, isTrue);

    await $(BackButton).tap();
    await $.pumpAndSettle();

    expect(find.byKey(title), findsNothing);
  });

  patrolWidgetTest('deleting a task also open below keeps the page between and the Undo', (
    $,
  ) async {
    final (harness, _) = setup();
    await openTrip($, harness);
    await tap($, const Key('dependency-flight'));
    await tap($, const Key('dependency-trip'));

    await tap($, const Key('task-delete'));

    expect(detailOf('Book flight'), findsOneWidget);
    expect($(gone), findsNothing);
    expect($('Deleted'), findsOneWidget);
    expect($('Undo'), findsOneWidget);

    await $(BackButton).tap();
    await $.pumpAndSettle();

    expect(find.byKey(title), findsNothing);
  });

  patrolWidgetTest('a sheet closes with the page of the task that is gone', ($) async {
    final (harness, deleted) = setup();
    await openTrip($, harness);
    await tap($, const Key('dependency-add'));
    expect($(const Key('dependency-search')), findsOneWidget);

    deleted.add('trip');
    await reload($);

    expect($(const Key('dependency-search')), findsNothing);
    expect(find.byKey(title), findsNothing);
    expect($(gone), findsOneWidget);
  });

  patrolWidgetTest('the comment sheet closes too, and keeps what was written', ($) async {
    final (harness, deleted) = setup();
    await openTrip($, harness);
    await $(const Key('comment-add')).scrollTo().tap();
    await $.pumpAndSettle();
    await $(const Key('comment-text')).enterText('Half a thought');

    deleted.add('trip');
    await reload($);

    expect($(const Key('comment-text')), findsNothing);
    expect(find.byKey(title), findsNothing);
    expect($(gone), findsOneWidget);
    expect(container($).read(commentDraftsProvider).values.single.text, 'Half a thought');
  });

  patrolWidgetTest('the choice of the sheet is kept when the section scrolls out', ($) async {
    final (harness, _) = setup();
    registerFallbackValue(const AddDependency());
    when(() => harness.api.addDependency(any(), any())).thenAnswer((_) async => trip);
    // Nothing depends on the choice: any open task will do.
    final hotel = open('hotel', 'Book hotel');
    // Notes long enough for the section to be scrolled to.
    final long = trip.copyWith(notesMd: 'Pack\n\n' * 30);
    when(() => harness.api.tasks(any())).thenAnswer((_) async => [long, hotel]);
    when(() => harness.api.task(any())).thenAnswer((_) async => long);
    await openTrip($, harness);
    await $(const Key('dependency-add')).scrollTo().tap();
    await $.pumpAndSettle();

    // The list moves under the sheet, as when its keyboard resizes the page.
    final list = find.descendant(
      of: find.byType(CustomScrollView),
      matching: find.byType(Scrollable),
    );
    $.tester.state<ScrollableState>(list.first).position.jumpTo(0);
    await $.pumpAndSettle();
    expect(find.byKey(const Key('dependency-add'), skipOffstage: false), findsNothing);

    await tap($, const Key('dependency-candidate-hotel'));

    verify(
      () =>
          harness.api.addDependency(const TaskId('trip'), const AddDependency(dependsOn: 'hotel')),
    ).called(1);
  });
}
