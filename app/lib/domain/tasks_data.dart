import 'package:flutter/foundation.dart';
import 'package:nudo_api/nudo_api.dart';

/// What one reload of the server brings (ADR 0026): the projects with their counters, in the
/// server order (ADR 0024), and the open tasks plus those completed since the start of
/// yesterday. Every view is computed from this on the client.
@immutable
class TasksData {
  const TasksData({required this.projects, required this.tasks});

  final List<ProjectSummary> projects;

  /// The tasks of every project, in the server order (`project_id`, `position`).
  final List<Task> tasks;

  /// The project with [id], if the reload brought it.
  ProjectSummary? project(ProjectId id) {
    for (final project in projects) {
      if (project.id == id) return project;
    }
    return null;
  }
}
