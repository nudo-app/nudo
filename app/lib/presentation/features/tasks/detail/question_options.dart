import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/providers/app_settings_provider.dart';
import 'package:nudo/domain/providers/app_startup_provider.dart';
import 'package:nudo/domain/providers/me_provider.dart';
import 'package:nudo/domain/tasks/comments.dart';
import 'package:nudo/domain/tasks/pending_writes_provider.dart';
import 'package:nudo/domain/tasks/stage.dart';
import 'package:nudo/domain/tasks/task_writer.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/tasks/detail/comment_notice.dart';
import 'package:nudo/presentation/l10n/error_message.dart';
import 'package:nudo/presentation/theme/app_theme.dart';
import 'package:nudo_api/nudo_api.dart';

/// The state of [question] and its options. Tapping one only marks it: "Send" sends it,
/// because a reply cannot be taken back here. A question without options is answered with
/// the "Reply" of its comment.
class QuestionOptions extends ConsumerStatefulWidget {
  const QuestionOptions({super.key, required this.task, required this.question});

  final Task task;
  final Comment question;

  @override
  ConsumerState<QuestionOptions> createState() => _QuestionOptionsState();
}

class _QuestionOptionsState extends ConsumerState<QuestionOptions> {
  int? _picked;

  /// From the tap on "Send" until the task read again shows the answer, so that it cannot be
  /// sent twice.
  var _sending = false;

  bool get _open => openQuestions(widget.task).any((c) => c.id == widget.question.id);

  @override
  void didUpdateWidget(QuestionOptions old) {
    super.didUpdateWidget(old);
    // Answered or withdrawn: if it opens again (the answer deleted), it starts afresh.
    if (!_open) {
      _picked = null;
      _sending = false;
    }
  }

  Future<void> _send(String option) async {
    final writer = ref.read(taskWriterProvider.notifier);
    final author = commentAuthor(
      ref.read(appSettingsControllerProvider).value?.commentName ?? '',
      ref.read(meProvider).value,
    );
    // A send that ends once this pairing is gone says nothing.
    final startup = ref.read(appStartupProvider.notifier);
    final pairing = ref.read(appStartupProvider).value?.pairing;
    final messenger = ScaffoldMessenger.of(context);
    final t = context.t;
    final task = widget.task;
    final question = widget.question.id;
    var notice = commentNotice(t, task, replyTo: question);
    setState(() => _sending = true);
    try {
      await writer.addComment(
        task.id,
        AddComment(author: author, bodyMd: option, replyTo: question.value),
      );
    } on Object catch (error) {
      notice = errorMessage(t, error);
      if (mounted) setState(() => _sending = false);
    }
    if (!startup.holds(pairing)) return;
    messenger
      ..hideCurrentSnackBar()
      ..showSnackBar(SnackBar(content: Text(notice)));
  }

  @override
  Widget build(BuildContext context) {
    final t = context.t;
    final theme = Theme.of(context);
    final question = widget.question;
    final options = question.options;
    final withdrawn = question.withdrawnAt != null;
    final open = _open;
    final chosen = open || withdrawn ? null : chosenOption(question, widget.task);
    final busy =
        _sending ||
        ref.watch(pendingWritesProvider.select((pending) => pending.contains(widget.task.id)));
    final picked = _picked;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        for (final (index, option) in options.indexed)
          _Option(
            key: Key('option-${question.id.value}-$index'),
            text: option,
            selected: index == (open ? picked : chosen),
            onTap: open && !busy ? () => setState(() => _picked = index) : null,
          ),
        Row(
          children: [
            Expanded(
              child: Text(
                withdrawn
                    ? t.tasks.questionWithdrawn
                    : open
                    ? t.tasks.questionOpen
                    : t.tasks.questionAnswered,
                key: Key('question-state-${question.id.value}'),
                style: theme.textTheme.labelMedium?.copyWith(
                  color: open && !withdrawn
                      ? NudoColors.of(context).warning
                      : theme.colorScheme.onSurfaceVariant,
                ),
              ),
            ),
            if (open && options.isNotEmpty)
              FilledButton(
                key: Key('question-send-${question.id.value}'),
                onPressed: busy || picked == null ? null : () => _send(options[picked]),
                child: Text(t.tasks.send),
              ),
          ],
        ),
      ],
    );
  }
}

class _Option extends StatelessWidget {
  const _Option({super.key, required this.text, required this.selected, required this.onTap});

  final String text;
  final bool selected;

  /// Null when the question takes no answer from the options any more.
  final VoidCallback? onTap;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final scheme = theme.colorScheme;
    return Semantics(
      button: onTap != null,
      selected: selected,
      child: InkWell(
        onTap: onTap,
        child: Padding(
          padding: const EdgeInsets.symmetric(vertical: 8),
          child: Row(
            children: [
              Icon(
                selected ? Icons.radio_button_checked : Icons.radio_button_unchecked,
                size: 20,
                color: selected ? scheme.primary : scheme.onSurfaceVariant,
              ),
              const SizedBox(width: 8),
              Expanded(child: Text(text, style: theme.textTheme.bodyMedium)),
            ],
          ),
        ),
      ),
    );
  }
}
