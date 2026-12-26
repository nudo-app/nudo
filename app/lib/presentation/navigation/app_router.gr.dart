// dart format width=80
// GENERATED CODE - DO NOT MODIFY BY HAND

// **************************************************************************
// AutoRouterGenerator
// **************************************************************************

// ignore_for_file: type=lint
// coverage:ignore-file

part of 'app_router.dart';

/// generated route for
/// [AllPage]
class AllRoute extends PageRouteInfo<void> {
  const AllRoute({List<PageRouteInfo>? children})
    : super(AllRoute.name, initialChildren: children);

  static const String name = 'AllRoute';

  static PageInfo page = PageInfo(
    name,
    builder: (data) {
      return const AllPage();
    },
  );
}

/// generated route for
/// [HomePage]
class HomeRoute extends PageRouteInfo<void> {
  const HomeRoute({List<PageRouteInfo>? children})
    : super(HomeRoute.name, initialChildren: children);

  static const String name = 'HomeRoute';

  static PageInfo page = PageInfo(
    name,
    builder: (data) {
      return WrappedRoute(child: const HomePage());
    },
  );
}

/// generated route for
/// [InvitePage]
class InviteRoute extends PageRouteInfo<void> {
  const InviteRoute({List<PageRouteInfo>? children})
    : super(InviteRoute.name, initialChildren: children);

  static const String name = 'InviteRoute';

  static PageInfo page = PageInfo(
    name,
    builder: (data) {
      return const InvitePage();
    },
  );
}

/// generated route for
/// [LabelsPage]
class LabelsRoute extends PageRouteInfo<LabelsRouteArgs> {
  LabelsRoute({
    Key? key,
    required String projectId,
    List<PageRouteInfo>? children,
  }) : super(
         LabelsRoute.name,
         args: LabelsRouteArgs(key: key, projectId: projectId),
         rawPathParams: {'projectId': projectId},
         initialChildren: children,
       );

  static const String name = 'LabelsRoute';

  static PageInfo page = PageInfo(
    name,
    builder: (data) {
      final pathParams = data.inheritedPathParams;
      final args = data.argsAs<LabelsRouteArgs>(
        orElse: () =>
            LabelsRouteArgs(projectId: pathParams.getString('projectId')),
      );
      return LabelsPage(key: args.key, projectId: args.projectId);
    },
  );
}

class LabelsRouteArgs {
  const LabelsRouteArgs({this.key, required this.projectId});

  final Key? key;

  final String projectId;

  @override
  String toString() {
    return 'LabelsRouteArgs{key: $key, projectId: $projectId}';
  }

  @override
  bool operator ==(Object other) {
    if (identical(this, other)) return true;
    if (other is! LabelsRouteArgs) return false;
    return key == other.key && projectId == other.projectId;
  }

  @override
  int get hashCode => key.hashCode ^ projectId.hashCode;
}

/// generated route for
/// [MembersPage]
class MembersRoute extends PageRouteInfo<MembersRouteArgs> {
  MembersRoute({
    Key? key,
    required String projectId,
    List<PageRouteInfo>? children,
  }) : super(
         MembersRoute.name,
         args: MembersRouteArgs(key: key, projectId: projectId),
         rawPathParams: {'projectId': projectId},
         initialChildren: children,
       );

  static const String name = 'MembersRoute';

  static PageInfo page = PageInfo(
    name,
    builder: (data) {
      final pathParams = data.inheritedPathParams;
      final args = data.argsAs<MembersRouteArgs>(
        orElse: () =>
            MembersRouteArgs(projectId: pathParams.getString('projectId')),
      );
      return MembersPage(key: args.key, projectId: args.projectId);
    },
  );
}

class MembersRouteArgs {
  const MembersRouteArgs({this.key, required this.projectId});

  final Key? key;

  final String projectId;

  @override
  String toString() {
    return 'MembersRouteArgs{key: $key, projectId: $projectId}';
  }

  @override
  bool operator ==(Object other) {
    if (identical(this, other)) return true;
    if (other is! MembersRouteArgs) return false;
    return key == other.key && projectId == other.projectId;
  }

  @override
  int get hashCode => key.hashCode ^ projectId.hashCode;
}

/// generated route for
/// [PairPage]
class PairRoute extends PageRouteInfo<PairRouteArgs> {
  PairRoute({Key? key, SessionLoss? reason, List<PageRouteInfo>? children})
    : super(
        PairRoute.name,
        args: PairRouteArgs(key: key, reason: reason),
        initialChildren: children,
      );

  static const String name = 'PairRoute';

  static PageInfo page = PageInfo(
    name,
    builder: (data) {
      final args = data.argsAs<PairRouteArgs>(
        orElse: () => const PairRouteArgs(),
      );
      return PairPage(key: args.key, reason: args.reason);
    },
  );
}

class PairRouteArgs {
  const PairRouteArgs({this.key, this.reason});

  final Key? key;

  final SessionLoss? reason;

  @override
  String toString() {
    return 'PairRouteArgs{key: $key, reason: $reason}';
  }

  @override
  bool operator ==(Object other) {
    if (identical(this, other)) return true;
    if (other is! PairRouteArgs) return false;
    return key == other.key && reason == other.reason;
  }

  @override
  int get hashCode => key.hashCode ^ reason.hashCode;
}

/// generated route for
/// [ProjectPage]
class ProjectRoute extends PageRouteInfo<ProjectRouteArgs> {
  ProjectRoute({
    Key? key,
    required String projectId,
    List<PageRouteInfo>? children,
  }) : super(
         ProjectRoute.name,
         args: ProjectRouteArgs(key: key, projectId: projectId),
         rawPathParams: {'projectId': projectId},
         initialChildren: children,
       );

  static const String name = 'ProjectRoute';

  static PageInfo page = PageInfo(
    name,
    builder: (data) {
      final pathParams = data.inheritedPathParams;
      final args = data.argsAs<ProjectRouteArgs>(
        orElse: () =>
            ProjectRouteArgs(projectId: pathParams.getString('projectId')),
      );
      return ProjectPage(key: args.key, projectId: args.projectId);
    },
  );
}

class ProjectRouteArgs {
  const ProjectRouteArgs({this.key, required this.projectId});

  final Key? key;

  final String projectId;

  @override
  String toString() {
    return 'ProjectRouteArgs{key: $key, projectId: $projectId}';
  }

  @override
  bool operator ==(Object other) {
    if (identical(this, other)) return true;
    if (other is! ProjectRouteArgs) return false;
    return key == other.key && projectId == other.projectId;
  }

  @override
  int get hashCode => key.hashCode ^ projectId.hashCode;
}

/// generated route for
/// [ProjectStatsPage]
class ProjectStatsRoute extends PageRouteInfo<ProjectStatsRouteArgs> {
  ProjectStatsRoute({
    Key? key,
    required String projectId,
    List<PageRouteInfo>? children,
  }) : super(
         ProjectStatsRoute.name,
         args: ProjectStatsRouteArgs(key: key, projectId: projectId),
         rawPathParams: {'projectId': projectId},
         initialChildren: children,
       );

  static const String name = 'ProjectStatsRoute';

  static PageInfo page = PageInfo(
    name,
    builder: (data) {
      final pathParams = data.inheritedPathParams;
      final args = data.argsAs<ProjectStatsRouteArgs>(
        orElse: () =>
            ProjectStatsRouteArgs(projectId: pathParams.getString('projectId')),
      );
      return ProjectStatsPage(key: args.key, projectId: args.projectId);
    },
  );
}

class ProjectStatsRouteArgs {
  const ProjectStatsRouteArgs({this.key, required this.projectId});

  final Key? key;

  final String projectId;

  @override
  String toString() {
    return 'ProjectStatsRouteArgs{key: $key, projectId: $projectId}';
  }

  @override
  bool operator ==(Object other) {
    if (identical(this, other)) return true;
    if (other is! ProjectStatsRouteArgs) return false;
    return key == other.key && projectId == other.projectId;
  }

  @override
  int get hashCode => key.hashCode ^ projectId.hashCode;
}

/// generated route for
/// [SearchPage]
class SearchRoute extends PageRouteInfo<SearchRouteArgs> {
  SearchRoute({Key? key, String? projectId, List<PageRouteInfo>? children})
    : super(
        SearchRoute.name,
        args: SearchRouteArgs(key: key, projectId: projectId),
        rawQueryParams: {'projectId': projectId},
        initialChildren: children,
      );

  static const String name = 'SearchRoute';

  static PageInfo page = PageInfo(
    name,
    builder: (data) {
      final queryParams = data.queryParams;
      final args = data.argsAs<SearchRouteArgs>(
        orElse: () =>
            SearchRouteArgs(projectId: queryParams.optString('projectId')),
      );
      return SearchPage(key: args.key, projectId: args.projectId);
    },
  );
}

class SearchRouteArgs {
  const SearchRouteArgs({this.key, this.projectId});

  final Key? key;

  final String? projectId;

  @override
  String toString() {
    return 'SearchRouteArgs{key: $key, projectId: $projectId}';
  }

  @override
  bool operator ==(Object other) {
    if (identical(this, other)) return true;
    if (other is! SearchRouteArgs) return false;
    return key == other.key && projectId == other.projectId;
  }

  @override
  int get hashCode => key.hashCode ^ projectId.hashCode;
}

/// generated route for
/// [SettingsPage]
class SettingsRoute extends PageRouteInfo<void> {
  const SettingsRoute({List<PageRouteInfo>? children})
    : super(SettingsRoute.name, initialChildren: children);

  static const String name = 'SettingsRoute';

  static PageInfo page = PageInfo(
    name,
    builder: (data) {
      return const SettingsPage();
    },
  );
}

/// generated route for
/// [StagesPage]
class StagesRoute extends PageRouteInfo<StagesRouteArgs> {
  StagesRoute({
    Key? key,
    required String projectId,
    List<PageRouteInfo>? children,
  }) : super(
         StagesRoute.name,
         args: StagesRouteArgs(key: key, projectId: projectId),
         rawPathParams: {'projectId': projectId},
         initialChildren: children,
       );

  static const String name = 'StagesRoute';

  static PageInfo page = PageInfo(
    name,
    builder: (data) {
      final pathParams = data.inheritedPathParams;
      final args = data.argsAs<StagesRouteArgs>(
        orElse: () =>
            StagesRouteArgs(projectId: pathParams.getString('projectId')),
      );
      return StagesPage(key: args.key, projectId: args.projectId);
    },
  );
}

class StagesRouteArgs {
  const StagesRouteArgs({this.key, required this.projectId});

  final Key? key;

  final String projectId;

  @override
  String toString() {
    return 'StagesRouteArgs{key: $key, projectId: $projectId}';
  }

  @override
  bool operator ==(Object other) {
    if (identical(this, other)) return true;
    if (other is! StagesRouteArgs) return false;
    return key == other.key && projectId == other.projectId;
  }

  @override
  int get hashCode => key.hashCode ^ projectId.hashCode;
}

/// generated route for
/// [StatsPage]
class StatsRoute extends PageRouteInfo<void> {
  const StatsRoute({List<PageRouteInfo>? children})
    : super(StatsRoute.name, initialChildren: children);

  static const String name = 'StatsRoute';

  static PageInfo page = PageInfo(
    name,
    builder: (data) {
      return const StatsPage();
    },
  );
}

/// generated route for
/// [TaskDetailPage]
class TaskDetailRoute extends PageRouteInfo<TaskDetailRouteArgs> {
  TaskDetailRoute({
    Key? key,
    required String taskId,
    List<PageRouteInfo>? children,
  }) : super(
         TaskDetailRoute.name,
         args: TaskDetailRouteArgs(key: key, taskId: taskId),
         rawPathParams: {'taskId': taskId},
         initialChildren: children,
       );

  static const String name = 'TaskDetailRoute';

  static PageInfo page = PageInfo(
    name,
    builder: (data) {
      final pathParams = data.inheritedPathParams;
      final args = data.argsAs<TaskDetailRouteArgs>(
        orElse: () =>
            TaskDetailRouteArgs(taskId: pathParams.getString('taskId')),
      );
      return TaskDetailPage(key: args.key, taskId: args.taskId);
    },
  );
}

class TaskDetailRouteArgs {
  const TaskDetailRouteArgs({this.key, required this.taskId});

  final Key? key;

  final String taskId;

  @override
  String toString() {
    return 'TaskDetailRouteArgs{key: $key, taskId: $taskId}';
  }

  @override
  bool operator ==(Object other) {
    if (identical(this, other)) return true;
    if (other is! TaskDetailRouteArgs) return false;
    return key == other.key && taskId == other.taskId;
  }

  @override
  int get hashCode => key.hashCode ^ taskId.hashCode;
}

/// generated route for
/// [TodayPage]
class TodayRoute extends PageRouteInfo<void> {
  const TodayRoute({List<PageRouteInfo>? children})
    : super(TodayRoute.name, initialChildren: children);

  static const String name = 'TodayRoute';

  static PageInfo page = PageInfo(
    name,
    builder: (data) {
      return const TodayPage();
    },
  );
}

/// generated route for
/// [UpcomingPage]
class UpcomingRoute extends PageRouteInfo<void> {
  const UpcomingRoute({List<PageRouteInfo>? children})
    : super(UpcomingRoute.name, initialChildren: children);

  static const String name = 'UpcomingRoute';

  static PageInfo page = PageInfo(
    name,
    builder: (data) {
      return const UpcomingPage();
    },
  );
}
