import 'dart:async';

import 'package:auto_route/auto_route.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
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
import 'package:nudo/presentation/navigation/app_router.dart';
import 'package:nudo/presentation/widgets/view_frame.dart';

/// Every task of every project.
@RoutePage()
class AllPage extends ConsumerWidget {
  const AllPage({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final today = ref.watch(todayProvider);
    return ViewFrame(
      adder: const QuickAddField(),
      selection: const AllView(),
      actions: [
        const SelectButton(view: AllView()),
        const SearchButton(),
        IconButton(
          key: const Key('stats'),
          icon: const Icon(Icons.bar_chart),
          tooltip: context.t.stats.title,
          onPressed: () => unawaited(context.router.push(const StatsRoute())),
        ),
        const ViewOptionsButton(),
      ],
      builder: (context, data) => CompletedTaskSections(
        title: context.t.views.all,
        sections: (completed, older, labels) =>
            allView(data, today, completed: completed, older: older, labels: labels),
        data: data,
        today: today,
        empty: context.t.views.emptyAll,
        showProject: true,
      ),
    );
  }
}
