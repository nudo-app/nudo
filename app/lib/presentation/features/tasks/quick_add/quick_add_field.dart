import 'package:flutter/foundation.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/providers/today_provider.dart';
import 'package:nudo/domain/tasks/due_text.dart';
import 'package:nudo/domain/tasks/task_writer.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/tasks/due/due_chips.dart';
import 'package:nudo/presentation/features/tasks/labels/label_sheet.dart';
import 'package:nudo/presentation/l10n/error_message.dart';
import 'package:nudo_api/nudo_api.dart';

/// The field that adds a task as you type its title, in the sheet a view's add button opens. Where the task
/// goes depends on the view, as in the TUI: in a project, to [project]; in Today
/// ([dueToday]), to the inbox and due today on the device's calendar; in the global view
/// (neither), to the inbox. With [parent], it adds subtasks of that task, in [project] and
/// with no date unless a chip picks one.
///
/// Confirming sends it and waits for the server: the field empties at once, stays editable and
/// keeps the focus (so the keyboard never drops), and a second confirmation is ignored until
/// the first answers. If the write fails the text comes back and the reason is
/// shown. An empty title sends nothing and the title is trimmed.
///
/// A trailing `@date` in the text (see [splitDue]) is the date of the task and wins over the
/// chips, whose matching one shows as chosen; tapping a chip takes it off the text, so the last
/// gesture wins. One that is not understood stops the add and says so.
class QuickAddField extends ConsumerStatefulWidget {
  const QuickAddField({super.key, this.project, this.dueToday = false, this.parent});

  /// The project the view shows, or null to use the inbox.
  final ProjectId? project;

  /// Whether the new task is due today.
  final bool dueToday;

  /// The task the new ones go under, as its subtasks.
  final TaskId? parent;

  @override
  ConsumerState<QuickAddField> createState() => _QuickAddFieldState();
}

class _QuickAddFieldState extends ConsumerState<QuickAddField> {
  final _controller = TextEditingController();
  final _focus = FocusNode();
  var _sending = false;

  /// The date chosen with the chips; until one is chosen, the view's own default.
  LocalDate? _picked;
  var _hasPicked = false;

  LocalDate? _due(LocalDate today) => _hasPicked ? _picked : (widget.dueToday ? today : null);

  /// The labels chosen for the next task, by name (a name with no label creates it). Like the
  /// date, they stay until a task is added with them.
  var _labels = <String>[];

  /// Why the last add failed, shown under the field (the sheet covers the page's notices),
  /// with the text it offers back when another was typed meanwhile.
  ({String message, String? restore})? _failure;

  @override
  void dispose() {
    _controller.dispose();
    _focus.dispose();
    super.dispose();
  }

  /// The `@date` written in the text, if it is one.
  LocalDate? _written(LocalDate today) => switch (splitDue(_controller.text, today)) {
    TitleAndDue(:final due) => due,
    UnrecognizedDue() => null,
  };

  void _pick(LocalDate? date, LocalDate today) {
    if (splitDue(_controller.text, today) case TitleAndDue(:final title, due: _?)) {
      _controller.value = TextEditingValue(
        text: title,
        selection: TextSelection.collapsed(offset: title.length),
      );
    }
    setState(() {
      _picked = date;
      _hasPicked = true;
    });
  }

  /// Shows why [text] is not sent. It stays in the field.
  void _refuse(String message) {
    setState(() => _failure = (message: message, restore: null));
    _focus.requestFocus();
  }

  Future<void> _submit() async {
    final text = _controller.text.trim();
    if (text.isEmpty || _sending) return;
    final writer = ref.read(taskWriterProvider.notifier);
    final today = ref.read(todayProvider);
    final errors = context.t.errors.reason;
    final String title;
    final LocalDate? due;
    switch (splitDue(text, today)) {
      case UnrecognizedDue(:final word):
        return _refuse(errors.unrecognizedDate(input: word));
      case TitleAndDue(title: '', due: _):
        return _refuse(errors.titleEmpty);
      case TitleAndDue(title: final written, due: final date):
        title = written;
        due = date ?? _due(today);
    }
    final sentHasPicked = _hasPicked;
    final sentPicked = _picked;
    final t = context.t;
    final labels = _labels;
    setState(() {
      _sending = true;
      _failure = null;
    });
    _controller.clear();
    // Tapping the button takes the focus; give it back before waiting.
    _focus.requestFocus();
    try {
      final project = widget.project ?? await writer.inbox();
      await writer.add(
        NewTask(
          projectId: project,
          title: title,
          dueDate: due,
          labels: labels,
          parentId: widget.parent,
        ),
      );
      // The chips and labels applied to that task alone: the next one starts from the view's
      // default, unless another was chosen while this one was on its way.
      if (mounted && _hasPicked == sentHasPicked && _picked == sentPicked) {
        _hasPicked = false;
        _picked = null;
      }
      if (mounted && listEquals(_labels, labels)) setState(() => _labels = []);
    } on Object catch (error) {
      // Text typed while it was on its way is never overwritten: the failed title is then
      // offered back under the field, with its `@date`. The date and the labels were not reset, so they are still
      // chosen.
      if (!mounted) return;
      final empty = _controller.text.isEmpty;
      if (empty) _controller.text = text;
      setState(() => _failure = (message: errorMessage(t, error), restore: empty ? null : text));
    } finally {
      if (mounted) {
        setState(() => _sending = false);
        _focus.requestFocus();
      }
    }
  }

  /// Opens the sheet for the project the task will go to. Nothing is sent from it: the names
  /// go with the task.
  Future<void> _pickLabels() async {
    final writer = ref.read(taskWriterProvider.notifier);
    final messenger = ScaffoldMessenger.of(context);
    final t = context.t;
    final ProjectId project;
    try {
      project = widget.project ?? await writer.inbox();
    } on Object catch (error) {
      messenger.showSnackBar(SnackBar(content: Text(errorMessage(t, error))));
      return;
    }
    if (!mounted) return;
    await showLabelSheet(
      context,
      project: project,
      selected: _labels,
      onChange: (name, checked) async {
        setState(() {
          _labels = [
            for (final label in _labels)
              if (label != name) label,
            if (checked) name,
          ];
        });
      },
    );
    if (mounted) _focus.requestFocus();
  }

  void _restore(String text) {
    setState(() => _failure = null);
    _controller.text = text;
    _focus.requestFocus();
  }

  @override
  Widget build(BuildContext context) {
    final today = ref.watch(todayProvider);
    return Padding(
      padding: const EdgeInsets.fromLTRB(16, 8, 16, 8),
      child: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          _field(context),
          if (_failure case final failure?) _failureLine(context, failure),
          const SizedBox(height: 4),
          ValueListenableBuilder(
            valueListenable: _controller,
            builder: (context, _, _) => DueChips(
              today: today,
              selected: _written(today) ?? _due(today),
              onSelected: (date) => _pick(date, today),
            ),
          ),
        ],
      ),
    );
  }

  Widget _failureLine(BuildContext context, ({String message, String? restore}) failure) {
    final restore = failure.restore;
    return Row(
      children: [
        Expanded(
          child: Text(
            failure.message,
            key: const Key('quick-add-failure'),
            style: TextStyle(color: Theme.of(context).colorScheme.error),
          ),
        ),
        if (restore != null)
          TextButton(onPressed: () => _restore(restore), child: Text(context.t.tasks.restore)),
      ],
    );
  }

  Widget _field(BuildContext context) {
    return TextField(
      key: const Key('quick-add'),
      controller: _controller,
      focusNode: _focus,
      autofocus: true,
      textCapitalization: TextCapitalization.sentences,
      textInputAction: TextInputAction.done,
      // Overriding this keeps the field focused after the keyboard's action.
      onEditingComplete: _submit,
      decoration: InputDecoration(
        hintText: widget.parent == null ? context.t.tasks.placeholder : context.t.tasks.addSubtask,
        suffixIcon: Row(
          mainAxisSize: MainAxisSize.min,
          children: [
            IconButton(
              key: const Key('quick-add-labels'),
              tooltip: context.t.tasks.labels,
              icon: Badge(
                isLabelVisible: _labels.isNotEmpty,
                label: Text('${_labels.length}'),
                child: const Icon(Icons.label_outline),
              ),
              onPressed: _pickLabels,
            ),
            IconButton(
              key: const Key('quick-add-send'),
              tooltip: context.t.tasks.add,
              icon: const Icon(Icons.add),
              onPressed: _sending ? null : _submit,
            ),
          ],
        ),
      ),
    );
  }
}
