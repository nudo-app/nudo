import 'package:dio/dio.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;
import 'package:patrol_finders/patrol_finders.dart';

import '../../../../support/app_harness.dart';
import '../../../../support/fakes.dart';

void main() {
  const add = Key('dependency-add');
  const search = Key('dependency-search');

  TaskRef refOf(Task task) => TaskRef(
    id: task.id,
    shortId: task.shortId,
    projectId: task.projectId,
    title: task.title,
    completedAt: task.completedAt,
  );

  final flight = aTask('flight', project: 'inbox', title: 'Book flight');
  final passport = aTask(
    'passport',
    project: 'work',
    title: 'Renew passport',
    completedAt: DateTime.utc(2026, 11, 2),
  );
  final hotel = aTask('hotel', project: 'inbox', title: 'Book hotel').copyWith(shortId: '9f3a');
  final cafe = aTask('cafe', project: 'work', title: 'Find a café');

  /// The open task: it depends on [on] and blocks [blocks].
  Task trip({List<Task> on = const [], List<Task> blocks = const [], bool blocked = false}) =>
      aTask(
        'trip',
        project: 'inbox',
        title: 'Plan trip',
        due: const LocalDate(2026, 11, 28),
      ).copyWith(
        dependsOn: [for (final task in on) refOf(task)],
        blocks: [for (final task in blocks) refOf(task)],
        blocked: blocked,
      );

  /// A server whose reload brings `open` and [loaded]; `passport`, completed long ago, is
  /// only served by its id.
  AppHarness setup(Task open, {List<Task> loaded = const []}) {
    registerFallbackValue(const TaskId('x'));
    registerFallbackValue(const AddDependency());
    final harness = AppHarness(
      projects: [
        aProject('inbox', kind: ProjectKind.inbox),
        aProject('work', name: 'Work'),
      ],
    );
    final api = harness.api;
    when(() => api.tasks(any())).thenAnswer((call) async {
      final filter = call.positionalArguments.single as TaskFilter;
      return filter.parentId == null ? [open, ...loaded] : [];
    });
    when(() => api.task(any())).thenAnswer((call) async {
      final id = call.positionalArguments.single as String;
      return [open, passport, ...loaded].firstWhere((task) => task.id.value == id);
    });
    when(() => api.addDependency(any(), any())).thenAnswer((_) async => open);
    when(() => api.removeDependency(any(), any())).thenAnswer((_) async {});
    return harness;
  }

  Future<void> openTrip(PatrolTester $, AppHarness harness) async {
    await harness.pump($);
    await $('Plan trip').tap();
    await $.pumpAndSettle();
  }

  Finder entry(String id) => find.byKey(Key('dependency-$id'));
  Finder remove(String id) => find.byKey(Key('dependency-remove-$id'));
  Finder candidate(String id) => find.byKey(Key('dependency-candidate-$id'));

  NudoApiException failure(String code, {String? entity}) => NudoApiException(
    requestOptions: RequestOptions(path: '/'),
    kind: NudoApiExceptionKind.invalid,
    body: ErrorBody(error: 'refused', code: code, entity: entity, reference: 'r1'),
  );

  patrolWidgetTest('lists both sides, with the project of the ones of another', ($) async {
    final harness = setup(trip(on: [flight, passport], blocks: [hotel]));
    await openTrip($, harness);

    expect($('Depends on'), findsOneWidget);
    expect($('Waiting for'), findsNothing);
    expect($('Blocks'), findsOneWidget);
    expect(entry('flight'), findsOneWidget);
    expect(entry('hotel'), findsOneWidget);
    expect(find.descendant(of: entry('passport'), matching: find.text('Work')), findsOneWidget);
    expect(find.descendant(of: entry('flight'), matching: find.byType(Text)), findsOneWidget);
  });

  patrolWidgetTest('a blocked task waits; with nothing blocked there is no Blocks', ($) async {
    final harness = setup(trip(on: [flight], blocked: true));
    await openTrip($, harness);

    expect($('Waiting for'), findsOneWidget);
    expect($('Depends on'), findsNothing);
    expect($('Blocks'), findsNothing);
    expect($(add), findsOneWidget);
  });

  patrolWidgetTest('a tap opens a dependency that is not loaded', ($) async {
    final harness = setup(trip(on: [passport]));
    await openTrip($, harness);

    await $(entry('passport')).tap();
    await $.pumpAndSettle();

    verify(() => harness.api.task('passport')).called(1);
    expect(find.widgetWithText(TextField, 'Renew passport'), findsOneWidget);
  });

  for (final (side, open, waiting, dependsOn) in [
    ('depends on', trip(on: [flight]), flight.copyWith(id: const TaskId('trip')), flight),
    ('blocks', trip(blocks: [flight]), flight, flight.copyWith(id: const TaskId('trip'))),
  ]) {
    patrolWidgetTest('removing from "$side" offers to undo it', ($) async {
      final harness = setup(open);
      await openTrip($, harness);
      clearInteractions(harness.api);

      await $(remove('flight')).tap();
      await $.pumpAndSettle();

      verify(() => harness.api.removeDependency(waiting.id, dependsOn.id)).called(1);
      expect($('Dependency removed'), findsOneWidget);
      // The write reloads, which reads the open task again.
      verify(() => harness.api.task('trip')).called(1);

      await $('Undo').tap();
      await $.pumpAndSettle();

      final undone = AddDependency(dependsOn: dependsOn.id.value);
      verify(() => harness.api.addDependency(waiting.id, undone)).called(1);
    });
  }

  patrolWidgetTest('the sheet offers the open tasks it does not depend on yet', ($) async {
    final harness = setup(trip(on: [flight]), loaded: [flight, hotel, cafe, passport]);
    await openTrip($, harness);

    await $(add).tap();
    await $.pumpAndSettle();

    expect(candidate('hotel'), findsOneWidget);
    expect(candidate('cafe'), findsOneWidget);
    expect(candidate('trip'), findsNothing);
    expect(candidate('flight'), findsNothing);
    expect(candidate('passport'), findsNothing);

    await $(search).enterText('CAFE');
    await $.pumpAndSettle();
    expect(candidate('hotel'), findsNothing);
    expect(candidate('cafe'), findsOneWidget);

    // By its short id.
    await $(search).enterText('9f3a');
    await $.pumpAndSettle();
    expect(candidate('hotel'), findsOneWidget);
    expect(candidate('cafe'), findsNothing);

    await $(candidate('hotel')).tap();
    await $.pumpAndSettle();

    verify(
      () =>
          harness.api.addDependency(const TaskId('trip'), const AddDependency(dependsOn: 'hotel')),
    ).called(1);
    expect($(search), findsNothing);
  });

  patrolWidgetTest('a cycle is explained and the page stays', ($) async {
    final harness = setup(trip(), loaded: [hotel]);
    when(() => harness.api.addDependency(any(), any())).thenThrow(failure('dependency_cycle'));
    await openTrip($, harness);

    await $(add).tap();
    await $.pumpAndSettle();
    await $(candidate('hotel')).tap();
    await $.pumpAndSettle();

    expect($('It cannot depend on that task: it would be a cycle'), findsOneWidget);
    expect($(add), findsOneWidget);
  });

  patrolWidgetTest('a not_found of a dependency warns, reloads and keeps the page', ($) async {
    final harness = setup(trip(on: [flight]));
    when(() => harness.api.removeDependency(any(), any()))
        .thenThrow(failure('not_found', entity: 'dependency'));
    await openTrip($, harness);
    clearInteractions(harness.api);

    await $(remove('flight')).tap();
    await $.pumpAndSettle();

    expect($('Dependency not found: r1'), findsOneWidget);
    expect($('Dependency removed'), findsNothing);
    expect($(add), findsOneWidget);
    verify(() => harness.api.task('trip')).called(1);
  });
}
