import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/l10n/project_name.dart';

void main() {
  // The language libraries load lazily: load them outside the fake clock.
  setUpAll(() async {
    await AppLocale.en.build();
    await AppLocale.es.build();
  });

  Future<void> pumpIn(WidgetTester tester, AppLocale locale) async {
    LocaleSettings.setLocaleSync(locale);
    await tester.pumpWidget(
      TranslationProvider(
        child: Builder(
          builder: (context) => MaterialApp(
            locale: TranslationProvider.of(context).flutterLocale,
            supportedLocales: AppLocaleUtils.supportedLocales,
            localizationsDelegates: GlobalMaterialLocalizations.delegates,
            home: Builder(
              builder: (context) => Text(
                projectName(context.t, isInbox: true, name: 'Inbox'),
                textDirection: TextDirection.ltr,
              ),
            ),
          ),
        ),
      ),
    );
  }

  testWidgets('renders in English', (tester) async {
    await pumpIn(tester, AppLocale.en);
    expect(find.text('Inbox'), findsOneWidget);
  });

  testWidgets('renders in Spanish', (tester) async {
    await pumpIn(tester, AppLocale.es);
    expect(find.text('Bandeja de entrada'), findsOneWidget);
  });

  testWidgets('a project that is not the inbox keeps its stored name', (tester) async {
    expect(projectName(AppLocale.es.buildSync(), isInbox: false, name: 'Inbox'), 'Inbox');
  });
}
