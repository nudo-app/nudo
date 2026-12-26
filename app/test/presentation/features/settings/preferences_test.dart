import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo/app.dart';
import 'package:nudo/domain/app_settings.dart';
import 'package:nudo/domain/task_tree.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/app_root.dart';
import 'package:nudo/presentation/theme/app_theme.dart';
import 'package:nudo/presentation/widgets/task_tree.dart';
import 'package:nudo_api/nudo_api.dart';
import 'package:patrol_finders/patrol_finders.dart';

import '../../../support/app_harness.dart';
import '../../../support/drag.dart';
import '../../../support/fakes.dart';

/// The language, the density and the name in comments of this device.
void main() {
  setUp(() => LocaleSettings.setLocaleSync(AppLocale.en));
  tearDown(() => LocaleSettings.setLocaleSync(AppLocale.en));

  List<Task> twoToday() => [
    for (final (id, title) in [('t1', 'Buy milk'), ('t2', 'Call Ana')])
      aTask(id, project: 'inbox', title: title, due: const LocalDate(2026, 11, 28)),
  ];

  /// The app as `main` starts it: with the stored language applied.
  Future<void> start(PatrolTester $, AppHarness harness) async {
    final container = await startContainer(
      () => ProviderContainer.test(overrides: harness.providerOverrides),
    );
    await $.pumpWidgetAndSettle(
      TranslationProvider(
        child: UncontrolledProviderScope(container: container, child: const NudoApp()),
      ),
    );
  }

  void deviceLanguage(PatrolTester $, String code) {
    $.tester.platformDispatcher.localesTestValue = [Locale(code)];
    addTearDown($.tester.platformDispatcher.clearLocalesTestValue);
  }

  Future<void> back(PatrolTester $) async {
    await $(BackButton).tap();
    await $.pumpAndSettle();
  }

  /// From Today, where the app opens, back to the home page and on to the settings.
  Future<void> openSettings(PatrolTester $) async {
    await back($);
    await $(const Key('settings')).tap();
    await $.pumpAndSettle();
  }

  Future<void> choose(PatrolTester $, String key) async {
    await $(Key(key)).scrollTo().tap();
    await $.pumpAndSettle();
  }

  patrolWidgetTest('a language changes the texts and the dates at once, and is saved', ($) async {
    deviceLanguage($, 'en');
    final harness = AppHarness();
    await start($, harness);
    expect($('Saturday, November 28'), findsOneWidget);
    await openSettings($);

    await choose($, 'language-es');

    expect(harness.storage.looks.language, AppLanguage.es);
    expect($('Ajustes'), findsOneWidget);
    // Each language is named in itself.
    expect($('English'), findsOneWidget);
    expect($('Español'), findsOneWidget);
    await back($);
    await $('Hoy').tap();
    await $.pumpAndSettle();
    expect($('sábado, 28 de noviembre'), findsOneWidget);

    // A chosen language does not follow the system's.
    deviceLanguage($, 'en');
    await $.pumpAndSettle();
    expect($('sábado, 28 de noviembre'), findsOneWidget);
  });

  patrolWidgetTest('automatic follows the system, also while the app is open', ($) async {
    deviceLanguage($, 'en');
    final harness = AppHarness()..storage.looks = const AppSettings(language: AppLanguage.es);
    await start($, harness);
    expect($('sábado, 28 de noviembre'), findsOneWidget);
    await openSettings($);

    await choose($, 'language-system');
    expect($('Settings'), findsOneWidget);

    deviceLanguage($, 'es');
    await $.pumpAndSettle();
    expect($('Ajustes'), findsOneWidget);
    expect($('Automático'), findsOneWidget);
  });

  patrolWidgetTest('a language that cannot be saved still applies', ($) async {
    final harness = AppHarness();
    harness.storage.failLooksWith = Exception('broken');
    await harness.pump($);
    await openSettings($);

    await choose($, 'language-es');

    expect($('Ajustes'), findsOneWidget);
  });

  /// Writes [body] as a comment on the task of the harness, and returns what was sent.
  Future<AddComment> comment(PatrolTester $, AppHarness harness, String body) async {
    await $('Buy milk').tap();
    await $.pumpAndSettle();
    await $(const Key('comment-add')).scrollTo().tap();
    await $.pumpAndSettle();
    await $.tester.enterText(find.byKey(const Key('comment-text')), body);
    await $.pump();
    await $(const Key('comment-send')).tap();
    await $.pumpAndSettle();
    return verify(() => harness.api.addComment('t1', captureAny())).captured.single as AddComment;
  }

  AppHarness commenting() {
    registerFallbackValue(const AddComment());
    final task = aTask(
      't1',
      project: 'inbox',
      title: 'Buy milk',
      due: const LocalDate(2026, 11, 28),
    );
    final harness = AppHarness(tasks: [task]);
    when(() => harness.api.task(any())).thenAnswer((_) async => task);
    when(() => harness.api.addComment(any(), any())).thenAnswer((_) async => aComment('new'));
    return harness;
  }

  patrolWidgetTest('the name in comments is saved as it is typed and signs them', ($) async {
    final harness = commenting();
    await harness.pump($);
    await openSettings($);
    final field = find.byKey(const Key('comment-name'));
    // The account's signs while there is none, and is hinted.
    expect($.tester.widget<TextField>(field).decoration?.hintText, 'Diego');

    await $.tester.enterText(field, '  Ana Ruiz ');
    await $.pumpAndSettle();
    expect(harness.storage.looks.commentName, 'Ana Ruiz');

    await back($);
    await $('Today').tap();
    await $.pumpAndSettle();
    expect((await comment($, harness, 'Done')).author, 'Ana Ruiz');
  });

  patrolWidgetTest('an empty name signs with the account\'s', ($) async {
    final harness = commenting();
    await harness.pump($);

    expect((await comment($, harness, 'Done')).author, 'Diego');
  });

  patrolWidgetTest('the name signs the answer to a question too', ($) async {
    final harness = commenting();
    harness.storage.looks = const AppSettings(commentName: 'Ana Ruiz');
    final asked = aTask('t1', project: 'inbox', title: 'Buy milk').copyWith(
      comments: [
        aComment('q', options: ['Yes', 'No']),
      ],
    );
    when(() => harness.api.task(any())).thenAnswer((_) async => asked);
    await harness.pump($);
    await $('Buy milk').tap();
    await $.pumpAndSettle();

    await $(const Key('option-q-0')).scrollTo().tap();
    await $(const Key('question-send-q')).scrollTo().tap();
    await $.pumpAndSettle();

    final sent =
        verify(() => harness.api.addComment('t1', captureAny())).captured.single as AddComment;
    expect(sent.author, 'Ana Ruiz');
  });

  patrolWidgetTest('the name stops at 100 characters as the server counts them', ($) async {
    final harness = AppHarness();
    await harness.pump($);
    await openSettings($);

    // An emoji of several code points: the server counts each one.
    const family = '👨‍👩‍👧';
    await $.tester.enterText(find.byKey(const Key('comment-name')), family * 30);
    await $.pumpAndSettle();

    expect(harness.storage.looks.commentName.runes.length, maxCommentNameChars);
  });

  Size sizeOf(PatrolTester $, Finder finder) => $.tester.getSize(finder);

  /// The list of the home page with [name].
  Finder homeRow(String name) =>
      find.ancestor(of: find.text(name), matching: find.byType(InkWell)).first;

  /// From one task of Today to the next: a row with its date or project under the title.
  double rowPitch(PatrolTester $) =>
      $.tester.getTopLeft(find.text('Call Ana')).dy - $.tester.getTopLeft(find.text('Buy milk')).dy;

  patrolWidgetTest('comfortable, the default, keeps its margins', ($) async {
    await AppHarness(tasks: twoToday()).pump($);

    expect(rowPitch($), 60);
    expect(sizeOf($, find.byKey(const Key('section-today'))).height, 44);
    await back($);
    expect(sizeOf($, homeRow('Inbox')).height, 52);
  });

  patrolWidgetTest('compact takes less room, never under 44 in what is tapped', ($) async {
    final harness = AppHarness(tasks: twoToday());
    await harness.pump($);
    await openSettings($);
    await choose($, 'density-compact');
    expect(harness.storage.looks.density, AppDensity.compact);
    await back($);
    expect(sizeOf($, homeRow('Inbox')).height, 44);
    await $('Today').tap();
    await $.pumpAndSettle();

    expect(rowPitch($), 50);
    expect(sizeOf($, find.byKey(const Key('section-today'))).height, 44);
    expect(sizeOf($, find.byKey(const Key('task-area-t1'))).height, greaterThanOrEqualTo(44));
  });

  patrolWidgetTest('a compact row with only its title is 44 high, and opens by its margin', (
    $,
  ) async {
    final task = aTask('t1', project: 'inbox', title: 'Buy milk');
    final harness = AppHarness(tasks: [task])
      ..storage.looks = const AppSettings(density: AppDensity.compact);
    when(() => harness.api.task(any())).thenAnswer((_) async => task);
    await harness.pump($);
    await back($);
    await $('Inbox').tap();
    await $.pumpAndSettle();

    final area = find.byKey(const Key('task-area-t1'));
    expect(sizeOf($, area).height, 44);
    await $.tester.tapAt($.tester.getTopLeft(area) + const Offset(100, 2));
    await $.pumpAndSettle();

    expect(find.byKey(const Key('task-title')), findsOneWidget);
  });

  patrolWidgetTest('compact rows grow with a large text of the system', ($) async {
    $.tester.platformDispatcher.textScaleFactorTestValue = 2.5;
    addTearDown($.tester.platformDispatcher.clearTextScaleFactorTestValue);
    final harness = AppHarness(tasks: twoToday())
      ..storage.looks = const AppSettings(density: AppDensity.compact);
    await harness.pump($);

    final title = sizeOf($, find.text('Buy milk')).height;
    expect(title, greaterThan(44));
    expect(sizeOf($, find.byKey(const Key('task-area-t1'))).height, greaterThan(title));
    expect($.tester.takeException(), isNull);
    await back($);
    expect(sizeOf($, homeRow('Inbox')).height, greaterThan(sizeOf($, find.text('Inbox')).height));
    expect($.tester.takeException(), isNull);
  });

  patrolWidgetTest('a compact row drags to its new place', ($) async {
    registerFallbackValue(const TaskId('x'));
    registerFallbackValue(const ReorderRequest());
    final tasks = [
      for (final (id, title) in [('t1', 'Buy milk'), ('t2', 'Call Ana')])
        aTask(id, project: 'inbox', title: title),
    ];
    final harness = AppHarness(apiVersion: apiVersionLatest, tasks: tasks)
      ..storage.looks = const AppSettings(density: AppDensity.compact);
    when(() => harness.api.reorder(any(), any())).thenAnswer((_) async => tasks.first);
    await harness.pump($);
    await back($);
    await $('Inbox').tap();
    await $.pumpAndSettle();

    await dragTask($, 'Buy milk', 'Call Ana');

    verify(() => harness.api.reorder(const TaskId('t1'), const ReorderRequest(after: TaskId('t2'))))
        .called(1);
  });

  List<Task> withSubtask() => [
    aTask('t1', project: 'inbox', title: 'Buy milk'),
    aTask('t2', project: 'inbox', title: 'Oat').copyWith(parentId: const TaskId('t1')),
  ];

  Finder painted(String painter) => find.byWidgetPredicate(
    (widget) => widget is CustomPaint && widget.painter?.runtimeType.toString() == painter,
  );

  /// The bottom of the trunk of the task and the top of the branch of its subtask.
  (double, double) tree(PatrolTester $) => (
    $.tester.getBottomLeft(painted('_TrunkPainter')).dy,
    $.tester.getTopLeft(painted('_BranchPainter')).dy,
  );

  // Without the fold button, which alone would be tall enough to hide a gap.
  patrolWidgetTest('the trunk reaches the subtasks of a compact task with only a title', ($) async {
    final tasks = withSubtask();
    await $.pumpWidgetAndSettle(
      TranslationProvider(
        child: ProviderScope(
          overrides: AppHarness().providerOverrides,
          child: MaterialApp(
            theme: withDensity(nudoLightTheme, AppDensity.compact),
            home: Scaffold(
              body: Align(
                alignment: Alignment.topCenter,
                child: TaskTree(
                  row: TaskRow(tasks.first, [
                    SubtaskRow(tasks.last, rails: const [false]),
                  ]),
                  headInset: const EdgeInsets.only(top: 5),
                ),
              ),
            ),
          ),
        ),
      ),
    );

    final (trunk, branch) = tree($);
    expect(trunk, branch);
  });

  patrolWidgetTest('a compact task with subtasks folds by a lower button, and opens below', (
    $,
  ) async {
    final tasks = withSubtask();
    final harness = AppHarness(tasks: tasks)
      ..storage.looks = const AppSettings(density: AppDensity.compact);
    when(() => harness.api.task(any())).thenAnswer((_) async => tasks.first);
    await harness.pump($);
    await back($);
    await $('Inbox').tap();
    await $.pumpAndSettle();

    final area = find.byKey(const Key('task-area-t1'));
    final fold = find.byKey(const Key('fold-t1'));
    expect(sizeOf($, fold), const Size(48, 44));
    expect(sizeOf($, area).height, 49);
    final (trunk, branch) = tree($);
    expect(trunk, branch);

    await $.tester.tap(fold);
    await $.pumpAndSettle();
    expect($('Oat'), findsNothing);
    expect(find.byKey(const Key('task-title')), findsNothing);
    // With nothing under it, the margin below is its own.
    expect(sizeOf($, area).height, 54);

    await $.tester.tapAt($.tester.getBottomLeft(area) + const Offset(100, -2));
    await $.pumpAndSettle();
    expect(find.byKey(const Key('task-title')), findsOneWidget);
  });

  patrolWidgetTest('a full name takes what fits of a paste, and keeps its end', ($) async {
    final harness = AppHarness()..storage.looks = AppSettings(commentName: '${'a' * 98}yz');
    await harness.pump($);
    await openSettings($);
    final field = find.byKey(const Key('comment-name'));
    await $(field).scrollTo().tap();
    await $.pumpAndSettle();

    // A longer text pasted over the second and third letters.
    final pasted = 'a${'b' * 10}${'a' * 95}yz';
    $.tester.testTextInput.updateEditingValue(
      TextEditingValue(text: pasted, selection: const TextSelection.collapsed(offset: 11)),
    );
    await $.pumpAndSettle();

    expect(harness.storage.looks.commentName, 'abb${'a' * 95}yz');
  });
}
