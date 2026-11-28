import 'package:material_ui/material_ui.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nudo/presentation/features/tasks/labels/label_chip.dart';

void main() {
  test('the color is read with or without the hash', () {
    expect(parseLabelColor('d93f0b'), const Color(0xFFD93F0B));
    expect(parseLabelColor('#D93F0B'), const Color(0xFFD93F0B));
    expect(parseLabelColor('red'), isNull);
    expect(parseLabelColor(null), isNull);
  });

  test('the text is white or black, whichever contrasts more', () {
    const black = Color(0xFF000000);
    const white = Color(0xFFFFFFFF);
    expect(labelTextColor(parseLabelColor('b60205')!), white);
    expect(labelTextColor(parseLabelColor('fbca04')!), black);
    expect(labelTextColor(parseLabelColor('ffffff')!), black);
    expect(labelTextColor(parseLabelColor('000000')!), white);
  });

  testWidgets('a chip paints its color and its name', (tester) async {
    await tester.pumpWidget(
      const MaterialApp(
        home: LabelChip(name: 'bug', color: 'b60205'),
      ),
    );
    final text = tester.widget<Text>(find.text('bug'));
    expect(text.style?.color, const Color(0xFFFFFFFF));
    final box = tester.widget<DecoratedBox>(find.byType(DecoratedBox).last);
    expect((box.decoration as BoxDecoration).color, const Color(0xFFB60205));
  });
}
