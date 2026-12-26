import 'package:auto_route/auto_route.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/last_view.dart';
import 'package:nudo/domain/providers/label_filter_provider.dart';
import 'package:nudo/domain/providers/today_provider.dart';
import 'package:nudo/domain/providers/view_settings_provider.dart';
import 'package:nudo/domain/view_settings.dart';
import 'package:nudo/domain/views.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/search/search_button.dart';
import 'package:nudo/presentation/features/tasks/quick_add/quick_add_field.dart';
import 'package:nudo/presentation/features/tasks/selection/select_button.dart';
import 'package:nudo/presentation/features/tasks/view_options_sheet.dart';
import 'package:nudo/presentation/widgets/task_sections.dart';
import 'package:nudo/presentation/widgets/view_frame.dart';

/// Upcoming: what is due after today in every project, by day. Adding is to the inbox and
/// without a date, as in the TUI.
@RoutePage()
class UpcomingPage extends ConsumerWidget {
  const UpcomingPage({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final today = ref.watch(todayProvider);
    final completed =
        ref.watch(viewSettingsControllerProvider).value?.completed ??
        const ViewSettings().completed;
    final labels = ref.watch(labelFilterControllerProvider);
    return ViewFrame(
      adder: const QuickAddField(),
      selection: const UpcomingView(),
      actions: const [
        SelectButton(view: UpcomingView()),
        SearchButton(),
        ViewOptionsButton(completedChoices: false),
      ],
      builder: (context, data) => TaskSections(
        title: context.t.views.upcoming,
        sections: upcomingView(data, today, completed: completed, labels: labels),
        data: data,
        today: today,
        empty: context.t.views.emptyUpcoming,
        showProject: true,
      ),
    );
  }
}
