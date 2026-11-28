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
      onTapLink: (text, href, title) => _open(context, href),
    );
  }
}
