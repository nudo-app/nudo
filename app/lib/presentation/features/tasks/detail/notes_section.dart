import 'dart:async';

import 'package:flutter_markdown_plus/flutter_markdown_plus.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/providers/nudo_client_provider.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/tasks/detail/autosaver.dart';
import 'package:nudo/presentation/features/tasks/detail/notes_conflict.dart';
import 'package:nudo/presentation/features/tasks/detail/notes_drafts.dart';
import 'package:nudo/presentation/features/tasks/detail/sent_texts.dart';
import 'package:nudo/presentation/features/tasks/detail/task_detail_controller.dart';
import 'package:nudo/presentation/l10n/error_message.dart';
import 'package:nudo/services/link_opener.dart';
import 'package:nudo_api/nudo_api.dart';

/// The notes of [task]: shown rendered as Markdown, and edited raw in a multiline field. The
/// pencil, or a tap on the empty text, starts editing; leaving the field saves and renders
/// again. While editing, the text is local state: a reload does not touch it. It is also saved
/// when typing pauses (only if the server keeps those saves as one version of the notes) and
/// when the app goes to the background, without ending the edit.
///
/// Notes are saved on condition that the server still has the ones the edit started from
/// (ADR 0115). What was written is never thrown away: if the save fails the field stays open
/// with it, and [NotesDrafts] keeps it when the page is closed.
class NotesSection extends ConsumerStatefulWidget {
  const NotesSection({super.key, required this.task, this.deleting = false});

  final Task task;

  /// Whether the task is being deleted: nothing is saved meanwhile.
  final bool deleting;

  @override
  ConsumerState<NotesSection> createState() => _NotesSectionState();
}

class _NotesSectionState extends ConsumerState<NotesSection> {
  late final _text = TextEditingController(text: widget.task.notesMd);
  late final _focus = FocusNode()..addListener(_onFocus);
  late final _saver = Autosaver(_store, canPause: _canSaveOnPause);
  late final AppLifecycleListener _lifecycle;
  var _editing = false;

  // Read once: a save may end after the page is closed.
  late final TaskDetailController _controller;
  late final NotesDrafts _drafts;
  late final NudoClient _client;
  late ScaffoldMessengerState _messenger;
  late Translations _t;

  /// What the field holds.
  var _typed = '';

  /// Whether a save of this edit has changed the notes: the ones that follow continue it.
  var _continues = false;

  final _sent = SentTexts();

  /// The texts of the saves that failed without saying whether the server applied them, since
  /// the last one that worked. While there is any, what the server has is not known, and
  /// finding one of them there is no conflict: they are of this edit.
  var _lost = <String>{};

  /// Whether the failure of a save has been shown and none has worked since.
  var _warned = false;

  /// Whether the last save found the task gone.
  var _gone = false;

  /// Whether the field asks for the focus: not when it opens on its own with a draft.
  var _autofocus = true;

  /// Whether the server refused what is in the field because its notes are others now.
  var _conflict = false;

  /// The notes as they were when editing started, then the last ones sent, and their hash:
  /// only a difference from the text is a change of the person's, and the hash is the
  /// condition of the save, whatever a reload brought meanwhile.
  var _started = '';
  var _base = '';

  /// What is shown rendered, and its hash. They follow the task only when the task's notes
  /// change, so that the text just saved stays while the task is read again.
  late var _shown = widget.task.notesMd;
  late var _shownHash = widget.task.notesHash;

  @override
  void initState() {
    super.initState();
    _controller = ref.read(taskDetailControllerProvider(widget.task.id).notifier);
    _drafts = ref.read(notesDraftsProvider.notifier);
    _client = ref.read(nudoClientProvider);
    _lifecycle = AppLifecycleListener(onHide: _onHide);
    final draft = ref.read(notesDraftsProvider)[widget.task.id];
    if (draft != null && !draft.saving) _restore(draft);
  }

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    _messenger = ScaffoldMessenger.of(context);
    _t = context.t;
  }

  @override
  void didUpdateWidget(NotesSection old) {
    super.didUpdateWidget(old);
    if (old.deleting != widget.deleting) {
      // A deletion stops the countdown; if it fails, what the field still holds is pending.
      if (widget.deleting) {
        _saver.cancel();
      } else if (_editing && _focus.hasFocus) {
        _saver.poke();
      }
    }
    final notes = widget.task.notesMd;
    if (old.task.notesMd == notes || !_sent.isChange(notes)) return;
    _shown = notes;
    _shownHash = widget.task.notesHash;
    if (!_editing) _text.text = notes;
  }

  @override
  void dispose() {
    _lifecycle.dispose();
    _saver.cancel();
    _focus.dispose();
    _text.dispose();
    super.dispose();
  }

  void _edit() {
    setState(() {
      _started = _shown;
      _base = _shownHash;
      _text.text = _typed = _started;
      _continues = false;
      _lost = {};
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
    _continues = false;
    _lost = {...draft.lost};
    _text.text = _typed = draft.text;
  }

  /// Closes the field and discards what it holds.
  void _close() {
    _saver.cancel();
    _drafts.drop(widget.task.id);
    _lost = {};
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
    // Left while the task is being deleted: the edit is discarded.
    if (_controller.deleting) {
      _close();
    } else if (_conflict) {
      _drafts.put(widget.task.id, _draft());
    } else if (!_unsaved && !_saver.busy) {
      _close();
    } else {
      _leave();
    }
  }

  void _keepMine() {
    // The condition is now on the notes shown under the field, the ones being replaced.
    _started = widget.task.notesMd;
    _base = widget.task.notesHash;
    _continues = false;
    _conflict = false;
    _leave();
  }

  void _useTheirs() {
    _shown = widget.task.notesMd;
    _shownHash = widget.task.notesHash;
    _close();
  }

  NotesDraft _draft({bool saving = false}) => NotesDraft(
    text: _typed,
    started: _started,
    base: _base,
    saving: saving,
    conflict: _conflict,
    lost: _lost,
  );

  bool get _unsaved => _typed != _started || _lost.isNotEmpty;

  /// Closes the field and saves what is missing. Meanwhile the draft shows the text.
  Future<void> _leave() async {
    final id = widget.task.id;
    setState(() => _editing = false);
    _drafts.put(id, _draft(saving: true));
    await _saver.now();
    if (_gone || _controller.deleting || (!_conflict && !_unsaved)) {
      _drafts.drop(id);
      if (mounted) setState(() => _text.text = _shown);
    } else {
      // The field opens with it again, here or on the page that shows the task by now.
      _drafts.put(id, _draft());
    }
  }

  void _onChanged(String text) {
    // The cursor moving is not a change.
    if (text == _typed) return;
    _typed = text;
    if (!_conflict) _saver.poke();
  }

  void _onHide() {
    if (_editing) unawaited(_saver.now());
  }

  /// Whether the server keeps the saves of one edit as one version. An older one would make
  /// a version of each, and push the older notes out of its history.
  Future<bool> _keepsOneVersion() async {
    try {
      await _client.requireApiVersion(apiVersionContinuedNotes);
      return true;
    } on NudoApiException catch (error) {
      if (error.kind == NudoApiExceptionKind.serverTooOld) return false;
      rethrow;
    }
  }

  Future<bool> _canSaveOnPause() async {
    try {
      return await _keepsOneVersion();
    } on Object catch (error) {
      _warn(error);
      return false;
    }
  }

  void _warn(Object error) {
    if (_warned) return;
    _warned = true;
    _messenger
      ..hideCurrentSnackBar()
      ..showSnackBar(SnackBar(content: Text(errorMessage(_t, error))));
  }

  /// Sends the notes typed, if they are a change.
  Future<void> _store() async {
    _gone = false;
    if (_conflict || _controller.deleting || !_unsaved) return;
    var base = _base;
    var sent = _typed;
    Task? saved;
    var theirs = false;
    var written = false;
    final changes = _sent.changes;
    try {
      final continues = _continues && await _keepsOneVersion();
      sent = _typed;
      _sent.sending(sent);
      written = true;
      try {
        saved = await _controller.saveNotes(sent, base: base, continuesEdit: continues);
      } on NudoApiException catch (error) {
        if (!isNotesConflict(error)) rethrow;
        // The server may have the text of a save whose answer was lost.
        final task = await _controller.read().then<Task?>((task) => task, onError: (_) => null);
        if (task == null) rethrow;
        if (task.notesMd == sent) {
          saved = task;
          theirs = true;
        } else if (_lost.contains(task.notesMd)) {
          _continues = false;
          base = task.notesHash;
          saved = await _controller.saveNotes(sent, base: base);
        } else {
          rethrow;
        }
      }
    } on Object catch (error) {
      // Not when the failure came before the notes were sent.
      if (written) {
        _sent.failed(sent);
        if (isResultUnknown(error)) _lost = {..._lost, sent};
      }
      if (_controller.deleting || isTaskGone(error)) {
        _gone = true;
        return;
      }
      if (isNotesConflict(error)) {
        _continues = false;
        _saver.cancel();
        if (mounted) {
          setState(() => _conflict = true);
        } else {
          _conflict = true;
        }
      }
      _warn(error);
      return;
    }
    if (saved == null) return;
    _warned = false;
    _lost = {};
    _started = sent;
    _sent.confirmed(sent);
    _base = saved.notesHash;
    // A save that changes nothing records no version, so there is nothing to continue yet.
    _continues = !theirs && (_continues || saved.notesHash != base);
    // Unless somebody else's notes were read while these were on their way.
    if (_sent.changes == changes) {
      _shown = saved.notesMd;
      _shownHash = saved.notesHash;
    }
    if (mounted) setState(() {});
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
    onChanged: _onChanged,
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
