import 'package:flutter_markdown_plus/flutter_markdown_plus.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/tasks/detail/notes_conflict.dart';
import 'package:nudo/presentation/features/tasks/detail/notes_drafts.dart';
import 'package:nudo/presentation/features/tasks/detail/save_failure.dart';
import 'package:nudo/presentation/features/tasks/detail/task_detail_controller.dart';
import 'package:nudo/services/link_opener.dart';
import 'package:nudo_api/nudo_api.dart';

/// The notes of [task]: shown rendered as Markdown, and edited raw in a multiline field. The
/// pencil, or a tap on the empty text, starts editing; leaving the field saves and renders
/// again. While editing, the text is local state: a reload does not touch it.
///
/// Notes are saved on condition that the server still has the ones the edit started from
/// (ADR 0115). What was written is never thrown away: if the save fails the field stays open
/// with it, and [NotesDrafts] keeps it when the page is closed.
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

  /// Whether the field asks for the focus: not when it opens on its own with a draft.
  var _autofocus = true;

  /// Whether the server refused what is in the field because its notes are others now.
  var _conflict = false;

  /// The notes as they were when editing started, and their hash: only a difference from the
  /// text is a change of the person's, and the hash is the condition of the save, whatever a
  /// reload brought meanwhile.
  var _started = '';
  var _base = '';

  /// What is shown rendered, and its hash. They follow the task only when the task's notes
  /// change, so that the text just saved stays while the task is read again.
  late var _shown = widget.task.notesMd;
  late var _shownHash = widget.task.notesHash;

  @override
  void initState() {
    super.initState();
    final draft = ref.read(notesDraftsProvider)[widget.task.id];
    if (draft != null && !draft.saving) _restore(draft);
  }

  @override
  void didUpdateWidget(NotesSection old) {
    super.didUpdateWidget(old);
    final notes = widget.task.notesMd;
    if (old.task.notesMd == notes) return;
    _shown = notes;
    _shownHash = widget.task.notesHash;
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
      _started = _shown;
      _base = _shownHash;
      _text.text = _started;
      _editing = true;
      _autofocus = true;
    });
  }

  /// Opens the field with what [draft] holds.
  void _restore(NotesDraft draft) {
    _editing = true;
    _autofocus = false;
    _conflict = draft.conflict;
    _started = draft.started;
    _base = draft.base;
    _text.text = draft.text;
  }

  /// Closes the field and discards what it holds.
  void _close() {
    ref.read(notesDraftsProvider.notifier).drop(widget.task.id);
    setState(() {
      _editing = false;
      _conflict = false;
      _text.text = _shown;
    });
  }

  void _onFocus() {
    if (_editing && !_focus.hasFocus) _finish();
  }

  /// Ends the edit: saves it, or only keeps the draft while there is a conflict to solve.
  void _finish() {
    final id = widget.task.id;
    if (_conflict) {
      if (ref.read(taskDetailControllerProvider(id).notifier).deleting) return;
      ref
          .read(notesDraftsProvider.notifier)
          .put(id, NotesDraft(text: _text.text, started: _started, base: _base, conflict: true));
    } else if (_text.text == _started) {
      _close();
    } else {
      _save();
    }
  }

  void _keepMine() {
    // The condition is now on the notes shown under the field, the ones being replaced.
    _started = widget.task.notesMd;
    _base = widget.task.notesHash;
    _save();
  }

  void _useTheirs() {
    _shown = widget.task.notesMd;
    _shownHash = widget.task.notesHash;
    _close();
  }

  Future<void> _save() async {
    final id = widget.task.id;
    // Both are read before the await: the page may be closed by the time it ends.
    final notifier = ref.read(taskDetailControllerProvider(id).notifier);
    final drafts = ref.read(notesDraftsProvider.notifier);
    if (notifier.deleting) return _close();

    final draft = NotesDraft(text: _text.text, started: _started, base: _base, saving: true);
    setState(() {
      _editing = false;
      _conflict = false;
    });
    drafts.put(id, draft);

    Task? saved;
    Object? failure;
    await saveOrShow(context, () async {
      try {
        saved = await notifier.saveNotes(draft.text, base: draft.base);
        return saved != null;
      } on Object catch (error) {
        failure = error;
        rethrow;
      }
    });

    if (saved case final task? when mounted) {
      setState(() {
        _shown = task.notesMd;
        _shownHash = task.notesHash;
        if (!_editing) _text.text = _shown;
      });
    }
    final error = failure;
    if (error == null || notifier.deleting || isTaskGone(error)) {
      drafts.drop(id);
    } else {
      // The field opens with it again, here or on the page that shows the task by now.
      drafts.put(id, draft.failed(conflict: isNotesConflict(error)));
    }
  }

  @override
  Widget build(BuildContext context) {
    final t = context.t;
    final theme = Theme.of(context);
    final provider = notesDraftsProvider.select((drafts) => drafts[widget.task.id]);
    ref.listen(provider, (previous, next) {
      if (next != null && !next.saving && !_editing) setState(() => _restore(next));
    });
    final draft = ref.watch(provider);
    // While the save is on its way the text sent is shown, and it cannot be edited: a second
    // edit would start from notes that are about to change.
    final saving = draft != null && draft.saving;
    final notes = saving ? draft.text : _shown;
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
              if (_editing && !_conflict)
                IconButton(
                  key: const Key('notes-done'),
                  tooltip: t.tasks.doneEditing,
                  icon: const Icon(Icons.check),
                  // A field left open by a failure has no focus to drop.
                  onPressed: () => _focus.hasFocus ? _focus.unfocus() : _finish(),
                )
              else if (!_editing)
                IconButton(
                  key: const Key('notes-edit'),
                  tooltip: t.tasks.editNotes,
                  icon: const Icon(Icons.edit_outlined),
                  onPressed: saving ? null : _edit,
                ),
            ],
          ),
          Padding(
            padding: const EdgeInsets.only(right: 8),
            child: _editing ? _editor(context) : _rendered(context, notes, canEdit: !saving),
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

  /// The field and, in a conflict, the notice above it and the server's notes below it.
  Widget _editor(BuildContext context) {
    final theme = Theme.of(context);
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        if (_conflict) NotesConflict(onKeepMine: _keepMine, onUseTheirs: _useTheirs),
        _field(context.t),
        if (_conflict) ...[
          const SizedBox(height: 16),
          Text(
            context.t.tasks.notesOnServer,
            style: theme.textTheme.labelLarge?.copyWith(color: theme.colorScheme.onSurfaceVariant),
          ),
          const SizedBox(height: 4),
          _markdown(context, widget.task.notesMd, key: const Key('notes-server')),
        ],
      ],
    );
  }

  Widget _field(Translations t) => TextField(
    key: const Key('task-notes'),
    controller: _text,
    focusNode: _focus,
    autofocus: _autofocus,
    textCapitalization: TextCapitalization.sentences,
    minLines: 4,
    maxLines: null,
    keyboardType: TextInputType.multiline,
    decoration: InputDecoration(hintText: t.tasks.notesPlaceholder),
  );

  Widget _rendered(BuildContext context, String notes, {required bool canEdit}) {
    if (notes.trim().isEmpty) {
      return InkWell(
        key: const Key('notes-empty'),
        onTap: canEdit ? _edit : null,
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
    return _markdown(context, notes, key: const Key('notes-rendered'));
  }

  Widget _markdown(BuildContext context, String notes, {required Key key}) {
    return MarkdownBody(
      key: key,
      data: notes,
      selectable: true,
      styleSheet: _styleSheet(Theme.of(context)),
      // The default menu is that of `package:flutter/material.dart`, which needs its own
      // MaterialLocalizations; the app provides those of `material_ui`, as a TextField's.
      contextMenuBuilder: (context, editableTextState) =>
          AdaptiveTextSelectionToolbar.editableText(editableTextState: editableTextState),
      onTapLink: (text, href, title) => _open(context, href),
      // Never loaded on its own: in a shared project the address is what another member
      // wrote, and fetching it tells that server who reads the task, when and from where.
      imageBuilder: (uri, title, alt) => _ImageLink(
        text: alt == null || alt.isEmpty ? '$uri' : alt,
        onTap: () => _open(context, '$uri'),
      ),
    );
  }
}

/// An image of the notes: its text, which opens it in the browser.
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
        key: const Key('notes-image'),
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
