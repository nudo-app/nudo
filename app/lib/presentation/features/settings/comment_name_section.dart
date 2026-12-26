import 'dart:async';

import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/app_settings.dart';
import 'package:nudo/domain/providers/app_settings_provider.dart';
import 'package:nudo/domain/providers/me_provider.dart';
import 'package:nudo/domain/tasks/comments.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/settings/section_title.dart';

/// The name that signs what is written on this device, saved as it is typed. Empty shows the
/// one that signs then, the account's, if it has one that says who it is.
class CommentNameSection extends ConsumerStatefulWidget {
  const CommentNameSection({super.key});

  @override
  ConsumerState<CommentNameSection> createState() => _CommentNameSectionState();
}

class _CommentNameSectionState extends ConsumerState<CommentNameSection> {
  late final _name = TextEditingController(
    text: ref.read(appSettingsControllerProvider).value?.commentName,
  );

  @override
  void dispose() {
    _name.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final t = context.t.settings;
    final fallback = defaultAuthor(ref.watch(meProvider).value);
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        SectionTitle(t.commentName),
        Padding(
          padding: const EdgeInsets.symmetric(horizontal: 16),
          child: TextField(
            key: const Key('comment-name'),
            controller: _name,
            textCapitalization: TextCapitalization.words,
            inputFormatters: [
              FilteringTextInputFormatter.deny(commentNameForbidden),
              const _CodePointLimit(maxCommentNameChars),
            ],
            decoration: InputDecoration(
              hintText: fallback.isEmpty ? null : fallback,
              helperText: t.commentNameHelp,
              helperMaxLines: 3,
            ),
            onChanged: (name) =>
                unawaited(ref.read(appSettingsControllerProvider.notifier).setCommentName(name)),
          ),
        ),
      ],
    );
  }
}

/// Cuts a text to [max] code points, which is how the server counts: the limit of a
/// [TextField] counts what is seen, and an emoji can be several.
class _CodePointLimit extends TextInputFormatter {
  const _CodePointLimit(this.max);

  final int max;

  @override
  TextEditingValue formatEditUpdate(TextEditingValue oldValue, TextEditingValue newValue) {
    final text = newValue.text;
    if (text.runes.length <= max) return newValue;
    // What goes is the end of what came in, before the cursor: never what was after it.
    final cursor = newValue.selection.isValid ? newValue.selection.end : text.length;
    final after = text.substring(cursor);
    final room = max - after.runes.length;
    if (room < 0) return oldValue;
    final before = String.fromCharCodes(text.substring(0, cursor).runes.take(room));
    return TextEditingValue(
      text: '$before$after',
      selection: TextSelection.collapsed(offset: before.length),
    );
  }
}
