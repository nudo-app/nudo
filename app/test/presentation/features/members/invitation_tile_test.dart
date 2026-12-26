import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo/presentation/features/home/home_page.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;
import 'package:patrol_finders/patrol_finders.dart';

import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';

const _keys = ['forge/ana/shop', 'forge/ana/old'];
final _tile = find.byKey(const ValueKey('invitation-shop'));

/// The Home of an app whose user Ana invited to the project `shop`.
Future<AppHarness> _home(
  PatrolTester $, {
  int apiVersion = apiVersionProjectInvitations,
  List<String> keys = _keys,
}) async {
  final harness = AppHarness(
    projects: [aProject('inbox', kind: ProjectKind.inbox)],
    apiVersion: apiVersion,
  );
  registerFallbackValue(const ProjectId('p'));
  var pending = [anInvitation('shop', keys: keys)];
  when(() => harness.api.invitations()).thenAnswer((_) async => pending);
  when(() => harness.api.acceptInvitation(any(), any())).thenAnswer((_) async {
    pending = [];
    return Project(
      id: const ProjectId('shop'),
      key: _keys.first,
      name: 'shop',
      kind: ProjectKind.git,
      createdAt: DateTime.utc(2026),
      updatedAt: DateTime.utc(2026),
    );
  });
  when(() => harness.api.declineInvitation(any())).thenAnswer((_) async => pending = []);
  await harness.pump($);
  if (!$(HomePage).visible) {
    await $.tester.pageBack();
    await $.pumpAndSettle();
  }
  return harness;
}

void main() {
  patrolWidgetTest('accepting shows every key first and sends them', ($) async {
    final harness = await _home($);
    expect($('Ana wants to share it with you'), findsOneWidget);

    await $(_tile).tap();
    for (final key in _keys) {
      expect($(key), findsOneWidget);
    }
    verifyNever(() => harness.api.acceptInvitation(any(), any()));
    await $(const Key('accept-invitation')).tap();

    verify(() => harness.api.acceptInvitation(const ProjectId('shop'), _keys)).called(1);
    expect(_tile, findsNothing);
  });

  patrolWidgetTest('an invitation to a list says nothing about keys', ($) async {
    final harness = await _home($, keys: const []);

    await $(_tile).tap();
    expect($('Ana wants to share this project with you.'), findsOneWidget);
    expect($(RegExp('keys')), findsNothing);
    await $(const Key('accept-invitation')).tap();

    verify(() => harness.api.acceptInvitation(const ProjectId('shop'), const [])).called(1);
    expect(_tile, findsNothing);
  });

  patrolWidgetTest('declining discards it', ($) async {
    final harness = await _home($);
    await $(_tile).tap();
    await $(const Key('decline-invitation')).tap();
    verify(() => harness.api.declineInvitation(const ProjectId('shop'))).called(1);
    expect(_tile, findsNothing);
  });

  patrolWidgetTest('a key they already have is said, and the invitation stays', ($) async {
    final harness = await _home($);
    when(() => harness.api.acceptInvitation(any(), any())).thenThrow(
      apiFailure(
        NudoApiExceptionKind.conflict,
        body: const ErrorBody(code: 'key_taken', error: 'taken'),
      ),
    );
    await $(_tile).tap();
    await $(const Key('accept-invitation')).tap();
    expect($('You already have a project with one of these keys.'), findsOneWidget);
    expect(_tile, findsOneWidget);
  });

  patrolWidgetTest('an older server is not asked for invitations', ($) async {
    final harness = await _home($, apiVersion: apiVersionMembers);
    verifyNever(() => harness.api.invitations());
    expect(_tile, findsNothing);
  });
}
