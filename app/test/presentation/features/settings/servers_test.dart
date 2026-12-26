import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo/app.dart';
import 'package:nudo/app_root.dart';
import 'package:nudo/domain/label_filter.dart';
import 'package:nudo/domain/last_view.dart';
import 'package:nudo/domain/pairing.dart';
import 'package:nudo/domain/providers/app_startup_provider.dart';
import 'package:nudo/domain/providers/label_filter_provider.dart';
import 'package:nudo/domain/providers/highlights_provider.dart';
import 'package:nudo/domain/providers/tasks_snapshot.dart';
import 'package:nudo/domain/providers/today_provider.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/infrastructure/nudo_client_factory.dart';
import 'package:nudo/presentation/features/pairing/pair_page.dart';
import 'package:nudo/presentation/features/tasks/detail/notes_drafts.dart';
import 'package:nudo/presentation/features/tasks/detail/title_drafts.dart';
import 'package:nudo/presentation/features/tasks/today_page.dart';
import 'package:nudo/presentation/features/tasks/all_page.dart';
import 'package:nudo/services/storage.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;
import 'package:patrol_finders/patrol_finders.dart';

import '../../../../packages/nudo_api/test/support/fake_adapter.dart';
import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';

const _other = Pairing(server: 'https://other.example', token: 'their-token', device: 'tablet');
const _today = LocalDate(2026, 11, 28);
const _addKey = Key('add-server');

/// Two fake servers with a task each, `Mine` and `Theirs`, and a device paired with both
/// that is on the first one.
class _TwoServers {
  _TwoServers() {
    registerFallbackValue(const Completion());
    registerFallbackValue(const TaskId('x'));
    registerFallbackValue(const TaskPatch());
    registerFallbackValue(const PairRequest(code: ''));
    for (final (harness, task) in [(here, mine), (there, theirs)]) {
      when(() => harness.api.task(any())).thenAnswer((_) async => task);
      when(() => harness.api.devices()).thenAnswer((_) async => [aDevice('me', current: true)]);
      when(() => harness.api.revokeDevice(any())).thenAnswer((_) async {});
    }
    storage.pairing = _other;
    storage.pairing = aPairing;
    storage.saved = storage.saved.activate(aPairing);
  }

  final mine = aTask('mine', project: 'inbox', title: 'Mine', due: _today);
  final theirs = aTask('theirs', project: 'inbox', title: 'Theirs', due: _today);
  late final here = AppHarness(tasks: [mine], apiVersion: apiVersionProjectInvitations);
  late final there = AppHarness(tasks: [theirs]);
  FakeStorage get storage => here.storage;

  /// The stream of the events of each client built, if not the one of its fake server.
  Stream<LiveEvent> Function() Function(NudoApiSettings settings)? streamsFrom;

  /// The settings of the last client built for each server.
  final clients = <String, NudoApiSettings>{};

  Widget app() => TranslationProvider(
    child: AppRoot(
      newContainer: () => ProviderContainer(
        overrides: [
          storageServiceProvider.overrideWithValue(storage),
          clockProvider.overrideWithValue(() => testNow),
          nudoClientFactoryProvider.overrideWithValue((settings) {
            clients[settings.baseUrl] = settings;
            final server = settings.baseUrl == _other.server ? there : here;
            final stream = streamsFrom?.call(settings);
            if (stream == null) return server.client;
            return FakeClient(server.api, stream: stream, apiVersion: server.apiVersion);
          }),
        ],
      ),
    ),
  );
}

ProviderContainer _containerOf(PatrolTester $) =>
    ProviderScope.containerOf($.tester.element(find.byType(NudoApp)));

Future<void> _back(PatrolTester $) async {
  await $(BackButton).tap();
  await $.pumpAndSettle();
}

/// From Today to the settings.
Future<void> _openSettings(PatrolTester $) async {
  await _back($);
  await $(const Key('settings')).tap();
  await $.pumpAndSettle();
}

Future<void> _tap(PatrolTester $, Key key) async {
  await $(key).scrollTo().tap();
  await $.pumpAndSettle();
}

Key _saved(Pairing pairing) => Key('saved-${pairing.server}');

Finder _checkboxOf(String title) => find.descendant(
  of: find.ancestor(of: find.text(title), matching: find.byType(Row)).first,
  matching: find.byType(InkResponse),
);

/// What a real client of a server is asked: `/events` answers with a stream that stays open
/// and can be resumed from [cursor].
class _Events {
  _Events(this.cursor);

  final String cursor;

  /// The `Last-Event-ID` of each time the stream was opened.
  final resumedFrom = <String?>[];

  late final adapter = FakeAdapter((request) {
    resumedFrom.add(request.options.headers['Last-Event-ID'] as String?);
    return FakeResponse(
      200,
      stream: StreamController<List<int>>().stream,
      headers: {'nudo-events-resumable': '1', 'nudo-events-cursor': cursor},
    );
  });
}

Future<void> _toBackgroundAndBack(PatrolTester $) async {
  for (final state in [
    AppLifecycleState.inactive,
    AppLifecycleState.hidden,
    AppLifecycleState.paused,
    AppLifecycleState.hidden,
    AppLifecycleState.inactive,
    AppLifecycleState.resumed,
  ]) {
    $.tester.binding.handleAppLifecycleStateChanged(state);
    await $.pump();
  }
  await $.pumpAndSettle();
}

void main() {
  patrolWidgetTest('switching shows the other server and nothing of the previous one', ($) async {
    final two = _TwoServers();
    two.storage.views[_other.server] = const AllView();
    await $.pumpWidgetAndSettle(two.app());
    expect($('Mine'), findsOneWidget);
    final before = _containerOf($);
    before.read(labelFilterControllerProvider.notifier).toggle((name: 'bug', color: '1f6feb'));

    await _openSettings($);
    await _tap($, _saved(_other));

    // It opens where that server was left, with providers of its own.
    expect($(AllPage), findsOneWidget);
    expect($('Theirs'), findsOneWidget);
    expect($('Mine'), findsNothing);
    final after = _containerOf($);
    expect(after, isNot(same(before)));
    expect(after.read(labelFilterControllerProvider), const LabelFilter());
    expect(two.storage.pairing, _other);
    expect(two.storage.saved.all, hasLength(2));
    expect(two.clients[_other.server]?.tokenProvider(), 'their-token');

    // And back, each keeping its own view.
    await _openSettings($);
    await _tap($, _saved(aPairing));

    expect($(TodayPage), findsOneWidget);
    expect($('Mine'), findsOneWidget);
    expect($('Theirs'), findsNothing);
    expect(two.storage.views[_other.server], const AllView());
  });

  patrolWidgetTest('with one server there is no list, only the way to add another', ($) async {
    final harness = AppHarness();
    await harness.pump($);
    await _openSettings($);

    expect($(_saved(aPairing)), findsNothing);
    expect($(_addKey), findsOneWidget);
  });

  for (final (name, key) in [('switching', _saved(_other)), ('adding a server', _addKey)]) {
    patrolWidgetTest('with something unsaved, $name asks first', ($) async {
      final two = _TwoServers();
      await $.pumpWidgetAndSettle(two.app());
      await _openSettings($);
      _containerOf($).read(titleDraftsProvider.notifier).put(const TaskId('mine'), 'Half');

      await _tap($, key);
      await $('Cancel').tap();
      await $.pumpAndSettle();

      expect(two.storage.pairing, aPairing);
      expect(_containerOf($).read(titleDraftsProvider), {const TaskId('mine'): 'Half'});
      expect($(PairPage), findsNothing);

      await _tap($, key);
      await $(const Key('confirm-switch')).tap();
      await $.pumpAndSettle();

      if (key == _addKey) {
        expect($(PairPage), findsOneWidget);
      } else {
        expect($('Theirs'), findsOneWidget);
        expect(_containerOf($).read(titleDraftsProvider), isEmpty);
      }
    });
  }

  patrolWidgetTest('coming back without pairing leaves everything as it was', ($) async {
    final two = _TwoServers();
    await $.pumpWidgetAndSettle(two.app());
    await _openSettings($);
    final before = _containerOf($);

    await _tap($, _addKey);
    expect($(PairPage), findsOneWidget);
    // The saved ones are in the settings, not here.
    expect($(_saved(_other)), findsNothing);
    await _back($);

    expect($(_addKey), findsOneWidget);
    expect(_containerOf($), same(before));
    expect(two.storage.pairing, aPairing);
    expect(two.storage.saved.all, hasLength(2));
  });

  patrolWidgetTest('a server added from the settings is entered, and the others stay', ($) async {
    final two = _TwoServers();
    two.storage.saved = two.storage.saved.remove(_other);
    when(() => two.there.api.pair(any()))
        .thenAnswer((_) async => const Paired(token: 'their-token', device: 'tablet'));
    await $.pumpWidgetAndSettle(two.app());
    await _openSettings($);
    await _tap($, _addKey);

    await $(t.pairing.tabManual).tap();
    await $(const Key('server-field')).enterText(_other.server);
    await $(const Key('code-field')).enterText('abcd-efgh');
    await $(const Key('pair-button')).tap();
    await $.pumpAndSettle();

    expect($(TodayPage), findsOneWidget);
    expect($('Theirs'), findsOneWidget);
    expect($('Mine'), findsNothing);
    expect(two.storage.pairing, _other);
    expect(two.storage.saved.all, [aPairing, _other]);
  });

  patrolWidgetTest('a 401 removes only that server, and the other can be gone back to', ($) async {
    final two = _TwoServers();
    two.storage.saved = two.storage.saved.activate(_other);
    await $.pumpWidgetAndSettle(two.app());
    expect($('Theirs'), findsOneWidget);

    two.clients[_other.server]!.onSessionRevoked!(NudoApiExceptionKind.sessionRevoked);
    await $.pumpAndSettle();

    expect($(PairPage), findsOneWidget);
    expect($(const Key('session-loss')), findsOneWidget);
    expect($(_saved(_other)), findsNothing);
    expect(two.storage.saved.all, [aPairing]);
    expect(two.storage.pairing, isNull);

    await _tap($, _saved(aPairing));

    expect($(TodayPage), findsOneWidget);
    expect($('Mine'), findsOneWidget);
    expect($('Theirs'), findsNothing);
    expect(two.storage.pairing, aPairing);
  });

  patrolWidgetTest('a late 401 of the server left behind does not unpair the new one', ($) async {
    final two = _TwoServers();
    await $.pumpWidgetAndSettle(two.app());
    final old = two.clients[aPairing.server]!;
    await _openSettings($);
    await _tap($, _saved(_other));

    old.onSessionRevoked!(NudoApiExceptionKind.unauthorized);
    await $.pumpAndSettle();

    expect($.tester.takeException(), isNull);
    expect($(PairPage), findsNothing);
    expect($('Theirs'), findsOneWidget);
    expect(two.storage.pairing, _other);
    expect(two.storage.saved.all, hasLength(2));
  });

  for (final accepted in [true, false]) {
    final outcome = accepted ? 'succeeds' : 'fails';

    patrolWidgetTest('a completion that $outcome after switching says nothing', ($) async {
      final two = _TwoServers();
      final answer = Completer<Task>();
      when(() => two.here.api.complete(any(), any())).thenAnswer((_) => answer.future);
      await $.pumpWidgetAndSettle(two.app());
      await $.tester.tap(_checkboxOf('Mine'));
      await $.pump();
      await _openSettings($);
      await _tap($, _saved(_other));
      clearInteractions(two.there.api);

      if (accepted) {
        answer.complete(two.mine);
      } else {
        answer.completeError(apiFailure(NudoApiExceptionKind.unreachable));
      }
      await $.pumpAndSettle();

      expect($.tester.takeException(), isNull);
      expect($(SnackBar), findsNothing);
      // With no answer, the server left would be noted as behind. This one is not.
      final container = _containerOf($);
      expect(container.read(tasksSnapshotProvider.notifier).isStale, isFalse);
      expect(container.read(highlightsProvider), isEmpty);
      verifyZeroInteractions(two.there.api);
    });

    patrolWidgetTest('an autosave that $outcome after switching touches nothing', ($) async {
      final two = _TwoServers();
      final answer = Completer<Task>();
      when(() => two.here.api.editTask(any(), any())).thenAnswer((_) => answer.future);
      await $.pumpWidgetAndSettle(two.app());
      await $('Mine').tap();
      await $.pumpAndSettle();
      await $.tester.enterText(find.byKey(const Key('task-title')), 'Old server text');
      await $.pump();
      await _back($);
      await _openSettings($);
      await _tap($, _saved(_other));
      await $(const Key('confirm-switch')).tap();
      await $.pumpAndSettle();
      clearInteractions(two.there.api);

      if (accepted) {
        answer.complete(two.mine);
      } else {
        answer.completeError(apiFailure(NudoApiExceptionKind.unreachable));
      }
      await $.pumpAndSettle();

      expect($.tester.takeException(), isNull);
      expect($(SnackBar), findsNothing);
      expect(_containerOf($).read(titleDraftsProvider), isEmpty);
      expect(_containerOf($).read(notesDraftsProvider), isEmpty);
      verifyZeroInteractions(two.there.api);
    });
  }

  patrolWidgetTest('unpairing removes only this server', ($) async {
    final two = _TwoServers();
    await $.pumpWidgetAndSettle(two.app());
    await _openSettings($);

    await _tap($, const Key('unpair'));
    await $(const Key('confirm-unpair')).tap();
    await $.pumpAndSettle();

    expect($(PairPage), findsOneWidget);
    expect($(_saved(aPairing)), findsNothing);
    expect($(_saved(_other)), findsOneWidget);
    expect(two.storage.saved.all, [_other]);
    verifyNever(() => two.there.api.revokeDevice(any()));
  });

  patrolWidgetTest('no other server is chosen while the session is being ended', ($) async {
    final two = _TwoServers();
    final revoked = Completer<void>();
    when(() => two.here.api.revokeDevice(any())).thenAnswer((_) => revoked.future);
    await $.pumpWidgetAndSettle(two.app());
    await _openSettings($);
    await $(const Key('unpair')).scrollTo().tap();
    await $.pumpAndSettle();
    await $(const Key('confirm-unpair')).tap();
    await $.pump();

    // The spinner never settles.
    await $.tester.tap(find.byKey(_saved(_other)));
    await $.pump();
    await $.pump(const Duration(seconds: 1));

    expect(two.storage.pairing, aPairing);
    expect(_containerOf($).read(appStartupProvider).value?.pairing, aPairing);

    revoked.complete();
    await $.pumpAndSettle();
    expect($(PairPage), findsOneWidget);
  });

  patrolWidgetTest('an invitation that fails after switching says nothing', ($) async {
    final two = _TwoServers();
    final answer = Completer<Project>();
    registerFallbackValue(const ProjectId('x'));
    when(() => two.here.api.invitations()).thenAnswer((_) async => [anInvitation('shared')]);
    when(() => two.here.api.acceptInvitation(any(), any())).thenAnswer((_) => answer.future);
    await $.pumpWidgetAndSettle(two.app());
    await _back($);
    await $('Ana wants to share it with you').tap();
    await $.pumpAndSettle();
    await $(const Key('accept-invitation')).tap(settlePolicy: SettlePolicy.noSettle);
    await $(const Key('settings')).tap();
    await $.pumpAndSettle();
    await _tap($, _saved(_other));

    answer.completeError(apiFailure(NudoApiExceptionKind.unreachable));
    await $.pumpAndSettle();

    expect($.tester.takeException(), isNull);
    expect($(SnackBar), findsNothing);
  });

  patrolWidgetTest('the screen that adds a server is not left while it pairs', ($) async {
    final two = _TwoServers();
    final paired = Completer<Paired>();
    when(() => two.there.api.pair(any())).thenAnswer((_) => paired.future);
    two.storage.saved = two.storage.saved.remove(_other);
    await $.pumpWidgetAndSettle(two.app());
    await _openSettings($);
    await _tap($, _addKey);
    await $(t.pairing.tabManual).tap();
    await $(const Key('server-field')).enterText(_other.server);
    await $(const Key('code-field')).enterText('abcd-efgh');
    await $(const Key('pair-button')).tap(settlePolicy: SettlePolicy.noSettle);

    await $.tester.binding.handlePopRoute();
    await $.pump(const Duration(seconds: 1));
    expect($(PairPage), findsOneWidget);

    paired.complete(const Paired(token: 'their-token', device: 'tablet'));
    await $.pumpAndSettle();
    expect($('Theirs'), findsOneWidget);
  });

  patrolWidgetTest('no saved server is chosen while another is being paired', ($) async {
    final two = _TwoServers();
    two.storage.saved = two.storage.saved.remove(aPairing);
    final paired = Completer<Paired>();
    when(() => two.here.api.pair(any())).thenAnswer((_) => paired.future);
    await $.pumpWidgetAndSettle(two.app());
    await $(t.pairing.tabManual).tap();
    await $(const Key('server-field')).enterText(aPairing.server);
    await $(const Key('code-field')).enterText('abcd-efgh');
    await $(const Key('pair-button')).tap(settlePolicy: SettlePolicy.noSettle);

    await $.tester.tap(find.byKey(_saved(_other)));
    await $.pump(const Duration(seconds: 1));
    expect($(PairPage), findsOneWidget);
    expect(two.storage.pairing, isNull);

    paired.complete(const Paired(token: 'secret', device: 'phone'));
    await $.pumpAndSettle();
    expect($('Mine'), findsOneWidget);
  });

  patrolWidgetTest('the new server is not asked to resume where the old one got to', ($) async {
    final two = _TwoServers();
    final here = _Events('41');
    final there = _Events('7');
    // As in the app, each client built keeps a cursor of its own.
    two.streamsFrom = (settings) {
      final events = settings.baseUrl == _other.server ? there : here;
      return NudoClient(settings, adapter: events.adapter).events;
    };
    await $.pumpWidgetAndSettle(two.app());
    await _toBackgroundAndBack($);
    expect(here.resumedFrom, [null, '41']);

    await _openSettings($);
    await _tap($, _saved(_other));
    expect(there.resumedFrom, [null]);
    await _toBackgroundAndBack($);

    expect(there.resumedFrom, [null, '7']);
    expect(here.resumedFrom, hasLength(2));
  });
}
