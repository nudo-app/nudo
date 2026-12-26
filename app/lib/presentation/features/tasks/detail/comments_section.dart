import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:intl/intl.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/providers/me_provider.dart';
import 'package:nudo/domain/providers/today_provider.dart';
import 'package:nudo/domain/tasks/comments.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/tasks/detail/comment_drafts.dart';
import 'package:nudo/presentation/features/tasks/detail/comment_sheet.dart';
import 'package:nudo/presentation/features/tasks/detail/question_options.dart';
import 'package:nudo/presentation/l10n/dates.dart';
import 'package:nudo/presentation/widgets/markdown_text.dart';
import 'package:nudo_api/nudo_api.dart';

/// The comments of [task], oldest first, each reply under the comment it answers.
class CommentsSection extends ConsumerWidget {
  const CommentsSection({super.key, required this.task});

  final Task task;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final t = context.t;
    final theme = Theme.of(context);
    // Read while the page is open, for the author of what is written here.
    ref.watch(meProvider);
    final comments = threadedComments(task);
    final byId = {for (final comment in comments) comment.id: comment};
    return Padding(
      padding: const EdgeInsets.fromLTRB(20, 8, 12, 8),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              Text(
                comments.isEmpty ? t.tasks.comments : '${t.tasks.comments} ${comments.length}',
                style: theme.textTheme.titleSmall?.copyWith(
                  color: theme.colorScheme.onSurfaceVariant,
                  fontWeight: FontWeight.w700,
                ),
              ),
              const Spacer(),
              TextButton.icon(
                key: const Key('comment-add'),
                icon: const Icon(Icons.add_comment_outlined, size: 18),
                label: Text(t.tasks.comment),
                onPressed: () {
                  ref.read(commentDraftsProvider.notifier).adopt(task);
                  showCommentSheet(context, task: task);
                },
              ),
            ],
          ),
          for (final comment in comments)
            _CommentTile(
              key: Key('comment-${comment.id.value}'),
              task: task,
              comment: comment,
              parent: byId[comment.replyTo],
            ),
        ],
      ),
    );
  }
}

/// One comment: who and when, its text, its question and "Reply". A reply has one indent,
/// however deep it is, and says whom it answers.
class _CommentTile extends ConsumerWidget {
  const _CommentTile({super.key, required this.task, required this.comment, this.parent});

  final Task task;
  final Comment comment;

  /// The comment it replies to, if the task still has it.
  final Comment? parent;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final t = context.t;
    final theme = Theme.of(context);
    final muted = theme.textTheme.labelMedium?.copyWith(color: theme.colorScheme.onSurfaceVariant);
    final parent = this.parent;
    return Padding(
      padding: EdgeInsets.only(left: parent == null ? 0 : 24, right: 8, top: 8),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Text(
            [
              if (comment.author.isNotEmpty) comment.author,
              _when(context, ref),
              if (parent != null && parent.author.isNotEmpty)
                t.tasks.replyingTo(author: parent.author),
            ].join(' · '),
            style: muted,
          ),
          const SizedBox(height: 4),
          MarkdownText(comment.bodyMd),
          if (comment.kind == CommentKind.question) QuestionOptions(task: task, question: comment),
          Align(
            alignment: Alignment.centerLeft,
            child: TextButton(
              key: Key('comment-reply-${comment.id.value}'),
              onPressed: () => showCommentSheet(context, task: task, replyTo: comment),
              child: Text(t.tasks.reply),
            ),
          ),
        ],
      ),
    );
  }

  /// The day and time it was written, in the device's time zone.
  String _when(BuildContext context, WidgetRef ref) {
    final today = ref.watch(todayProvider);
    final locale = Localizations.localeOf(context).toString();
    final at = comment.createdAt.toLocal();
    final day = at.year == today.year
        ? relativeDate(context.t, locale, at, DateTime(today.year, today.month, today.day))
        : DateFormat.yMMMd(locale).format(at);
    return '$day ${formatTime(locale, at.hour, at.minute)}';
  }
}
