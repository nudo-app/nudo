import 'package:flutter_test/flutter_test.dart';
import 'package:nudo/domain/stage_list.dart';
import 'package:nudo_api/nudo_api.dart';

StageDef _toned(StageTone? tone, [String color = '000000', String id = 'x']) =>
    StageDef(id: id, color: color, tone: tone);

List<String> _ids(List<StageDef> stages) => [for (final stage in stages) stage.id];

final _template = withTemplate(mandatoryStages);

void main() {
  test('the template goes after the stages there are, but for those it has', () {
    expect(_ids(_template), [
      'open',
      'needs-input',
      'planning',
      'ready',
      'in-progress',
      'on-review',
    ]);
    final own = withTone(const StageDef(id: 'ready', name: 'Go', color: ''), StageTone.red);
    final stages = withTemplate([...mandatoryStages, own]);
    expect(_ids(stages), ['open', 'needs-input', 'ready', 'planning', 'in-progress', 'on-review']);
    expect(stages[2], own);
  });

  test('a project with only the mandatory stages takes the template at once', () {
    final change = templateChange(mandatoryStages)!;

    expect(change.stages, _template);
    expect(change.moves, isEmpty);
  });

  test('the template replaces the stages of its own and leaves their tasks without one', () {
    final change = templateChange([...mandatoryStages, _toned(StageTone.red, '000000', 'qa')])!;

    expect(change.stages, _template);
    expect(change.moves, {'qa': null});
    expect(templateChange(_template), isNull);
  });

  test('a new stage takes the first tone nobody has, then the least used', () {
    expect(pickStageTone([_toned(null, '010203')]), StageTone.red);
    expect(pickStageTone([_toned(null, toneColors[StageTone.red]!.dark)]), StageTone.green);
    final used = <StageDef>[];
    for (final expected in toneColors.keys) {
      final tone = pickStageTone(used);
      expect(tone, expected);
      used.add(_toned(tone));
    }
    expect(toneColors.keys.elementAt(6), StageTone.orange);
    expect(toneColors.keys.elementAt(12), StageTone.brightRed);
    expect(pickStageTone(used), StageTone.red);
    used.add(_toned(StageTone.danger));
    expect(pickStageTone(used), StageTone.green);
  });

  test('a new stage never takes a role', () {
    final used = <StageDef>[];
    for (var i = 0; i < 30; i++) {
      final tone = pickStageTone(used);
      expect(roleFallbacks, isNot(contains(tone)));
      used.add(_toned(tone));
    }
  });

  test('a stage is added at the end with its tone and pair, unless it is there', () {
    final stages = added(mandatoryStages, 'qa')!;

    expect(_ids(stages), ['open', 'needs-input', 'qa']);
    // Blue is `open` and red is what `needs-input` stands for.
    expect(stages.last.tone, StageTone.green);
    expect(stages.last.color, toneColors[StageTone.green]!.dark);
    expect(stages.last.colorLight, toneColors[StageTone.green]!.light);
    expect(added(stages, 'qa'), isNull);
  });

  test('open does not move and nothing goes before it', () {
    expect(_ids(movedAfter(_template, 'ready', 'open')).take(3), ['open', 'ready', 'needs-input']);
    expect(_ids(movedAfter(_template, 'ready', null)).take(3), ['open', 'ready', 'needs-input']);
    expect(_ids(movedAfter(_template, 'needs-input', 'on-review')).last, 'needs-input');
    // Where it was already.
    expect(movedAfter(_template, 'needs-input', null), same(_template));
    expect(movedAfter(_template, 'needs-input', 'open'), same(_template));
    expect(movedAfter(_template, 'ready', 'planning'), same(_template));
    expect(movedAfter(_template, 'open', 'ready'), same(_template));
    expect(movedAfter(_template, 'gone', 'ready'), same(_template));
    expect(movedAfter(_template, 'ready', 'gone'), same(_template));
  });

  test('an edit and a removal leave the other stages as they are', () {
    final renamed = edited(_template, 'planning', (stage) => stage.copyWith(name: 'Plan'));

    expect(renamed[2].name, 'Plan');
    expect(renamed[2].blink, isTrue);
    expect([...renamed]..removeAt(2), [..._template]..removeAt(2));
    expect(_ids(without(_template, 'planning')), isNot(contains('planning')));
    expect(without(_template, 'planning'), hasLength(_template.length - 1));
  });

  test('a pair drops the tone and a tone brings its pair', () {
    final paired = withPair(_template.first, extraStageColors.first);

    expect(paired.tone, isNull);
    expect((dark: paired.color, light: paired.colorLight), extraStageColors.first);
    expect(withTone(paired, StageTone.blue), _template.first);
  });

  test('no two swatches of the picker look the same', () {
    final pairs = [...toneColors.values, ...extraStageColors];
    expect({for (final pair in pairs) pair.dark}, hasLength(36));
    expect({for (final pair in pairs) pair.light}, hasLength(36));
  });

  test('a stage id is lowercase letters, digits and hyphens, up to 32', () {
    for (final id in ['qa', 'on-review-2', 'a' * 32]) {
      expect(isStageId(id), isTrue, reason: id);
    }
    for (final id in ['', 'QA', 'a b', '-a', 'a-', 'a--b', 'ñ', 'unknown', 'a' * 33]) {
      expect(isStageId(id), isFalse, reason: id);
    }
  });
}
