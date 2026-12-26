import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/providers/me_provider.dart';
import 'package:nudo/domain/tasks/comments.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/tasks/detail/comment_drafts.dart';
import 'package:nudo/presentation/features/tasks/detail/comment_notice.dart';
import 'package:nudo/presentation/features/tasks/detail/task_detail_controller.dart';
import 'package:nudo/presentation/l10n/error_message.dart';
import 'package:nudo_api/nudo_api.dart';

/// Opens the sheet that writes a comment on [task], or a reply to its comment [replyTo].
Future<void> showCommentSheet(BuildContext context, {required Task task, Comment? replyTo}) {
  return showModalBottomSheet<void>(
    context: context,
    isScrollControlled: true,
    showDragHandle: true,
    builder: (context) => CommentSheet(task: task, replyTo: replyTo),
  );
}

/// A multiline field and its Send button. Closing the sheet keeps what was written in
/// [CommentDrafts]; a send that fails leaves it open, with the text and the reason.
class CommentSheet extends ConsumerStatefulWidget {
  const CommentSheet({super.key, required this.task, this.replyTo});

  /// The task and the comment answered as they were when the sheet opened.
  final Task task;
  final Comment? replyTo;

  @override
  ConsumerState<CommentSheet> createState() => _CommentSheetState();
}

class _CommentSheetState extends ConsumerState<CommentSheet> {
  late final CommentTarget _target = (task: widget.task.id, replyTo: widget.replyTo?.id);
  late final _text = TextEditingController(text: ref.read(commentDraftsProvider)[_target]?.text);

  @override
  void dispose() {
    _text.dispose();
    super.dispose();
  }

  Future<void> _send(Task task) async {
    final drafts = ref.read(commentDraftsProvider.notifier);
    final author = defaultAuthor(ref.read(meProvider).value);
    // The sheet may be closed by the time the server answers: these belong to the app.
    final messenger = ScaffoldMessenger.of(context);
    final t = context.t;
    final notice = commentNotice(t, task, replyTo: _target.replyTo);
    void show(String text) => messenger
      ..hideCurrentSnackBar()
      ..showSnackBar(SnackBar(content: Text(text)));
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
    final task = ref.watch(taskDetailControllerProvider(widget.task.id)).value ?? widget.task;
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
                onChanged: (text) => ref.read(commentDraftsProvider.notifier).write(_target, text),
              ),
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
                  onPressed: sending || (draft?.text.trim().isEmpty ?? true)
                      ? null
                      : () => _send(task),
                  child: Text(t.tasks.send),
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}
