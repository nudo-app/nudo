import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo/app.dart';
import 'package:nudo/domain/app_min_api_version.dart';
import 'package:nudo/domain/pairing.dart';
import 'package:nudo/domain/providers/label_filter_provider.dart';
import 'package:nudo/domain/providers/app_startup_provider.dart';
import 'package:nudo/presentation/features/pairing/pair_page.dart';
import 'package:nudo/presentation/features/settings/settings_page.dart';
import 'package:nudo/presentation/features/tasks/detail/comment_drafts.dart';
import 'package:nudo/presentation/features/tasks/detail/notes_drafts.dart';
import 'package:nudo/presentation/features/tasks/detail/title_drafts.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;
import 'package:nudo/presentation/features/settings/server_section.dart';
import 'package:patrol_finders/patrol_finders.dart';

import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';

void main() {
  const tooOld = Key('server-too-old');
  const missing = Key('server-missing-features');

  Future<void> openHome(PatrolTester $) async {
    await $(BackButton).tap();
    await $.pumpAndSettle();
  }

  Future<void> openSettings(PatrolTester $) async {
    await openHome($);
    await $(const Key('settings')).tap();
    await $.pumpAndSettle();
  }

  ProviderContainer containerOf(PatrolTester $) =>
      ProviderScope.containerOf($.tester.element(find.byType(NudoApp)));

  /// Taps unpair and, unless [confirm] is false, confirms.
  Future<void> unpair(PatrolTester $, {bool confirm = true}) async {
    await $(const Key('unpair')).scrollTo().tap();
    await $.pumpAndSettle();
    if (!confirm) return;
    await $(const Key('confirm-unpair')).tap();
    await $.pumpAndSettle();
  }

  AppHarness harnessWithDevices() {
    final harness = AppHarness();
    when(() => harness.api.devices())
        .thenAnswer((_) async => [aDevice('other'), aDevice('mine', current: true)]);
    when(() => harness.api.revokeDevice(any())).thenAnswer((_) async {});
    return harness;
  }

  patrolWidgetTest('shows the server, the device, the account and both versions', ($) async {
    await AppHarness(apiVersion: apiVersionLatest).pump($);
    await openSettings($);

    expect($('https://nudo.example'), findsOneWidget);
    expect($('phone'), findsOneWidget);
    // The name field hints it too.
    expect($(ServerSection).$('Diego'), findsOneWidget);
    expect($('1.0.0 · API level $apiVersionLatest'), findsOneWidget);
    expect($('0.4.3 · API level $apiVersionLatest'), findsOneWidget);
    expect($(tooOld), findsNothing);
    expect($(missing), findsNothing);
  });

  patrolWidgetTest('a newer server gets no notice', ($) async {
    await AppHarness(apiVersion: apiVersionLatest + 3).pump($);
    await openSettings($);

    expect($(tooOld), findsNothing);
    expect($(missing), findsNothing);
  });

  patrolWidgetTest('a server between both levels lacks features, told in settings only', ($) async {
    await AppHarness(apiVersion: appMinApiVersion).pump($);
    await openHome($);
    expect($(tooOld), findsNothing);
    await $(const Key('settings')).tap();
    await $.pumpAndSettle();

    expect($(missing), findsOneWidget);
    expect($(tooOld), findsNothing);
  });

  patrolWidgetTest('a server below the minimum is told on Home, even with no list', ($) async {
    final harness = AppHarness(apiVersion: appMinApiVersion - 1);
    when(() => harness.api.tasks(any())).thenThrow(apiFailure(NudoApiExceptionKind.badResponse));
    await harness.pump($);
    await openHome($);

    expect($(tooOld), findsOneWidget);

    await $(const Key('settings')).tap();
    await $.pumpAndSettle();

    expect($(tooOld), findsOneWidget);
    expect($(missing), findsNothing);
  });

  patrolWidgetTest('a server that cannot be asked is told as unreachable', ($) async {
    final harness = AppHarness();
    when(() => harness.api.health()).thenThrow(apiFailure(NudoApiExceptionKind.unreachable));
    await harness.pump($);
    await openSettings($);

    expect($('Could not reach the server.'), findsOneWidget);
  });

  patrolWidgetTest('the level is asked again on reconnecting', ($) async {
    final harness = AppHarness();
    var level = appMinApiVersion - 1;
    when(() => harness.api.health())
        .thenAnswer((_) async => Health(status: 'ok', version: '1', apiVersion: level));
    await harness.pump($);
    harness.events.add(const LiveConnected());
    await openSettings($);
    expect($(tooOld), findsOneWidget);

    clearInteractions(harness.api);
    level = apiVersionLatest;
    harness.events.add(const LiveDisconnected(OfflineReason.unreachable));
    await $.pumpAndSettle();
    harness.events.add(const LiveConnected());
    await $.pumpAndSettle();

    expect($(tooOld), findsNothing);
    expect($('1 · API level $apiVersionLatest'), findsOneWidget);
    // What depends on the level is asked again.
    verify(() => harness.api.me()).called(1);
  });

  patrolWidgetTest('unpairing asks, revokes this device and goes to pairing', ($) async {
    final harness = harnessWithDevices();
    await harness.pump($);
    await openSettings($);

    await unpair($, confirm: false);
    await $('Cancel').tap();
    await $.pumpAndSettle();
    verifyNever(() => harness.api.devices());
    expect(harness.storage.pairing, aPairing);

    await unpair($);

    verify(() => harness.api.revokeDevice('mine')).called(1);
    verifyNever(() => harness.api.revokeDevice('other'));
    expect(harness.storage.pairing, isNull);
    expect($(PairPage), findsOneWidget);
    expect($('This device was revoked from another one. Pair it again.'), findsNothing);
  });

  patrolWidgetTest('a 401 halfway still unpairs, without saying it was revoked', ($) async {
    final harness = harnessWithDevices();
    when(() => harness.api.revokeDevice(any()))
        .thenThrow(apiFailure(NudoApiExceptionKind.sessionRevoked));
    await harness.pump($);
    await openSettings($);

    await unpair($);

    expect(harness.storage.pairing, isNull);
    expect($(PairPage), findsOneWidget);
    expect($('This device was revoked from another one. Pair it again.'), findsNothing);
  });

  patrolWidgetTest('without network it offers to unpair only here, which revokes nothing', (
    $,
  ) async {
    final harness = harnessWithDevices();
    when(() => harness.api.devices()).thenThrow(apiFailure(NudoApiExceptionKind.unreachable));
    await harness.pump($);
    await openSettings($);
    await unpair($);
    expect($('Could not end the session'), findsOneWidget);
    expect($(RegExp('nudo device rm')), findsOneWidget);
    expect(harness.storage.pairing, aPairing);

    await $('Unpair only here').tap();
    await $.pumpAndSettle();

    verifyNever(() => harness.api.revokeDevice(any()));
    expect(harness.storage.pairing, isNull);
    expect($(PairPage), findsOneWidget);
  });

  patrolWidgetTest('with no current device in the list nothing is revoked', ($) async {
    final harness = harnessWithDevices();
    when(() => harness.api.devices()).thenAnswer((_) async => [aDevice('other')]);
    await harness.pump($);
    await openSettings($);

    await unpair($);

    expect($(RegExp('did not say which device')), findsOneWidget);
    await $('Cancel').tap();
    await $.pumpAndSettle();
    verifyNever(() => harness.api.revokeDevice(any()));
    expect(harness.storage.pairing, aPairing);
    expect($(SettingsPage), findsOneWidget);
  });

  const lost = 'What you have written and is not saved will be lost.';

  patrolWidgetTest('with nothing unsaved the confirmation warns of no loss', ($) async {
    await harnessWithDevices().pump($);
    await openSettings($);

    await unpair($, confirm: false);

    expect($(RegExp(lost)), findsNothing);
  });

  for (final (name, write) in <(String, void Function(ProviderContainer))>[
    (
      'notes',
      (c) => c
          .read(notesDraftsProvider.notifier)
          .put(const TaskId('t1'), const NotesDraft(text: 'a', started: '', base: 'h')),
    ),
    ('a title', (c) => c.read(titleDraftsProvider.notifier).put(const TaskId('t1'), 'a')),
    (
      'a comment',
      (c) => c.read(commentDraftsProvider.notifier).write((
        task: const TaskId('t1'),
        replyTo: null,
        edit: null,
      ), 'a'),
    ),
  ]) {
    patrolWidgetTest('warns that unsaved $name would be lost', ($) async {
      await harnessWithDevices().pump($);
      await openSettings($);
      write(containerOf($));

      await unpair($, confirm: false);

      expect($(RegExp(lost)), findsOneWidget);
    });
  }

  patrolWidgetTest('nothing of the server stays in memory', ($) async {
    final harness = harnessWithDevices();
    final old = [aTask('t1', project: 'inbox', title: 'Old secret', due: LocalDate(2026, 11, 28))];
    when(() => harness.api.tasks(any())).thenAnswer((_) async => old);
    await harness.pump($);
    expect($('Old secret'), findsOneWidget);
    await openSettings($);
    final container = containerOf($);
    container.read(titleDraftsProvider.notifier).put(const TaskId('t1'), 'a');
    container.read(labelFilterControllerProvider.notifier).toggle((name: 'bug', color: 'ff0000'));

    await unpair($);

    expect(container.read(titleDraftsProvider), isEmpty);
    expect(container.read(labelFilterControllerProvider).labels, isEmpty);

    // Another server, whose tasks take a while: nothing of the first one shows meanwhile.
    final slow = Completer<List<Task>>();
    when(() => harness.api.tasks(any())).thenAnswer((_) => slow.future);
    await container
        .read(appStartupProvider.notifier)
        .pair(const Pairing(server: 'https://other.example', token: 'new', device: 'phone'));
    for (var frame = 0; frame < 10; frame++) {
      await $.tester.pump(const Duration(milliseconds: 100));
    }

    expect($('Old secret'), findsNothing);
    expect($(CircularProgressIndicator), findsWidgets);
    slow.complete(const []);
    await $.pumpAndSettle();
  });

  patrolWidgetTest('a check that failed is repeated on opening the settings, once', ($) async {
    final harness = AppHarness();
    var fail = true;
    when(() => harness.api.health()).thenAnswer((_) async {
      if (fail) throw apiFailure(NudoApiExceptionKind.unreachable);
      return const Health(status: 'ok', version: '1', apiVersion: apiVersionLatest);
    });
    await harness.pump($);
    await openSettings($);
    expect($('Could not reach the server.'), findsOneWidget);
    // Still failing, it is not asked again and again.
    clearInteractions(harness.api);
    await $(BackButton).tap();
    await $(const Key('settings')).tap();
    await $.pumpAndSettle();
    verify(() => harness.api.health()).called(1);

    fail = false;
    await $(BackButton).tap();
    await $(const Key('settings')).tap();
    await $.pumpAndSettle();

    expect($('1 · API level $apiVersionLatest'), findsOneWidget);
  });

  patrolWidgetTest('the settings cannot be left while revoking, so a failure is told', ($) async {
    final harness = harnessWithDevices();
    final devices = Completer<List<Device>>();
    when(() => harness.api.devices()).thenAnswer((_) => devices.future);
    await harness.pump($);
    await openSettings($);
    await $(const Key('unpair')).scrollTo().tap();
    await $.pumpAndSettle();
    await $(const Key('confirm-unpair')).tap();
    // The spinner keeps it from settling.
    await $.tester.pump(const Duration(seconds: 1));

    await $.tester.tap(find.byType(BackButton));
    await $.tester.pump(const Duration(seconds: 1));
    await $.tester.binding.handlePopRoute();
    await $.tester.pump(const Duration(seconds: 1));
    expect($(SettingsPage), findsOneWidget);

    devices.completeError(apiFailure(NudoApiExceptionKind.unreachable));
    await $.pumpAndSettle();

    expect($('Could not end the session'), findsOneWidget);
    await $('Cancel').tap();
    await $(BackButton).tap();
    await $.pumpAndSettle();
    expect($(SettingsPage), findsNothing);
  });
}
