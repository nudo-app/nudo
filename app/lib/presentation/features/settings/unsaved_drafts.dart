import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:nudo/presentation/features/tasks/detail/comment_drafts.dart';
import 'package:nudo/presentation/features/tasks/detail/notes_drafts.dart';
import 'package:nudo/presentation/features/tasks/detail/title_drafts.dart';

/// Whether something written is not on the server yet: leaving it would lose it.
bool hasUnsavedDrafts(WidgetRef ref) =>
    ref.read(notesDraftsProvider).isNotEmpty ||
    ref.read(titleDraftsProvider).isNotEmpty ||
    ref.read(commentDraftsProvider).isNotEmpty;
