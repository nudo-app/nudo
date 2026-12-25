import 'package:flutter/foundation.dart';
import 'package:nudo_api/nudo_api.dart';

/// The list the app was showing when it was closed: Today, Upcoming, All or a project. It opens on it
/// again ("it opens where you left it").
@immutable
sealed class LastView {
  const LastView();

  /// The text it is stored as, which [LastView.decode] reads back.
  String encode();

  /// The view stored as [raw], or `null` if it is missing or is not one of ours.
  static LastView? decode(String? raw) {
    if (raw == null) return null;
    if (raw == _today) return const TodayView();
    if (raw == _upcoming) return const UpcomingView();
    if (raw == _all) return const AllView();
    if (raw.startsWith(_projectPrefix) && raw.length > _projectPrefix.length) {
      return ProjectView(ProjectId(raw.substring(_projectPrefix.length)));
    }
    return null;
  }
}

const _today = 'today';
const _upcoming = 'upcoming';
const _all = 'all';
const _projectPrefix = 'project:';

class TodayView extends LastView {
  const TodayView();

  @override
  String encode() => _today;

  @override
  bool operator ==(Object other) => other is TodayView;

  @override
  int get hashCode => (TodayView).hashCode;
}

class UpcomingView extends LastView {
  const UpcomingView();

  @override
  String encode() => _upcoming;

  @override
  bool operator ==(Object other) => other is UpcomingView;

  @override
  int get hashCode => (UpcomingView).hashCode;
}

class AllView extends LastView {
  const AllView();

  @override
  String encode() => _all;

  @override
  bool operator ==(Object other) => other is AllView;

  @override
  int get hashCode => (AllView).hashCode;
}

class ProjectView extends LastView {
  const ProjectView(this.project);

  final ProjectId project;

  @override
  String encode() => '$_projectPrefix${project.value}';

  @override
  bool operator ==(Object other) => other is ProjectView && other.project == project;

  @override
  int get hashCode => Object.hash(ProjectView, project);
}
