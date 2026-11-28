import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/app.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/home/home_page.dart';
import 'package:patrol_finders/patrol_finders.dart';

void main() {
  patrolWidgetTest('the app starts on the home page', ($) async {
    await $.pumpWidgetAndSettle(TranslationProvider(child: const ProviderScope(child: NudoApp())));

    expect($(HomePage), findsOneWidget);
    expect($(Scaffold), findsOneWidget);
  });
}
