// dart format width=80
// GENERATED CODE - DO NOT MODIFY BY HAND

// **************************************************************************
// AutoRouterGenerator
// **************************************************************************

// ignore_for_file: type=lint
// coverage:ignore-file

part of 'app_router.dart';

/// generated route for
/// [HomePage]
class HomeRoute extends PageRouteInfo<void> {
  const HomeRoute({List<PageRouteInfo>? children})
    : super(HomeRoute.name, initialChildren: children);

  static const String name = 'HomeRoute';

  static PageInfo page = PageInfo(
    name,
    builder: (data) {
      return const HomePage();
    },
  );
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
