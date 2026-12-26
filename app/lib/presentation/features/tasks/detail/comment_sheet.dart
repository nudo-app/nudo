import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/providers/app_settings_provider.dart';
import 'package:nudo/domain/providers/app_startup_provider.dart';
import 'package:nudo/domain/providers/me_provider.dart';
import 'package:nudo/domain/tasks/comments.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/tasks/detail/comment_drafts.dart';
import 'package:nudo/presentation/features/tasks/detail/comment_notice.dart';
import 'package:nudo/presentation/features/tasks/detail/task_detail_controller.dart';
import 'package:nudo/presentation/l10n/error_message.dart';
import 'package:nudo_api/nudo_api.dart';

/// Opens the sheet that writes a comment on [task] or a reply to its comment [replyTo], or
/// that edits its comment [edit].
Future<void> showCommentSheet(
  BuildContext context, {
  required Task task,
  Comment? replyTo,
  Comment? edit,
}) {
  return showModalBottomSheet<void>(
    context: context,
    isScrollControlled: true,
    showDragHandle: true,
    builder: (context) => CommentSheet(task: task, replyTo: replyTo, edit: edit),
  );
}

/// A multiline field and its Send (or Save) button. Closing the sheet keeps what was written
/// in [CommentDrafts]; a send that fails leaves it open, with the text and the reason. An
/// edit says so when its comment is changed or deleted elsewhere.
class CommentSheet extends ConsumerStatefulWidget {
  const CommentSheet({super.key, required this.task, this.replyTo, this.edit});

  /// The task and the comment answered or edited as they were when the sheet opened.
  final Task task;
  final Comment? replyTo;
  final Comment? edit;

  @override
  ConsumerState<CommentSheet> createState() => _CommentSheetState();
}

class _CommentSheetState extends ConsumerState<CommentSheet> {
  late final CommentTarget _target = (
    task: widget.task.id,
    replyTo: widget.replyTo?.id,
    edit: widget.edit?.id,
  );
  late final _text = TextEditingController(
    text:
        ref.read(commentDraftsProvider)[_target]?.text ??
        _edited(_task(ref.read(taskDetailControllerProvider(widget.task.id))))?.bodyMd,
  );

  /// The task as it is now, or as it was when the sheet opened.
  Task _task(AsyncValue<Task> read) => read.value ?? widget.task;

  /// The comment being edited as [task] has it, `null` if it was deleted.
  Comment? _edited(Task task) => task.comments.where((c) => c.id == _target.edit).firstOrNull;

  @override
  void dispose() {
    _text.dispose();
    super.dispose();
  }

  Future<void> _send(Task task) async {
    final drafts = ref.read(commentDraftsProvider.notifier);
    final author = commentAuthor(
      ref.read(appSettingsControllerProvider).value?.commentName ?? '',
      ref.read(meProvider).value,
    );
    // A send that ends once this pairing is gone says nothing.
    final startup = ref.read(appStartupProvider.notifier);
    final pairing = ref.read(appStartupProvider).value?.pairing;
    // The sheet may be closed by the time the server answers: these belong to the app.
    final messenger = ScaffoldMessenger.of(context);
    final t = context.t;
    final notice = _target.edit == null
        ? commentNotice(t, task, replyTo: _target.replyTo)
        : t.tasks.commentEdited;
    void show(String text) {
      if (!startup.holds(pairing)) return;
      messenger
        ..hideCurrentSnackBar()
        ..showSnackBar(SnackBar(content: Text(text)));
    }

    try {
      if (await drafts.send(_target, author: author)) show(notice);
    } on Object catch (error) {
      // An open sheet shows the reason itself.
      if (!mounted) show(errorMessage(t, error));
    }
  }

  @override
  Widget build(BuildContext context) {
    final t = context.t;
    final theme = Theme.of(context);
    final provider = commentDraftsProvider.select((drafts) => drafts[_target]);
    // The server has it, whether this sheet sent it or one closed meanwhile.
    ref.listen(provider, (previous, next) {
      final route = ModalRoute.of(context);
      if ((previous?.sending ?? false) && next == null && (route?.isCurrent ?? false)) {
        Navigator.of(context).pop();
      }
    });
    final draft = ref.watch(provider);
    final sending = draft?.sending ?? false;
    final task = _task(ref.watch(taskDetailControllerProvider(widget.task.id)));
    final edited = _edited(task);
    final gone = _target.edit != null && edited == null;
    // A field that was not touched follows the comment.
    ref.listen(taskDetailControllerProvider(widget.task.id), (previous, next) {
      final before = previous?.value;
      final after = next.value;
      if (before == null || after == null || ref.read(provider) != null) return;
      final body = _edited(after)?.bodyMd;
      if (body != null && _text.text == _edited(before)?.bodyMd) _text.text = body;
    });
    // While saving, the reload that brings the new text is not a change made elsewhere.
    final warning = switch (draft) {
      _ when gone => draft == null ? t.tasks.commentGone : t.tasks.commentGoneKeepsText,
      CommentDraft(sending: false, :final base?, :final text, :final sent)
          when edited != null && !{base, text, ...sent}.contains(edited.bodyMd) =>
        t.tasks.commentChanged,
      _ => null,
    };
    final author = widget.replyTo?.author;
    return Padding(
      padding: EdgeInsets.only(bottom: MediaQuery.viewInsetsOf(context).bottom),
      child: SafeArea(
        child: SingleChildScrollView(
          padding: const EdgeInsets.fromLTRB(20, 0, 20, 12),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              Text(switch (author) {
                _ when _target.edit != null => t.tasks.editComment,
                null => t.tasks.comment,
                '' => t.tasks.reply,
                _ => t.tasks.replyTo(author: author),
              }, style: theme.textTheme.titleMedium),
              const SizedBox(height: 8),
              TextField(
                key: const Key('comment-text'),
                controller: _text,
                readOnly: sending,
                autofocus: true,
                textCapitalization: TextCapitalization.sentences,
                minLines: 3,
                maxLines: 8,
                keyboardType: TextInputType.multiline,
                decoration: InputDecoration(hintText: t.tasks.commentHint),
                onChanged: (text) => ref
                    .read(commentDraftsProvider.notifier)
                    .write(_target, text, current: edited?.bodyMd),
              ),
              if (warning != null) ...[
                const SizedBox(height: 8),
                Text(
                  warning,
                  key: const Key('comment-warning'),
                  style: theme.textTheme.bodyMedium?.copyWith(color: theme.colorScheme.error),
                ),
              ],
              if (draft?.failure case final failure?) ...[
                const SizedBox(height: 8),
                Text(
                  errorMessage(t, failure),
                  key: const Key('comment-failure'),
                  style: theme.textTheme.bodyMedium?.copyWith(color: theme.colorScheme.error),
                ),
              ],
              const SizedBox(height: 8),
              Align(
                alignment: Alignment.centerRight,
                child: FilledButton(
                  key: const Key('comment-send'),
                  onPressed: sending || gone || (draft?.text.trim().isEmpty ?? true)
                      ? null
                      : () => _send(task),
                  child: Text(_target.edit == null ? t.tasks.send : t.tasks.save),
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}
