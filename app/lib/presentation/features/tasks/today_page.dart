import 'package:auto_route/auto_route.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:intl/intl.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nudo/domain/last_view.dart';
import 'package:nudo/domain/providers/today_provider.dart';
import 'package:nudo/domain/views.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/search/search_button.dart';
import 'package:nudo/presentation/features/tasks/completed_task_sections.dart';
import 'package:nudo/presentation/features/tasks/quick_add/quick_add_field.dart';
import 'package:nudo/presentation/features/tasks/selection/select_button.dart';
import 'package:nudo/presentation/features/tasks/view_options_sheet.dart';
import 'package:nudo/presentation/widgets/view_frame.dart';

/// Today: what is overdue and due today, and the completed tasks the user chose to show.
@RoutePage()
class TodayPage extends ConsumerWidget {
  const TodayPage({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final today = ref.watch(todayProvider);
    final locale = Localizations.localeOf(context).toString();
    final date = DateFormat.MMMMEEEEd(locale).format(DateTime(today.year, today.month, today.day));
    return ViewFrame(
      adder: const QuickAddField(dueToday: true),
      selection: const TodayView(),
      actions: const [
        SelectButton(view: TodayView()),
        SearchButton(),
        ViewOptionsButton(),
      ],
      builder: (context, data) => CompletedTaskSections(
        title: context.t.common.today,
        subtitle: date,
        sections: (completed, older, labels) =>
            todayView(data, today, completed: completed, older: older, labels: labels),
        data: data,
        today: today,
        empty: context.t.views.emptyToday,
        showProject: true,
      ),
    );
  }
}
