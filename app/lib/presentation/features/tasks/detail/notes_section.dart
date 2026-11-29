import 'package:flutter_markdown_plus/flutter_markdown_plus.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/tasks/detail/save_failure.dart';
import 'package:nudo/presentation/features/tasks/detail/task_detail_controller.dart';
import 'package:nudo/services/link_opener.dart';
import 'package:nudo_api/nudo_api.dart';

/// The notes of [task]: shown rendered as Markdown, and edited raw in a multiline field. The
/// pencil, or a tap on the empty text, starts editing; leaving the field saves and renders
/// again. While editing, the text is local state: a reload does not touch it.
class NotesSection extends ConsumerStatefulWidget {
  const NotesSection({super.key, required this.task});

  final Task task;

  @override
  ConsumerState<NotesSection> createState() => _NotesSectionState();
}

class _NotesSectionState extends ConsumerState<NotesSection> {
  late final _text = TextEditingController(text: widget.task.notesMd);
  late final _focus = FocusNode()..addListener(_onFocus);
  var _editing = false;

  /// The notes as they were when editing started: only a difference from this is a change of
  /// the person's, whatever a reload brought meanwhile.
  var _started = '';

  /// What is shown rendered. It follows the task only when the task's notes change, so that
  /// the text just saved stays while the write is on its way (the task reloads with the old
  /// notes until the new ones arrive).
  late var _shown = widget.task.notesMd;

  @override
  void didUpdateWidget(NotesSection old) {
    super.didUpdateWidget(old);
    final notes = widget.task.notesMd;
    if (old.task.notesMd == notes) return;
    _shown = notes;
    if (!_editing) _text.text = notes;
  }

  @override
  void dispose() {
    _focus.dispose();
    _text.dispose();
    super.dispose();
  }

  void _edit() {
    setState(() {
      _started = widget.task.notesMd;
      _text.text = _started;
      _editing = true;
    });
  }

  void _onFocus() {
    if (_editing && !_focus.hasFocus) _finish();
  }

  Future<void> _finish() async {
    final notifier = ref.read(taskDetailControllerProvider(widget.task.id).notifier);
    final notes = _text.text;
    if (notes == _started) {
      // Nothing typed: show what the task has now, which a reload may have changed.
      setState(() {
        _editing = false;
        _shown = widget.task.notesMd;
        _text.text = _shown;
      });
      return;
    }
    setState(() {
      _editing = false;
      _shown = notes;
    });
    final saved = await saveOrShow(context, () => notifier.save(notes: notes));
    if (!saved && mounted) setState(() => _shown = widget.task.notesMd);
  }

  @override
  Widget build(BuildContext context) {
    final t = context.t;
    final theme = Theme.of(context);
    final notes = _shown;
    return Padding(
      padding: const EdgeInsets.fromLTRB(20, 8, 12, 8),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              Text(
                t.tasks.notes,
                style: theme.textTheme.titleSmall?.copyWith(
                  color: theme.colorScheme.onSurfaceVariant,
                  fontWeight: FontWeight.w700,
                ),
              ),
              const Spacer(),
              if (_editing)
                IconButton(
                  key: const Key('notes-done'),
                  tooltip: t.tasks.doneEditing,
                  icon: const Icon(Icons.check),
                  onPressed: _focus.unfocus,
                )
              else
                IconButton(
                  key: const Key('notes-edit'),
                  tooltip: t.tasks.editNotes,
                  icon: const Icon(Icons.edit_outlined),
                  onPressed: _edit,
                ),
            ],
          ),
          Padding(
            padding: const EdgeInsets.only(right: 8),
            child: _editing ? _field(t) : _rendered(context, notes),
          ),
        ],
      ),
    );
  }

  Future<void> _open(BuildContext context, String? href) async {
    final uri = href == null ? null : Uri.tryParse(href);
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

  Widget _field(Translations t) => TextField(
    key: const Key('task-notes'),
    controller: _text,
    focusNode: _focus,
    autofocus: true,
    textCapitalization: TextCapitalization.sentences,
    minLines: 4,
    maxLines: null,
    keyboardType: TextInputType.multiline,
    decoration: InputDecoration(hintText: t.tasks.notesPlaceholder),
  );

  Widget _rendered(BuildContext context, String notes) {
    if (notes.trim().isEmpty) {
      return InkWell(
        key: const Key('notes-empty'),
        onTap: _edit,
        child: Padding(
          padding: const EdgeInsets.symmetric(vertical: 8),
          child: Text(
            context.t.tasks.notesPlaceholder,
            style: Theme.of(context).textTheme.bodyLarge
                ?.copyWith(color: Theme.of(context).colorScheme.onSurfaceVariant),
          ),
        ),
      );
    }
    return MarkdownBody(
      key: const Key('notes-rendered'),
      data: notes,
      selectable: true,
      styleSheet: _styleSheet(Theme.of(context)),
      // The default menu is that of `package:flutter/material.dart`, which needs its own
      // MaterialLocalizations; the app provides those of `material_ui`, as a TextField's.
      contextMenuBuilder: (context, editableTextState) =>
          AdaptiveTextSelectionToolbar.editableText(editableTextState: editableTextState),
      onTapLink: (text, href, title) => _open(context, href),
    );
  }
}

/// The Markdown styles of the notes, from the app theme. [MarkdownBody] reads the theme of
/// `package:flutter/material.dart`, which the app does not set (it uses `material_ui`), so
/// without this the notes would be drawn with the default light theme: dark text on the
/// dark surface.
MarkdownStyleSheet _styleSheet(ThemeData theme) {
  final scheme = theme.colorScheme;
  final text = theme.textTheme;
  final body = text.bodyMedium!.copyWith(color: scheme.onSurface);
  return MarkdownStyleSheet(
    a: body.copyWith(color: scheme.primary),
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
