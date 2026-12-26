import 'package:auto_route/auto_route.dart';
import 'package:flutter/widgets.dart';
import 'package:nudo/domain/last_view.dart';
import 'package:nudo/domain/pairing.dart';
import 'package:nudo/presentation/features/home/home_page.dart';
import 'package:nudo/presentation/features/labels/labels_page.dart';
import 'package:nudo/presentation/features/members/members_page.dart';
import 'package:nudo/presentation/features/pairing/pair_page.dart';
import 'package:nudo/presentation/features/search/search_page.dart';
import 'package:nudo/presentation/features/settings/settings_page.dart';
import 'package:nudo/presentation/features/stages/stages_page.dart';
import 'package:nudo/presentation/features/stats/stats_page.dart';
import 'package:nudo/presentation/features/tasks/all_page.dart';
import 'package:nudo/presentation/features/tasks/detail/task_detail_page.dart';
import 'package:nudo/presentation/features/tasks/project_page.dart';
import 'package:nudo/presentation/features/tasks/today_page.dart';
import 'package:nudo/presentation/features/tasks/upcoming_page.dart';
import 'package:nudo/presentation/features/users/invite_page.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

part 'app_router.gr.dart';
part 'app_router.g.dart';

@AutoRouterConfig()
class AppRouter extends RootStackRouter {
  @override
  List<AutoRoute> get routes => [
    AutoRoute(page: HomeRoute.page, path: '/', initial: true),
    AutoRoute(page: TodayRoute.page, path: '/today'), // i18n-ignore: a route path, not text
    AutoRoute(page: UpcomingRoute.page, path: '/upcoming'), // i18n-ignore: a route path, not text
    AutoRoute(page: AllRoute.page, path: '/all'), // i18n-ignore: a route path, not text
    AutoRoute(
      page: ProjectRoute.page,
      path: '/project/:projectId', // i18n-ignore: a route path, not text
    ),
    AutoRoute(
      page: MembersRoute.page,
      path: '/project/:projectId/members', // i18n-ignore: a route path, not text
    ),
    AutoRoute(
      page: LabelsRoute.page,
      path: '/project/:projectId/labels', // i18n-ignore: a route path, not text
    ),
    AutoRoute(
      page: ProjectStatsRoute.page,
      path: '/project/:projectId/stats', // i18n-ignore: a route path, not text
    ),
    AutoRoute(page: StatsRoute.page, path: '/stats'), // i18n-ignore: a route path, not text
    AutoRoute(
      page: StagesRoute.page,
      path: '/project/:projectId/stages', // i18n-ignore: a route path, not text
    ),
    AutoRoute(
      page: TaskDetailRoute.page,
      path: '/task/:taskId', // i18n-ignore: a route path, not text
      // A detail can leave from under the detail of another task: with one key for all of
      // them the navigator would take the one above for it, and close that one.
      usesPathAsKey: true,
    ),
    AutoRoute(page: SearchRoute.page, path: '/search'), // i18n-ignore: a route path, not text
    AutoRoute(page: SettingsRoute.page, path: '/settings'), // i18n-ignore: a route path, not text
    AutoRoute(page: PairRoute.page, path: '/pair'), // i18n-ignore: a route path, not text
    AutoRoute(page: InviteRoute.page, path: '/invite'), // i18n-ignore: a route path, not text
  ];
}

/// The route that shows [view]; Today when there is none.
PageRouteInfo routeFor(LastView? view) => switch (view) {
  AllView() => const AllRoute(),
  UpcomingView() => const UpcomingRoute(),
  ProjectView(:final project) => ProjectRoute(projectId: project.value),
  TodayView() || null => const TodayRoute(),
};

@Riverpod(keepAlive: true)
AppRouter appRouter(Ref ref) => AppRouter();
