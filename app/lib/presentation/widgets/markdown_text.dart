import 'package:auto_route/auto_route.dart';
import 'package:flutter_markdown_plus/flutter_markdown_plus.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/providers/tasks_snapshot.dart';
import 'package:nudo/domain/tasks/task_refs.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/navigation/app_router.dart';
import 'package:nudo/presentation/widgets/task_ref_syntax.dart';
import 'package:nudo/services/link_opener.dart';
import 'package:nudo_api/nudo_api.dart';

/// Opens [url] outside the app, with a notice if nothing can.
Future<void> openLink(BuildContext context, WidgetRef ref, String? url) async {
  final uri = url == null ? null : Uri.tryParse(url);
  if (uri == null) return;
  final messenger = ScaffoldMessenger.of(context);
  final message = context.t.errors.generic;
  final opened = await ref.read(linkOpenerProvider)(uri);
  if (!opened) {
    messenger
      ..hideCurrentSnackBar()
      ..showSnackBar(SnackBar(content: Text(message)));
  }
}

/// Markdown written by anyone with access to the task (notes and comments), selectable, with
/// its links opened in the browser. The short id of another loaded task opens that task.
/// Images are not loaded: each shows as a link.
class MarkdownText extends ConsumerWidget {
  const MarkdownText(this.data, {super.key, required this.task});

  final String data;

  /// The task the text belongs to, whose own short id is not a link.
  final TaskId task;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    // Only rebuilt when the links of this text change, not with every change of a task.
    final refs = shortIdsIn(data).isEmpty
        ? const TaskRefs()
        : ref.watch(
            tasksSnapshotProvider.select(
              (snapshot) => taskRefs(data, snapshot.value?.tasks ?? const [], task),
            ),
          );

    void tap(String? href) {
      final linked = href == null ? null : linkedTask(href, refs);
      if (linked == null) {
        openLink(context, ref, href);
      } else {
        context.router.push(TaskDetailRoute(taskId: linked.value));
      }
    }

    return MarkdownBody(
      // It does not parse the text again when only the syntaxes change.
      key: ValueKey(refs),
      data: data,
      selectable: true,
      inlineSyntaxes: taskRefSyntaxes(refs),
      styleSheet: _styleSheet(Theme.of(context)),
      // The default menu is that of `package:flutter/material.dart`, which needs its own
      // MaterialLocalizations; the app provides those of `material_ui`, as a TextField's.
      contextMenuBuilder: (context, editableTextState) =>
          AdaptiveTextSelectionToolbar.editableText(editableTextState: editableTextState),
      onTapLink: (text, href, title) => tap(href),
      // Never loaded on its own: in a shared project the address is what another member
      // wrote, and fetching it tells that server who reads the task, when and from where.
      imageBuilder: (uri, title, alt) => _ImageLink(
        text: alt == null || alt.isEmpty ? '$uri' : alt,
        onTap: () => openLink(context, ref, '$uri'),
      ),
    );
  }
}

/// An image of the text: its alternative text, which opens it in the browser.
class _ImageLink extends StatelessWidget {
  const _ImageLink({required this.text, required this.onTap});

  final String text;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final color = Theme.of(context).colorScheme.primary;
    return Semantics(
      link: true,
      child: InkWell(
        key: const Key('markdown-image'),
        onTap: onTap,
        child: Row(
          mainAxisSize: MainAxisSize.min,
          children: [
            Icon(Icons.image_outlined, size: 18, color: color),
            const SizedBox(width: 6),
            Flexible(
              child: Text(
                text,
                style: Theme.of(context).textTheme.bodyMedium?.copyWith(color: color),
              ),
            ),
          ],
        ),
      ),
    );
  }
}

/// The Markdown styles, from the app theme. [MarkdownBody] reads the theme of
/// `package:flutter/material.dart`, which the app does not set (it uses `material_ui`), so
/// without this the text would be drawn with the default light theme: dark text on the
/// dark surface.
MarkdownStyleSheet _styleSheet(ThemeData theme) {
  final scheme = theme.colorScheme;
  final text = theme.textTheme;
  final body = text.bodyMedium!.copyWith(color: scheme.onSurface);
  return MarkdownStyleSheet(
    // The colour alone, so that a link keeps the font of what it is in, also in code.
    a: TextStyle(color: scheme.primary),
    p: body,
    pPadding: EdgeInsets.zero,
    code: body.copyWith(
      color: scheme.onSurfaceVariant,
      backgroundColor: scheme.surfaceContainerHighest,
      fontFamily: 'monospace', // i18n-ignore: a font family, not text
      fontSize: body.fontSize! * 0.85,
    ),
    h1: text.headlineSmall?.copyWith(color: scheme.onSurface),
    h1Padding: EdgeInsets.zero,
    h2: text.titleLarge?.copyWith(color: scheme.onSurface),
    h2Padding: EdgeInsets.zero,
    h3: text.titleMedium?.copyWith(color: scheme.onSurface),
    h3Padding: EdgeInsets.zero,
    h4: text.bodyLarge?.copyWith(color: scheme.onSurface),
    h4Padding: EdgeInsets.zero,
    h5: text.bodyLarge?.copyWith(color: scheme.onSurface),
    h5Padding: EdgeInsets.zero,
    h6: text.bodyLarge?.copyWith(color: scheme.onSurface),
    h6Padding: EdgeInsets.zero,
    em: const TextStyle(fontStyle: FontStyle.italic),
    strong: const TextStyle(fontWeight: FontWeight.bold),
    del: const TextStyle(decoration: TextDecoration.lineThrough),
    blockquote: body.copyWith(color: scheme.onSurfaceVariant),
    img: body,
    checkbox: body.copyWith(color: scheme.primary),
    blockSpacing: 8,
    listIndent: 24,
    listBullet: body,
    listBulletPadding: const EdgeInsets.only(right: 4),
    tableHead: body.copyWith(fontWeight: FontWeight.w600),
    tableBody: body,
    tableHeadAlign: TextAlign.center,
    tablePadding: const EdgeInsets.only(bottom: 4),
    tableBorder: TableBorder.all(color: scheme.outlineVariant),
    tableColumnWidth: const FlexColumnWidth(),
    tableCellsPadding: const EdgeInsets.fromLTRB(16, 8, 16, 8),
    tableCellsDecoration: const BoxDecoration(),
    blockquotePadding: const EdgeInsets.symmetric(horizontal: 12, vertical: 4),
    blockquoteDecoration: BoxDecoration(
      color: scheme.surfaceContainerHighest,
      borderRadius: BorderRadius.circular(3),
      border: Border(left: BorderSide(color: scheme.primary, width: 3)),
    ),
    codeblockPadding: const EdgeInsets.all(8),
    codeblockDecoration: BoxDecoration(
      color: scheme.surfaceContainerHighest,
      borderRadius: BorderRadius.circular(4),
    ),
    horizontalRuleDecoration: BoxDecoration(
      border: Border(top: BorderSide(width: 1, color: scheme.outlineVariant)),
    ),
  );
}
