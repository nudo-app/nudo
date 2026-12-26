import 'package:nudo/domain/label_filter.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

part 'label_filter_provider.g.dart';

/// The [LabelFilter] of every list. It lives only while the app runs: a forgotten filter
/// would hide tasks on opening it.
@Riverpod(keepAlive: true)
class LabelFilterController extends _$LabelFilterController {
  @override
  LabelFilter build() => const LabelFilter();

  void toggle(FilterLabel label) => state = state.toggled(label);

  void remove(String name) => state = state.without(name);

  void edited(String from, FilterLabel to) => state = state.edited(from, to);
}
