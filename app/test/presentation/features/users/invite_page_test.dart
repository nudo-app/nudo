import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo/presentation/features/home/home_page.dart';
import 'package:nudo/presentation/features/users/invite_page.dart';
import 'package:nudo/presentation/widgets/qr_code.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;
import 'package:nudo_api/nudo_api.dart' as api show Pairing;
import 'package:patrol_finders/patrol_finders.dart';

import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';

final _invite = find.byKey(const Key('invite'));
final _name = find.byKey(const Key('invite-name'));
final _intro = find.textContaining('will not see your projects');
final _shareHint = find.textContaining('from its Members');

final _pairing = api.Pairing(code: 'ABCD-EFGH', expiresAt: DateTime.utc(2026, 11, 29, 10));

/// A paired app opened on the home page.
Future<AppHarness> _home(PatrolTester $, {User? me, int apiVersion = apiVersionUsers}) async {
  final harness = AppHarness(me: me, apiVersion: apiVersion);
  registerFallbackValue(const CreateInvitation(name: ''));
  await harness.pump($);
  await $(BackButton).tap();
  expect($(HomePage), findsOneWidget);
  return harness;
}

void main() {
  patrolWidgetTest('the admin invites by name and gets the QR, the code and its expiry', ($) async {
    final harness = await _home($, me: aUser(isAdmin: true));
    when(() => harness.api.inviteUser(any())).thenAnswer((_) async => _pairing);

    await $(_invite).tap();
    expect($(InvitePage), findsOneWidget);
    expect(_intro, findsOneWidget);
    expect(_shareHint, findsNothing);
    await $(_name).enterText('  Ana ');
    await $('Create invitation').tap();

    final captured = verify(() => harness.api.inviteUser(captureAny())).captured.single;
    expect((captured as CreateInvitation).name, 'Ana');
    final qr = $.tester.widget<QrCodeView>(find.byType(QrCodeView));
    expect(qr.data, 'nudo://pair?server=https%3A%2F%2Fnudo.example&code=ABCDEFGH');
    expect(
      PairLink.parse(qr.data),
      const PairLink(server: 'https://nudo.example', code: 'ABCDEFGH'),
    );
    expect($('ABCD-EFGH'), findsOneWidget);
    expect($(RegExp(r'^Valid until .*2026')), findsOneWidget);
    expect($(RegExp('Ana can scan')), findsOneWidget);
    expect(_shareHint, findsOneWidget);
    expect(_intro, findsNothing);

    await $('Another invitation').scrollTo().tap();
    expect(_name, findsOneWidget);
    expect($.tester.widget<TextField>(_name).controller!.text, isEmpty);
  });

  patrolWidgetTest('an empty name is refused before asking the server', ($) async {
    final harness = await _home($, me: aUser(isAdmin: true));

    await $(_invite).tap();
    await $(_name).enterText('   ');
    await $('Create invitation').tap();

    expect($('Type a name.'), findsOneWidget);
    verifyNever(() => harness.api.inviteUser(any()));
  });

  patrolWidgetTest('a name that is taken is said with the typed name, and can be retried', (
    $,
  ) async {
    final harness = await _home($, me: aUser(isAdmin: true));
    when(() => harness.api.inviteUser(any())).thenThrow(
      apiFailure(
        NudoApiExceptionKind.conflict,
        body: const ErrorBody(code: 'name_taken', error: 'there is already a user called Ana'),
      ),
    );

    await $(_invite).tap();
    await $(_name).enterText('Ana');
    await $('Create invitation').tap();

    expect($('There is already someone called Ana.'), findsOneWidget);
    expect($.tester.widget<TextField>(_name).controller!.text, 'Ana');

    when(() => harness.api.inviteUser(any())).thenAnswer((_) async => _pairing);
    await $(_name).enterText('Ana B');
    await $('Create invitation').tap();
    expect(find.byType(QrCodeView), findsOneWidget);
  });

  patrolWidgetTest('other failures show their message', ($) async {
    final harness = await _home($, me: aUser(isAdmin: true));
    when(() => harness.api.inviteUser(any()))
        .thenThrow(apiFailure(NudoApiExceptionKind.unreachable));

    await $(_invite).tap();
    await $(_name).enterText('Ana');
    await $('Create invitation').tap();

    expect(find.byKey(const Key('invite-qr')), findsNothing);
    expect(find.textContaining('reach the server'), findsOneWidget);
  });

  patrolWidgetTest('someone who is not the admin does not see the invite button', ($) async {
    await _home($, me: aUser());

    expect(_invite, findsNothing);
  });

  patrolWidgetTest('a server without users does not offer the invite button', ($) async {
    await _home($, me: aUser(isAdmin: true), apiVersion: 4);

    expect(_invite, findsNothing);
  });

  test('the QR painter draws the finder pattern and repaints only for other data', () {
    final painter = QrPainter(
      data: 'nudo',
      color: const Color(0xFF000000),
      background: const Color(0xFFFFFFFF),
    );

    expect(painter.moduleCount, 21);
    expect(painter.isDark(0, 0), isTrue);
    expect(painter.isDark(1, 1), isFalse);
    expect(painter.isDark(2, 2), isTrue);
    expect(
      painter.shouldRepaint(
        QrPainter(
          data: 'nudo',
          color: const Color(0xFF000000),
          background: const Color(0xFFFFFFFF),
        ),
      ),
      isFalse,
    );
    expect(
      painter.shouldRepaint(
        QrPainter(
          data: 'other',
          color: const Color(0xFF000000),
          background: const Color(0xFFFFFFFF),
        ),
      ),
      isTrue,
    );
  });
}
