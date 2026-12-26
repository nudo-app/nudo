import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo/domain/last_view.dart';
import 'package:nudo/presentation/features/members/members_page.dart';
import 'package:nudo/presentation/features/tasks/project_page.dart';
import 'package:nudo/presentation/features/tasks/today_page.dart';
import 'package:nudo/presentation/features/users/invite_page.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;
import 'package:patrol_finders/patrol_finders.dart';

import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';

final _members = find.byKey(const Key('members'));
final _confirm = find.byKey(const Key('confirm'));
const _project = ProjectId('p1');

/// A paired app opened on the project `p1` (shared with Ana), as [role] says, with [roster]
/// as its members and the instance's [everyone].
Future<AppHarness> _project1(
  PatrolTester $, {
  Role role = Role.owner,
  User? me,
  List<ProjectMember>? roster,
  List<User>? everyone,
  int apiVersion = apiVersionMembers,
  ProjectKind kind = ProjectKind.dir,
}) async {
  final harness = AppHarness(
    projects: [
      aProject('inbox', kind: ProjectKind.inbox),
      aProject('p1', kind: kind, role: role, shared: true),
    ],
    lastView: const ProjectView(_project),
    apiVersion: apiVersion,
    me: me ?? aUser(),
  );
  registerFallbackValue(const ProjectId('p'));
  registerFallbackValue(const AddMember(userId: 'u'));
  when(() => harness.api.members(any()))
      .thenAnswer((_) async => roster ?? [aMember('Diego', role: Role.owner), aMember('Ana')]);
  when(() => harness.api.users())
      .thenAnswer((_) async => everyone ?? [aUser(), aUser(name: 'Ana'), aUser(name: 'Bea')]);
  when(() => harness.api.removeMember(any(), any())).thenAnswer((_) async {});
  when(() => harness.api.addMember(any(), any())).thenAnswer((_) async => aMember('Bea'));
  await harness.pump($);
  expect($(ProjectPage), findsOneWidget);
  return harness;
}

Future<void> _open(PatrolTester $) async {
  await $(_members).tap();
  expect($(MembersPage), findsOneWidget);
}

void main() {
  patrolWidgetTest('the owner sees the members, owner first and marked as you', ($) async {
    await _project1($);
    await _open($);

    expect($('Members'), findsWidgets);
    final names = $.tester
        .widgetList<ListTile>(find.byType(ListTile))
        .map((tile) => (tile.title! as Text).data)
        .toList();
    expect(names, ['Diego', 'Ana']);
    expect($('Owner · you'), findsOneWidget);
    expect($('Add a member'), findsOneWidget);
    expect($('Leave project'), findsNothing);
    expect(find.byKey(const ValueKey('remove-u-Ana')), findsOneWidget);
    expect(find.byKey(const ValueKey('remove-u-Diego')), findsNothing);
  });

  patrolWidgetTest('the owner removes an editor after confirming', ($) async {
    final harness = await _project1($);
    await _open($);

    await $(find.byKey(const ValueKey('remove-u-Ana'))).tap();
    expect($('Remove Ana?'), findsOneWidget);
    await $('Cancel').tap();
    verifyNever(() => harness.api.removeMember(any(), any()));

    await $(find.byKey(const ValueKey('remove-u-Ana'))).tap();
    await $(_confirm).tap();
    verify(() => harness.api.removeMember(_project, 'u-Ana')).called(1);
    // The members and the snapshot are read again.
    verify(() => harness.api.members(_project)).called(greaterThan(1));
  });

  patrolWidgetTest('the owner adds someone who is not a member yet', ($) async {
    final harness = await _project1($);
    await _open($);

    await $('Add a member').tap();
    expect(find.byKey(const ValueKey('candidate-u-Bea')), findsOneWidget);
    expect(find.byKey(const ValueKey('candidate-u-Ana')), findsNothing);
    expect(find.byKey(const ValueKey('candidate-u-Diego')), findsNothing);
    await $(find.byKey(const ValueKey('candidate-u-Bea'))).tap();

    final added = verify(() => harness.api.addMember(_project, captureAny())).captured.single;
    expect(added, const AddMember(userId: 'u-Bea'));
  });

  patrolWidgetTest('an invited person is marked, and the owner takes the invitation back', (
    $,
  ) async {
    final harness = await _project1(
      $,
      roster: [
        aMember('Diego', role: Role.owner),
        aMember('Ana', pending: true),
      ],
    );
    await _open($);

    expect($('Invited'), findsOneWidget);
    await $(find.byKey(const ValueKey('remove-u-Ana'))).tap();
    expect($('Take back the invitation to Ana?'), findsOneWidget);
    await $(_confirm).tap();
    verify(() => harness.api.removeMember(_project, 'u-Ana')).called(1);
  });

  patrolWidgetTest('with nobody to add, the sheet says so and the admin may invite', ($) async {
    await _project1(
      $,
      me: aUser(isAdmin: true),
      everyone: [
        aUser(isAdmin: true),
        aUser(name: 'Ana'),
      ],
    );
    await _open($);

    await $('Add a member').tap();
    expect($('There is nobody else on this server to share with.'), findsOneWidget);
    await $(const Key('nobody-invite')).tap();
    expect($(InvitePage), findsOneWidget);
  });

  patrolWidgetTest('with nobody to add, someone who is not the admin cannot invite', ($) async {
    await _project1(
      $,
      everyone: [
        aUser(),
        aUser(name: 'Ana'),
      ],
    );
    await _open($);

    await $('Add a member').tap();
    expect(find.byKey(const Key('nobody')), findsOneWidget);
    expect(find.byKey(const Key('nobody-invite')), findsNothing);
  });

  patrolWidgetTest('a key that the invitee already has is said with their name', ($) async {
    final harness = await _project1($);
    when(() => harness.api.addMember(any(), any())).thenThrow(
      apiFailure(
        NudoApiExceptionKind.conflict,
        body: const ErrorBody(code: 'key_taken', error: 'a project with the key p1 exists'),
      ),
    );
    await _open($);

    await $('Add a member').tap();
    await $(find.byKey(const ValueKey('candidate-u-Bea'))).tap();

    expect($('Bea already has a project with the key p1.'), findsOneWidget);
  });

  patrolWidgetTest('another failure of a write shows the message of the server', ($) async {
    final harness = await _project1($);
    when(() => harness.api.removeMember(any(), any())).thenThrow(
      apiFailure(
        NudoApiExceptionKind.forbidden,
        body: const ErrorBody(code: 'forbidden', error: 'only the owner may'),
      ),
    );
    await _open($);

    await $(find.byKey(const ValueKey('remove-u-Ana'))).tap();
    await $(_confirm).tap();

    expect($('You are not allowed to do this'), findsOneWidget);
  });

  patrolWidgetTest('an editor sees the members and can only leave, going to Today', ($) async {
    final harness = await _project1(
      $,
      role: Role.editor,
      me: aUser(name: 'Ana'),
      roster: [
        aMember('Diego', role: Role.owner),
        aMember('Ana'),
      ],
    );
    await _open($);

    expect($('Diego'), findsOneWidget);
    expect($('Owner'), findsOneWidget);
    expect($('you'), findsOneWidget);
    expect($('Add a member'), findsNothing);
    expect(find.byIcon(Icons.person_remove_outlined), findsNothing);

    await $('Leave project').tap();
    expect($('Leave this project?'), findsOneWidget);
    await $('Cancel').tap();
    verifyNever(() => harness.api.removeMember(any(), any()));

    await $('Leave project').tap();
    await $(_confirm).tap();
    verify(() => harness.api.removeMember(_project, 'u-Ana')).called(1);
    expect($(TodayPage), findsOneWidget);
    expect($(MembersPage).exists, isFalse);
  });

  patrolWidgetTest('losing the project while the page is open goes to Today', ($) async {
    final harness = await _project1($);
    await _open($);

    when(() => harness.api.projects(any()))
        .thenAnswer((_) async => [aProject('inbox', kind: ProjectKind.inbox)]);
    harness.events.add(const LiveChanged());
    await $.pumpAndSettle(duration: const Duration(seconds: 2));

    expect($(TodayPage), findsOneWidget);
    expect($(MembersPage).exists, isFalse);
    expect($(ProjectPage).exists, isFalse);
  });

  patrolWidgetTest('a server below level 22 has no members action', ($) async {
    await _project1($, apiVersion: apiVersionMembers - 1);

    expect(_members, findsNothing);
  });

  patrolWidgetTest('the inbox has no members action', ($) async {
    final harness = AppHarness(
      projects: [
        aProject('inbox', kind: ProjectKind.inbox),
        aProject('p1', kind: ProjectKind.inbox),
      ],
      lastView: const ProjectView(_project),
    );
    await harness.pump($);

    expect($(ProjectPage), findsOneWidget);
    expect(_members, findsNothing);
  });
}
