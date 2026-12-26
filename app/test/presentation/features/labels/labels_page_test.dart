import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo/app.dart';
import 'package:nudo/domain/label_filter.dart';
import 'package:nudo/domain/last_view.dart';
import 'package:nudo/domain/providers/label_filter_provider.dart';
import 'package:nudo/domain/providers/tasks_snapshot.dart';
import 'package:nudo/presentation/features/labels/labels_page.dart';
import 'package:nudo/presentation/features/tasks/labels/label_chip.dart';
import 'package:nudo/presentation/features/tasks/today_page.dart';
import 'package:nudo/presentation/widgets/color_sheet.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;
import 'package:patrol_finders/patrol_finders.dart';

import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';

const _id = LabelId('l1');
const _project = ProjectId('p1');
final _row = find.byKey(const ValueKey('label-row-bug'));
final _name = find.byKey(const Key('label-name'));
final _save = find.byKey(const Key('label-save'));
final _color = find.byKey(const Key('label-color'));
final _hex = find.byKey(const Key('color-hex'));
final _use = find.byKey(const Key('color-use'));
final _delete = find.byKey(const Key('label-delete'));
final _confirm = find.byKey(const Key('confirm'));

LabelSummary _label({String name = 'bug', String color = '#d73a4a', int open = 2}) =>
    LabelSummary(id: _id, projectId: _project, name: name, color: color, openTasks: open);

/// The app on the labels page of `p1`, which has [labels] until one is written.
Future<AppHarness> _pumpLabels(
  PatrolTester $, {
  List<LabelSummary>? labels,
  int? apiVersion,
}) async {
  final harness = AppHarness(
    lastView: const ProjectView(_project),
    apiVersion: apiVersion ?? apiVersionUsers,
    projects: [
      aProject('inbox', kind: ProjectKind.inbox),
      aProject('p1', name: 'Home', role: Role.editor, shared: true),
    ],
  );
  registerFallbackValue(const ProjectId('p'));
  registerFallbackValue(const LabelId('l'));
  registerFallbackValue(const UpdateLabel());
  var current = labels ?? [_label()];
  when(() => harness.api.labels(any())).thenAnswer((_) async => current);
  when(() => harness.api.updateLabel(any(), any())).thenAnswer((invocation) async {
    final patch = invocation.positionalArguments[1] as UpdateLabel;
    final name = patch.name ?? current.single.name;
    final color = patch.color ?? current.single.color;
    current = [_label(name: name, color: color)];
    return aLabel(name, color: color);
  });
  when(() => harness.api.deleteLabel(any())).thenAnswer((_) async {
    current = const [];
  });
  await harness.pump($);
  await $(const Key('project-menu')).tap();
  await $(const ValueKey('project-labels')).tap();
  expect($(LabelsPage), findsOneWidget);
  return harness;
}

ProviderContainer _container(PatrolTester $) =>
    ProviderScope.containerOf($.tester.element(find.byType(NudoApp)));

/// Filters the lists by `bug`, as chosen before opening the page.
void _filterByBug(PatrolTester $) =>
    _container($)
        .read(labelFilterControllerProvider.notifier)
        .toggle((name: 'Bug', color: '#d73a4a'));

List<FilterLabel> _filter(PatrolTester $) =>
    _container($).read(labelFilterControllerProvider).labels;

UpdateLabel _sent(AppHarness harness) =>
    verify(() => harness.api.updateLabel(_id, captureAny())).captured.single as UpdateLabel;

void main() {
  patrolWidgetTest('each label shows its chip and its open tasks', ($) async {
    await _pumpLabels($);

    expect($(LabelChip).$('bug'), findsOneWidget);
    expect($('2 open tasks'), findsOneWidget);
  });

  patrolWidgetTest('a project without labels says so', ($) async {
    await _pumpLabels($, labels: const []);

    expect($('This project has no labels yet'), findsOneWidget);
  });

  patrolWidgetTest('an older server is told to be updated', ($) async {
    await _pumpLabels($, apiVersion: apiVersionLabelEdit - 1);

    expect($(const Key('labels-error')), findsOneWidget);
    expect($(RegExp('API level 18, the app needs 19')), findsOneWidget);
    expect(_row, findsNothing);
  });

  patrolWidgetTest('a new name is sent alone, and the filter follows it', ($) async {
    final harness = await _pumpLabels($);
    _filterByBug($);

    await $(_row).tap();
    await $(_name).enterText('  defect ');
    await $(_save).tap();

    expect(_sent(harness), const UpdateLabel(name: 'defect'));
    expect(_name, findsNothing);
    expect($('defect'), findsOneWidget);
    expect(_filter($), [(name: 'defect', color: '#d73a4a')]);
  });

  patrolWidgetTest('a new color is sent alone, and reaches the filter', ($) async {
    final harness = await _pumpLabels($);
    _filterByBug($);

    await $(_row).tap();
    await $(_color).tap();
    await $(ValueKey('color-${labelPalette[2]}')).tap();
    await $(_save).tap();

    expect(_sent(harness), UpdateLabel(color: labelPalette[2]));
    expect(_filter($), [(name: 'bug', color: labelPalette[2])]);
  });

  patrolWidgetTest('a color can be typed in hexadecimal', ($) async {
    final harness = await _pumpLabels($);

    await $(_row).tap();
    await $(_color).tap();
    await $(_hex).enterText('12ab');
    expect($.tester.widget<FilledButton>(_use).onPressed, isNull);
    await $(_hex).enterText('#12ABef');
    await $(_use).tap();
    await $(_save).tap();

    expect(_sent(harness), const UpdateLabel(color: '#12abef'));
  });

  patrolWidgetTest('a color takes one # and six hexadecimal digits, no more', ($) async {
    await _pumpLabels($);

    await $(_row).tap();
    await $(_color).tap();
    for (final typed in ['##12abef', '#12abef#', '12#abef', '#12abef0']) {
      await $(_hex).enterText(typed);
      expect($.tester.widget<FilledButton>(_use).onPressed, isNull, reason: typed);
    }
    await $(_hex).enterText('12abef');
    expect($.tester.widget<FilledButton>(_use).onPressed, isNotNull);
  });

  patrolWidgetTest('a color that is not a swatch is marked as the current one', ($) async {
    await _pumpLabels($, labels: [_label(color: '#123456')]);

    await $(_row).tap();
    await $(_color).tap();

    final dot = $(const ValueKey('color-#123456')).$(ColorDot);
    expect($.tester.widget<ColorDot>(dot).selected, isTrue);
  });

  patrolWidgetTest('nothing is written when nothing changed', ($) async {
    final harness = await _pumpLabels($);

    await $(_row).tap();
    await $(_name).enterText(' bug ');
    await $(_save).tap();

    expect(_name, findsNothing);
    verifyNever(() => harness.api.updateLabel(any(), any()));
  });

  patrolWidgetTest('an empty or too long name cannot be saved', ($) async {
    await _pumpLabels($);

    await $(_row).tap();
    await $(_name).enterText('   ');
    expect($.tester.widget<FilledButton>(_save).onPressed, isNull);
    // One code point over the limit, in fewer characters than it.
    await $(_name).enterText('e\u0301' * 128);
    expect($.tester.widget<FilledButton>(_save).onPressed, isNull);
  });

  patrolWidgetTest('a repeated name is said in the sheet, which stays', ($) async {
    final harness = await _pumpLabels($);
    _filterByBug($);
    when(() => harness.api.updateLabel(any(), any())).thenThrow(
      apiFailure(
        NudoApiExceptionKind.badResponse,
        body: const ErrorBody(code: 'label_exists', error: 'a label called ui already exists'),
      ),
    );

    await $(_row).tap();
    await $(_name).enterText('ui');
    await $(_save).tap();

    expect($('This project already has a label called ui'), findsOneWidget);
    expect(_name, findsOneWidget);
    expect(_filter($), [(name: 'Bug', color: '#d73a4a')]);
  });

  patrolWidgetTest('deleting says how many have it, and can be cancelled', ($) async {
    final harness = await _pumpLabels($);

    await $(_row).tap();
    await $(_delete).tap();
    expect($('Delete bug?'), findsOneWidget);
    expect($(RegExp('It has 2 open tasks')), findsOneWidget);
    await $('Cancel').tap();

    verifyNever(() => harness.api.deleteLabel(any()));
    expect(_name, findsOneWidget);
  });

  patrolWidgetTest('a deleted label leaves the list and the filter', ($) async {
    final harness = await _pumpLabels($);
    _filterByBug($);

    await $(_row).tap();
    await $(_delete).tap();
    await $(_confirm).tap();

    verify(() => harness.api.deleteLabel(_id)).called(1);
    expect(_name, findsNothing);
    expect(_row, findsNothing);
    expect(_filter($), isEmpty);
  });

  patrolWidgetTest('the page leaves a project that is gone', ($) async {
    final harness = await _pumpLabels($);

    when(() => harness.api.projects(any()))
        .thenAnswer((_) async => [aProject('inbox', kind: ProjectKind.inbox)]);
    await _container($).read(tasksSnapshotProvider.notifier).reloadTasks();
    await $.pumpAndSettle();

    expect($(TodayPage), findsOneWidget);
    expect($(LabelsPage), findsNothing);
  });
}
