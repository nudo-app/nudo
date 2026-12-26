import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:nudo/domain/label_filter.dart';
import 'package:nudo/domain/providers/app_startup_provider.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

part 'label_filter_provider.g.dart';

/// The [LabelFilter] of every list. It lives only while the app runs, as a forgotten filter
/// would hide tasks on opening it, and is emptied when the pairing changes: the labels are of
/// one server.
@Riverpod(keepAlive: true)
class LabelFilterController extends _$LabelFilterController {
  @override
  LabelFilter build() {
    ref.watch(appStartupProvider.select((session) => session.value?.pairing));
    return const LabelFilter();
  }

  void toggle(FilterLabel label) => state = state.toggled(label);

  void remove(String name) => state = state.without(name);

  void edited(String from, FilterLabel to) => state = state.edited(from, to);
}
