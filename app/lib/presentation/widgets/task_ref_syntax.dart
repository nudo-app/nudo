import 'package:markdown/markdown.dart' as md;
import 'package:nudo/domain/tasks/task_refs.dart';
import 'package:nudo_api/nudo_api.dart';

/// The scheme of the links that open another task of the app.
const _scheme = 'nudo-task'; // i18n-ignore: a URI scheme

/// The end of a written link, whose address is not a URL the text after it is inside of.
final _destination = RegExp(r'\]\([^\s()]*\)'); // i18n-ignore: a pattern

const _anchor = 'a'; // i18n-ignore: an HTML tag
const _href = 'href'; // i18n-ignore: an HTML attribute

/// The text is inside an http(s) URL that did not become a link of its own.
final _insideUrl = RegExp(r'https?://[^\s<>"]*$'); // i18n-ignore: a pattern

/// The task [href] links to, if it is one of those of [refs].
TaskId? linkedTask(String href, TaskRefs refs) {
  for (final id in refs.ids.values) {
    if (href == '$_scheme:${id.value}') return id;
  }
  return null;
}

/// What makes the short ids of [refs] links, in text and in inline code. Code blocks have
/// no inline syntax, and a link already written wins over one inside it.
List<md.InlineSyntax> taskRefSyntaxes(TaskRefs refs) {
  if (refs.ids.isEmpty) return const [];
  // Only hex digits, so they need no escaping.
  final words = refs.ids.keys.join('|');
  final pattern = '(?<![A-Za-z0-9_])(?:$words)(?![A-Za-z0-9_])'; // i18n-ignore: a pattern
  return [_ShortIdSyntax(pattern, refs), _CodeSyntax(RegExp(pattern), refs), _WrittenLinkSyntax()];
}

/// The link of one short id.
class _TaskLink extends md.Element {
  _TaskLink(String short, TaskRefs refs) : super(_anchor, [md.Text(short)]) {
    attributes[_href] = '$_scheme:${refs.ids[short]!.value}';
  }
}

class _ShortIdSyntax extends md.InlineSyntax {
  _ShortIdSyntax(super.pattern, this.refs);

  final TaskRefs refs;

  @override
  bool tryMatch(md.InlineParser parser, [int? startMatchPos]) {
    final start = startMatchPos ?? parser.pos;
    if (pattern.matchAsPrefix(parser.source, start) == null) return false;
    final before = parser.source.substring(0, start).replaceAll(_destination, ' ');
    if (_insideUrl.hasMatch(before)) return false;
    return super.tryMatch(parser, startMatchPos);
  }

  @override
  bool onMatch(md.InlineParser parser, Match match) {
    parser.addNode(_TaskLink(match[0]!, refs));
    return true;
  }
}

/// Inline code with short ids in it: the code, with a link around each.
class _CodeSyntax extends md.CodeSyntax {
  _CodeSyntax(this.ids, this.refs);

  final RegExp ids;
  final TaskRefs refs;

  @override
  bool onMatch(md.InlineParser parser, Match match) {
    final marker = match[1]!.length;
    // As `md.CodeSyntax` reads the content of the span.
    var code = match[0]!.substring(marker, match[0]!.length - marker);
    if (code.trim().isNotEmpty && _isPadded(code)) code = code.substring(1, code.length - 1);
    code = code.replaceAll('\n', ' ');

    final children = <md.Node>[];
    var done = 0;
    for (final id in ids.allMatches(code)) {
      if (_insideUrl.hasMatch(code.substring(0, id.start))) continue;
      if (id.start > done) children.add(md.Text(code.substring(done, id.start)));
      children.add(_TaskLink(id[0]!, refs));
      done = id.end;
    }
    if (children.isEmpty) return super.onMatch(parser, match);
    if (done < code.length) children.add(md.Text(code.substring(done)));
    parser.addNode(md.Element('code', children)); // i18n-ignore: an HTML tag
    return true;
  }

  static bool _isPadded(String code) =>
      (code.startsWith(' ') || code.startsWith('\n')) &&
      (code.endsWith(' ') || code.endsWith('\n'));
}

/// The links written as such, without the task links the parser made inside their text.
class _WrittenLinkSyntax extends md.LinkSyntax {
  @override
  md.Node createNode(
    String destination,
    String? title, {
    required List<md.Node> Function() getChildren,
  }) => super.createNode(destination, title, getChildren: () => _unlinked(getChildren()));

  static List<md.Node> _unlinked(List<md.Node> nodes) => [
    for (final node in nodes)
      if (node is _TaskLink)
        ...node.children!
      else if (node is md.Element && node.children != null)
        md.Element(node.tag, _unlinked(node.children!))..attributes.addAll(node.attributes)
      else
        node,
  ];
}
