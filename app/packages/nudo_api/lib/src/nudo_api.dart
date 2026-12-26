import 'package:dio/dio.dart';
import 'package:retrofit/retrofit.dart' show ParseErrorLogger;

import 'api_version.dart';
import 'nudo_routes.dart';
import 'wire/wire.dart';

/// One method per route of nudod that the app uses (the twin of `nudo-cli/src/client.rs`).
///
/// A failure is a `NudoApiException` when the [Dio] comes from `createNudoDio`. A task or
/// comment that a route takes "by reference" (a full id or a fragment of it) is a `String`,
/// and goes through the path percent-encoded.
class NudoApi {
  NudoApi(Dio dio, {ParseErrorLogger? errorLogger})
    : _routes = NudoRoutes(dio, errorLogger: errorLogger);

  final NudoRoutes _routes;

  /// `GET /health`.
  Future<Health> health() => _routes.health();

  /// `POST /pair`: redeems a pairing code, which needs no session, for the token of a new
  /// device's session.
  Future<Paired> pair(PairRequest request) => _routes.pair(request);

  /// `GET /me`: who this device's session belongs to. Needs [apiVersionUsers].
  Future<User> me() => _routes.me();

  /// `GET /devices`: the devices with a session, the one that asks marked as current.
  /// Needs [apiVersionDevices].
  Future<List<Device>> devices() => _routes.devices();

  /// `DELETE /devices/{id}`: ends the session of a device, which may be the one that asks.
  /// Needs [apiVersionDevices].
  Future<void> revokeDevice(String id) => _routes.revokeDevice(Uri.encodeComponent(id));

  /// `GET /users`: everyone on the instance. Needs [apiVersionUsers].
  Future<List<User>> users() => _routes.users();

  /// `POST /users/invitations`: a pairing code for a new user called [CreateInvitation.name],
  /// valid for 24 hours. Only the admin may, and not in open mode. Needs [apiVersionUsers].
  Future<Pairing> inviteUser(CreateInvitation invitation) => _routes.inviteUser(invitation);

  /// `GET /projects`: the projects with their counts; given `today`, with the overdue ones
  /// too.
  Future<List<ProjectSummary>> projects([ProjectsQuery query = const ProjectsQuery()]) =>
      _routes.projects(query.toQueryParameters());

  /// `GET /projects/inbox`.
  Future<Project> inbox() => _routes.inbox();

  /// `GET /projects/{id}/members`: the owner first, then the editors. Needs
  /// [apiVersionMembers].
  Future<List<ProjectMember>> members(ProjectId project) => _routes.members(project);

  /// `POST /projects/{id}/members`: invites a user, who is `pending` until they accept. Only
  /// the owner may. Needs [apiVersionMembers].
  Future<ProjectMember> addMember(ProjectId project, AddMember member) =>
      _routes.addMember(project, member);

  /// `DELETE /projects/{id}/members/{user}`: the owner removes an editor, and an editor removes
  /// themselves to leave the project. Needs [apiVersionMembers].
  Future<void> removeMember(ProjectId project, String userId) =>
      _routes.removeMember(project, Uri.encodeComponent(userId));

  /// `POST /projects`: a project without a directory. Repeating it with the same [id] creates
  /// nothing and returns the project as it is. Needs [apiVersionCreateProject].
  Future<Project> createProject(ProjectId id, String name) =>
      _routes.createProject(CreateProject(id: id, name: name));

  /// `PATCH /projects/{id}`: a new name, for the owner and never the inbox.
  Future<Project> renameProject(ProjectId id, String name) =>
      _routes.renameProject(id, RenameProjectRequest(name: name));

  /// `PUT /projects/{id}/stages`: replaces the list of stages of the project; its owner
  /// only. The tasks of a stage that goes move as `moves` says, and one with tasks and no
  /// move is `stage_in_use`.
  Future<Project> setStages(ProjectId id, SetStages stages) => _routes.setStages(id, stages);

  /// `DELETE /projects/{id}`: the project and all its tasks, for good. For the owner and
  /// never the inbox.
  Future<void> deleteProject(ProjectId id) => _routes.deleteProject(id);

  /// `GET /projects/{id}/completions`: the quarter hours in which tasks of the project were
  /// completed, from [since] on.
  Future<CompletionHistory> completions(ProjectId project, {DateTime? since}) =>
      _routes.completions(project, CompletionsQuery(since: since).toQueryParameters());

  /// `GET /completions`: those of every project. Needs [apiVersionAllCompletions].
  Future<CompletionHistory> allCompletions({DateTime? since}) =>
      _routes.allCompletions(CompletionsQuery(since: since).toQueryParameters());

  /// `GET /invitations`: the projects others want to share with this user. Needs
  /// [apiVersionProjectInvitations], like the two below.
  Future<List<ProjectInvitation>> invitations() => _routes.invitations();

  /// `POST /invitations/{project}/accept`, with the keys the user was shown; a `key_taken`
  /// conflict if one of them already leads to another project of theirs.
  Future<Project> acceptInvitation(ProjectId project, List<String> keys) =>
      _routes.acceptInvitation(project, AcceptInvitation(keys: keys));

  /// `DELETE /invitations/{project}`.
  Future<void> declineInvitation(ProjectId project) => _routes.declineInvitation(project);

  /// `GET /tasks`.
  Future<List<Task>> tasks(TaskFilter filter) => _routes.tasks(filter.toQueryParameters());

  /// `GET /tasks/count`.
  Future<TaskCount> countTasks(TaskFilter filter) => _routes.countTasks(filter.toQueryParameters());

  /// `GET /tasks/{reference}`.
  Future<Task> task(String reference) => _routes.task(Uri.encodeComponent(reference));

  /// `POST /tasks`. A `NewTask.id` chosen by the client needs [apiVersionClientIds].
  Future<Task> addTask(NewTask task) => _routes.addTask(task);

  /// `PATCH /tasks/{reference}`.
  Future<Task> editTask(String reference, TaskPatch patch) =>
      _routes.editTask(Uri.encodeComponent(reference), patch);

  /// `DELETE /tasks/{id}`: moves the task to the trash.
  Future<void> deleteTask(TaskId id) => _routes.deleteTask(id);

  /// `POST /tasks/{id}/dependencies`: [id] waits for the task in [dependency]. Returns the
  /// task that waits, also when it already had the dependency.
  Future<Task> addDependency(TaskId id, AddDependency dependency) =>
      _routes.addDependency(id, dependency);

  /// `DELETE /tasks/{id}/dependencies/{depends_on}`: [id] stops waiting for [dependsOn].
  Future<void> removeDependency(TaskId id, TaskId dependsOn) =>
      _routes.removeDependency(id, dependsOn);

  /// `POST /tasks/{id}/complete`, completed now unless [completion] says when.
  Future<Task> complete(TaskId id, [Completion completion = const Completion()]) =>
      _routes.complete(id, completion);

  /// `POST /tasks/{id}/uncomplete`.
  Future<Task> uncomplete(TaskId id) => _routes.uncomplete(id);

  /// `POST /tasks/{id}/reorder`.
  Future<Task> reorder(TaskId id, ReorderRequest request) => _routes.reorder(id, request);

  /// `POST /tasks/{id}/restore`: takes the task out of the trash.
  Future<Task> restore(TaskId id) => _routes.restore(id);

  /// `POST /tasks/{reference}/comments`.
  Future<Comment> addComment(String reference, AddComment comment) =>
      _routes.addComment(Uri.encodeComponent(reference), comment);

  /// `PATCH /comments/{id}`: the new body. Only its author may (403 `forbidden`).
  Future<Comment> editComment(CommentId id, EditComment edit) => _routes.editComment(id, edit);

  /// `DELETE /comments/{id}`: for good. Only its author and the owner of the project may.
  /// Deleting the answer to a question reopens it.
  Future<void> deleteComment(CommentId id) => _routes.deleteComment(id);

  /// `GET /labels`: the labels of a project, with their counts.
  Future<List<LabelSummary>> labels(ProjectId project) =>
      _routes.labels(LabelsQuery(project: project).toQueryParameters());

  /// `PATCH /labels/{id}`: a new name or color, what is left out stays. A name another label
  /// of the project has is `label_exists`. Needs [apiVersionLabelEdit].
  Future<Label> updateLabel(LabelId id, UpdateLabel patch) => _routes.updateLabel(id, patch);

  /// `DELETE /labels/{id}`: the label, taken off every task that has it. Needs
  /// [apiVersionLabelEdit].
  Future<void> deleteLabel(LabelId id) => _routes.deleteLabel(id);

  /// `GET /search`: the text [query] within the tasks that [filter] keeps.
  Future<List<SearchHit>> search(String query, [TaskFilter filter = const TaskFilter()]) =>
      _routes.search({...filter.toQueryParameters(), ...SearchQuery(q: query).toQueryParameters()});
}
