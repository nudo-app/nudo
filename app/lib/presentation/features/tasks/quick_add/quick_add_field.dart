import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/providers/today_provider.dart';
import 'package:nudo/domain/tasks/task_writer.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/tasks/due/due_chips.dart';
import 'package:nudo/presentation/l10n/error_message.dart';
import 'package:nudo_api/nudo_api.dart';

/// The field at the foot of a view that adds a task as you type its title. Where the task
/// goes depends on the view, as in the TUI: in a project, to [project]; in Today
/// ([dueToday]), to the inbox and due today on the device's calendar; in the global view
/// (neither), to the inbox.
///
/// Confirming sends it and waits for the server: the field empties at once, stays editable and
/// keeps the focus (so the keyboard never drops), and a second confirmation is ignored until
/// the first answers. If the write fails the text comes back and the reason is
/// shown. An empty title sends nothing and the title is trimmed. There is no date parsing.
class QuickAddField extends ConsumerStatefulWidget {
  const QuickAddField({super.key, this.project, this.dueToday = false});

  /// The project the view shows, or null to use the inbox.
  final ProjectId? project;

  /// Whether the new task is due today.
  final bool dueToday;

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

  @override
  void dispose() {
    _controller.dispose();
    _focus.dispose();
    super.dispose();
  }

  Future<void> _submit() async {
    final title = _controller.text.trim();
    if (title.isEmpty || _sending) return;
    final writer = ref.read(taskWriterProvider.notifier);
    final due = _due(ref.read(todayProvider));
    final sentHasPicked = _hasPicked;
    final sentPicked = _picked;
    final messenger = ScaffoldMessenger.of(context);
    final t = context.t;
    setState(() => _sending = true);
    _controller.clear();
    // Tapping the button takes the focus; give it back before waiting.
    _focus.requestFocus();
    try {
      final project = widget.project ?? await writer.inbox();
      await writer.add(NewTask(projectId: project, title: title, dueDate: due));
      // The chips applied to that task alone: the next one starts from the view's default,
      // unless another chip was tapped while this one was on its way.
      if (mounted && _hasPicked == sentHasPicked && _picked == sentPicked) {
        _hasPicked = false;
        _picked = null;
      }
    } on Object catch (error) {
      // Text typed while it was on its way is never overwritten: the failed title is then
      // offered back by the notice.
      final empty = mounted && _controller.text.isEmpty;
      if (empty) _controller.text = title;
      messenger.showSnackBar(
        SnackBar(
          content: Text(errorMessage(t, error)),
          action: mounted && !empty
              ? SnackBarAction(label: t.tasks.restore, onPressed: () => _restore(title))
              : null,
        ),
      );
    } finally {
      if (mounted) {
        setState(() => _sending = false);
        _focus.requestFocus();
      }
    }
  }

  void _restore(String title) {
    if (!mounted) return;
    _controller.text = title;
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
          const SizedBox(height: 4),
          DueChips(
            today: today,
            selected: _due(today),
            onSelected: (date) => setState(() {
              _picked = date;
              _hasPicked = true;
            }),
          ),
        ],
      ),
    );
  }

  Widget _field(BuildContext context) {
    return TextField(
      key: const Key('quick-add'),
      controller: _controller,
      focusNode: _focus,
      textInputAction: TextInputAction.done,
      // Overriding this keeps the field focused after the keyboard's action.
      onEditingComplete: _submit,
      decoration: InputDecoration(
        hintText: context.t.tasks.placeholder,
        suffixIcon: IconButton(
          key: const Key('quick-add-send'),
          tooltip: context.t.tasks.add,
          icon: const Icon(Icons.add),
          onPressed: _sending ? null : _submit,
        ),
      ),
    );
  }
}
