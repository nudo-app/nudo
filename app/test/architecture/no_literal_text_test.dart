import 'dart:io';

import 'package:analyzer/dart/analysis/utilities.dart';
import 'package:analyzer/dart/ast/ast.dart';
import 'package:analyzer/dart/ast/visitor.dart';
import 'package:flutter_test/flutter_test.dart';

/// ADR 0021: no visible text is written as a literal in the presentation layer;
/// it comes from the slang catalogs. A literal with a letter in it fails this
/// test unless its line says why with `// i18n-ignore: <reason>`.
void main() {
  group('the detector', () {
    test('flags literals with letters, interpolated or not', () {
      final found = literalTexts(_fixture('violations.dart.txt'));
      expect(found.map((f) => f.text), ['Save', 'Hello, ', ' tail', 'one', 'two', 'Ñandú']);
    });

    test('lets through exempt literals', () {
      expect(literalTexts(_fixture('allowed.dart.txt')), isEmpty);
    });

    test('an i18n-ignore without a reason does not count', () {
      expect(literalTexts(_fixture('empty_reason.dart.txt')).map((f) => f.text), ['Oops']);
    });
  });

  test('lib/presentation has no literal text', () {
    final offenders = <String>[];
    for (final file in _presentationFiles()) {
      for (final f in literalTexts(file.readAsStringSync())) {
        offenders.add('${file.path}:${f.line}: "${f.text}"');
      }
    }
    expect(
      offenders,
      isEmpty,
      reason:
          'Move the text to app/assets/i18n, or mark the line '
          '`// i18n-ignore: <reason>`.',
    );
  });
}

String _fixture(String name) => File('test/architecture/fixtures/$name').readAsStringSync();

Iterable<File> _presentationFiles() {
  final generated = RegExp(r'\.(g|gr|freezed)\.dart$');
  return Directory('lib/presentation')
      .listSync(recursive: true)
      .whereType<File>()
      .where((f) => f.path.endsWith('.dart') && !generated.hasMatch(f.path));
}

typedef Literal = ({int line, String text});

final _letter = RegExp(r'\p{L}', unicode: true);
final _ignore = RegExp(r'//\s*i18n-ignore:\s*\S');
const _keyTypes = {'Key', 'ValueKey', 'ObjectKey', 'GlobalKey', 'PageStorageKey'};

/// The string literals of [source] that look like visible text.
List<Literal> literalTexts(String source) {
  final unit = parseString(content: source, throwIfDiagnostics: false).unit;
  final lines = source.split('\n');
  final found = <Literal>[];

  void check(AstNode node, String value) {
    if (!_letter.hasMatch(value) || _isExempt(node)) return;
    final line = unit.lineInfo.getLocation(node.offset).lineNumber;
    if (_ignore.hasMatch(lines[line - 1])) return;
    found.add((line: line, text: value));
  }

  unit.accept(
    _Literals(
      onString: (node) => check(node, node.value),
      onInterpolated: (node) => check(node, node.value),
    ),
  );
  return found;
}

bool _isExempt(AstNode node) {
  for (AstNode? n = node.parent; n != null; n = n.parent) {
    if (n is Directive || n is Annotation) return true;
    if (n is InstanceCreationExpression && _keyTypes.contains(n.constructorName.type.name.lexeme)) {
      return true;
    }
    if (n is MethodInvocation && n.target == null && _keyTypes.contains(n.methodName.name)) {
      return true;
    }
  }
  return false;
}

class _Literals extends RecursiveAstVisitor<void> {
  _Literals({required this.onString, required this.onInterpolated});

  final void Function(SimpleStringLiteral) onString;
  final void Function(InterpolationString) onInterpolated;

  @override
  void visitSimpleStringLiteral(SimpleStringLiteral node) => onString(node);

  @override
  void visitInterpolationString(InterpolationString node) => onInterpolated(node);
}
