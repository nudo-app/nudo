import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/tasks/detail/save_failure.dart';
import 'package:nudo/presentation/features/tasks/detail/task_detail_controller.dart';
import 'package:nudo_api/nudo_api.dart';

/// The title of [task], edited in place. While the field has the focus it is local state: a
/// reload brings the new title only once the focus leaves. Leaving the field saves it; an
/// empty title is not saved and the text comes back.
class TitleField extends ConsumerStatefulWidget {
  const TitleField({super.key, required this.task});

  final Task task;

  @override
  ConsumerState<TitleField> createState() => _TitleFieldState();
}

class _TitleFieldState extends ConsumerState<TitleField> {
  late final _text = TextEditingController(text: widget.task.title);
  late final _focus = FocusNode()..addListener(_onFocus);

  /// The title as it was when the field got the focus: only a difference from this is a
  /// change of the person's, whatever a reload brought meanwhile.
  var _started = '';

  @override
  void didUpdateWidget(TitleField old) {
    super.didUpdateWidget(old);
    // Only when the task's title changes: while a write is on its way the task still has the
    // old title, and the field keeps what was typed.
    if (old.task.title != widget.task.title && !_focus.hasFocus) _text.text = widget.task.title;
  }

  @override
  void dispose() {
    _focus.dispose();
    _text.dispose();
    super.dispose();
  }

  void _onFocus() {
    if (_focus.hasFocus) {
      _started = widget.task.title;
    } else {
      _save();
    }
  }

  Future<void> _save() async {
    final typed = _text.text.trim();
    if (typed.isEmpty || typed == _started.trim()) {
      // Nothing to save: show what the task has now, which a reload may have changed.
      _text.text = widget.task.title;
      return;
    }
    final notifier = ref.read(taskDetailControllerProvider(widget.task.id).notifier);
    var discarded = false;
    await saveOrShow(context, () async {
      discarded = !await notifier.save(title: _text.text);
      return !discarded;
    });
    // A discarded edit (the task is being deleted) leaves the field with the saved title; a
    // failed write keeps the typed text, which the person can retry.
    if (discarded && mounted) _text.text = widget.task.title;
  }

  @override
  Widget build(BuildContext context) {
    return Padding(
      padding: const EdgeInsets.fromLTRB(20, 8, 20, 8),
      child: TextField(
        key: const Key('task-title'),
        controller: _text,
        focusNode: _focus,
        textCapitalization: TextCapitalization.sentences,
        minLines: 1,
        maxLines: null,
        textInputAction: TextInputAction.done,
        // The title is one line; the keyboard's action leaves the field, which saves.
        onEditingComplete: _focus.unfocus,
        style: Theme.of(context).textTheme.headlineSmall,
        decoration: InputDecoration(hintText: context.t.tasks.title, border: InputBorder.none),
      ),
    );
  }
}
