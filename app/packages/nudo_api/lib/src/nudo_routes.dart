import 'package:dio/dio.dart';
import 'package:retrofit/retrofit.dart';

import 'wire/wire.dart';

part 'nudo_routes.g.dart';

/// The routes of nudod that the app uses, as Retrofit writes them. Not for the app: `NudoApi`
/// wraps it with typed arguments, because Retrofit can only send a query as a map, and
/// percent-encodes the references that go in a path.
@RestApi()
abstract class NudoRoutes {
  factory NudoRoutes(Dio dio, {String? baseUrl, ParseErrorLogger? errorLogger}) = _NudoRoutes;

  @GET('/health')
  Future<Health> health();

  @POST('/pair')
  Future<Paired> pair(@Body() PairRequest request);

  @GET('/me')
  Future<User> me();

  @GET('/devices')
  Future<List<Device>> devices();

  @DELETE('/devices/{id}')
  Future<void> revokeDevice(@Path('id') String id);

  @GET('/users')
  Future<List<User>> users();

  @POST('/users/invitations')
  Future<Pairing> inviteUser(@Body() CreateInvitation invitation);

  @GET('/projects')
  Future<List<ProjectSummary>> projects(@Queries() Map<String, dynamic> query);

  @POST('/projects')
  Future<Project> createProject(@Body() CreateProject project);

  @GET('/projects/inbox')
  Future<Project> inbox();

  @PATCH('/projects/{id}')
  Future<Project> renameProject(@Path('id') ProjectId id, @Body() RenameProjectRequest request);

  @PUT('/projects/{id}/stages')
  Future<Project> setStages(@Path('id') ProjectId id, @Body() SetStages stages);

  @DELETE('/projects/{id}')
  Future<void> deleteProject(@Path('id') ProjectId id);

  @GET('/projects/{id}/members')
  Future<List<ProjectMember>> members(@Path('id') ProjectId id);

  @POST('/projects/{id}/members')
  Future<ProjectMember> addMember(@Path('id') ProjectId id, @Body() AddMember member);

  @DELETE('/projects/{id}/members/{user}')
  Future<void> removeMember(@Path('id') ProjectId id, @Path('user') String user);

  @GET('/projects/{id}/completions')
  Future<CompletionHistory> completions(
    @Path('id') ProjectId id,
    @Queries() Map<String, dynamic> query,
  );

  @GET('/completions')
  Future<CompletionHistory> allCompletions(@Queries() Map<String, dynamic> query);

  @GET('/invitations')
  Future<List<ProjectInvitation>> invitations();

  @POST('/invitations/{id}/accept')
  Future<Project> acceptInvitation(@Path('id') ProjectId id, @Body() AcceptInvitation keys);

  @DELETE('/invitations/{id}')
  Future<void> declineInvitation(@Path('id') ProjectId id);

  @GET('/tasks')
  Future<List<Task>> tasks(@Queries() Map<String, dynamic> query);

  @GET('/tasks/count')
  Future<TaskCount> countTasks(@Queries() Map<String, dynamic> query);

  @GET('/tasks/{reference}')
  Future<Task> task(@Path('reference') String reference);

  @POST('/tasks')
  Future<Task> addTask(@Body() NewTask task);

  @PATCH('/tasks/{reference}')
  Future<Task> editTask(@Path('reference') String reference, @Body() TaskPatch patch);

  @DELETE('/tasks/{id}')
  Future<void> deleteTask(@Path('id') TaskId id);

  @POST('/tasks/{id}/dependencies')
  Future<Task> addDependency(@Path('id') TaskId id, @Body() AddDependency dependency);

  @DELETE('/tasks/{id}/dependencies/{depends_on}')
  Future<void> removeDependency(@Path('id') TaskId id, @Path('depends_on') TaskId dependsOn);

  @POST('/tasks/{id}/complete')
  Future<Task> complete(@Path('id') TaskId id, @Body() Completion completion);

  @POST('/tasks/{id}/uncomplete')
  Future<Task> uncomplete(@Path('id') TaskId id);

  @POST('/tasks/{id}/reorder')
  Future<Task> reorder(@Path('id') TaskId id, @Body() ReorderRequest request);

  @POST('/tasks/{id}/restore')
  Future<Task> restore(@Path('id') TaskId id);

  @POST('/tasks/{reference}/comments')
  Future<Comment> addComment(@Path('reference') String reference, @Body() AddComment comment);

  @PATCH('/comments/{id}')
  Future<Comment> editComment(@Path('id') CommentId id, @Body() EditComment edit);

  @DELETE('/comments/{id}')
  Future<void> deleteComment(@Path('id') CommentId id);

  @GET('/labels')
  Future<List<LabelSummary>> labels(@Queries() Map<String, dynamic> query);

  @PATCH('/labels/{id}')
  Future<Label> updateLabel(@Path('id') LabelId id, @Body() UpdateLabel patch);

  @DELETE('/labels/{id}')
  Future<void> deleteLabel(@Path('id') LabelId id);

  @GET('/search')
  Future<List<SearchHit>> search(@Queries() Map<String, dynamic> query);
}
