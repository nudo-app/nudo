import 'dart:async';
import 'dart:convert';

import 'dart:math';

import 'package:dio/dio.dart';
import 'package:mocktail/mocktail.dart';
import 'package:nudo/domain/app_settings.dart';
import 'package:nudo/domain/last_view.dart';
import 'package:nudo/domain/pairing.dart';
import 'package:nudo/domain/view_settings.dart';
import 'package:nudo/services/storage.dart';
import 'package:nudo_api/nudo_api.dart' hide Pairing;

class MockNudoClient extends Mock implements NudoClient {}

class MockNudoApi extends Mock implements NudoApi {}

/// A [StorageService] that keeps the pairings in memory.
class FakeStorage extends Fake implements StorageService {
  FakeStorage([Pairing? pairing, LastView? view]) {
    this.pairing = pairing;
    this.view = view;
  }

  SavedPairings saved = const SavedPairings();

  /// The active pairing. Setting one adds it; `null` removes the active one.
  Pairing? get pairing => saved.active;
  set pairing(Pairing? pairing) {
    if (pairing != null) {
      saved = saved.add(pairing);
    } else if (saved.active case final active?) {
      saved = saved.remove(active);
    }
  }

  /// The last view of each server, by its address.
  final views = <String, LastView>{};

  /// The one of [aPairing]'s server, which is where a test without others is.
  LastView? get view => views[aPairing.server];
  set view(LastView? view) => _setView(aPairing.server, view);

  void _setView(String server, LastView? view) {
    if (view == null) {
      views.remove(server);
    } else {
      views[server] = view;
    }
  }

  Object? failViewWith;
  ViewSettings settings = const ViewSettings();
  Object? failSettingsWith;
  int writes = 0;
  int deletes = 0;
  Object? failWith;
  AppSettings looks = const AppSettings();
  String? newsSeen;

  /// What a read of [newsSeen] waits for, if anything.
  Future<void>? newsDelay;

  @override
  Future<String?> lastNewsSeen() async {
    await newsDelay;
    return newsSeen;
  }

  @override
  Future<void> setLastNewsSeen(String version) async => newsSeen = version;
  Object? failLooksWith;

  @override
  Future<AppSettings> appSettings() async {
    if (failLooksWith != null) throw failLooksWith!;
    return looks;
  }

  @override
  Future<void> setAppSettings(AppSettings settings) async {
    if (failLooksWith != null) throw failLooksWith!;
    looks = settings;
  }

  @override
  Future<SavedPairings> readPairings() async {
    if (failWith != null) throw failWith!;
    return saved;
  }

  @override
  Future<SavedPairings> addPairing(Pairing pairing) async {
    if (failWith != null) throw failWith!;
    writes++;
    return saved = saved.add(pairing);
  }

  @override
  Future<SavedPairings> activatePairing(Pairing pairing) async {
    if (failWith != null) throw failWith!;
    writes++;
    return saved = saved.activate(pairing);
  }

  @override
  Future<SavedPairings> removePairing(Pairing pairing) async {
    deletes++;
    return saved = saved.remove(pairing);
  }

  @override
  Future<ViewSettings> viewSettings() async {
    if (failSettingsWith != null) throw failSettingsWith!;
    return settings;
  }

  @override
  Future<void> setViewSettings(ViewSettings settings) async {
    this.settings = settings;
  }

  @override
  Future<LastView?> lastView(String server) async {
    if (failViewWith != null) throw failViewWith!;
    return views[server];
  }

  @override
  Future<void> setLastView(String server, LastView? view) async => _setView(server, view);
}

const aPairing = Pairing(server: 'https://nudo.example', token: 'secret', device: 'phone');

final _epoch = DateTime.utc(2026, 11, 1);

/// A task for the views; [id] and [project] are short names that become ids.
Task aTask(
  String id, {
  String project = 'p1',
  String? title,
  LocalDate? due,
  LocalTime? time,
  DateTime? completedAt,
  String? parent,
  String? stage,
  DateTime? stageEnteredAt,
  String? completedFrom,
  List<Label> labels = const [],
}) => Task(
  id: TaskId(id),
  stage: stage,
  stageEnteredAt: stageEnteredAt,
  completedFrom: completedFrom,
  shortId: id,
  projectId: ProjectId(project),
  title: title ?? 'Task $id',
  notesMd: '',
  notesHash: 'cbf29ce484222325',
  position: 1,
  createdAt: _epoch,
  updatedAt: _epoch,
  labels: labels,
  comments: const [],
  links: const [],
  dependsOn: const [],
  blocks: const [],
  blocked: false,
  dueDate: due,
  dueTime: time,
  completedAt: completedAt,
  parentId: parent == null ? null : TaskId(parent),
);

/// A label of [project], `p1` unless said otherwise.
Label aLabel(String name, {String project = 'p1', String color = '1f6feb'}) =>
    Label(id: LabelId('$project-$name'), projectId: ProjectId(project), name: name, color: color);

/// What the search answers for [task].
SearchHit aHit(Task task) =>
    SearchHit.fromJson(jsonDecode(jsonEncode(task.toJson())) as Map<String, dynamic>);

ProjectSummary aProject(
  String id, {
  String? name,
  ProjectKind kind = ProjectKind.dir,
  int open = 0,
  int overdue = 0,
  Role role = Role.owner,
  bool shared = false,
  List<StageDef> stages = const [],
}) => ProjectSummary(
  stages: stages,
  id: ProjectId(id),
  key: id,
  name: name ?? 'Project $id',
  kind: kind,
  createdAt: _epoch,
  updatedAt: _epoch,
  openTasks: open,
  overdueTasks: overdue,
  role: role,
  shared: shared,
);

/// A client that answers with [api] and whose `/events` is [events].
class FakeClient extends Fake implements NudoClient {
  FakeClient(this.api, {this.stream, this.apiVersion = apiVersionUsers});

  @override
  final NudoApi api;
  final Stream<LiveEvent> Function()? stream;

  /// The API level the fake server speaks.
  final int apiVersion;
  int opened = 0;

  /// Holds the answer of [requireApiVersion] back until it completes, as a slow `/health`.
  Completer<void>? pendingLevel;

  @override
  Future<Health> health() => api.health();

  @override
  Future<void> requireApiVersion(int needed) async {
    await pendingLevel?.future;
    if (apiVersion < needed) {
      throw apiFailure(NudoApiExceptionKind.serverTooOld, have: apiVersion, need: needed);
    }
  }

  @override
  Stream<LiveEvent> events({EventsPolicy policy = const EventsPolicy(), Random? random}) {
    opened++;
    return stream?.call() ?? const Stream.empty();
  }
}

NudoApiException apiFailure(
  NudoApiExceptionKind kind, {
  ErrorBody? body,
  Duration? retryAfter,
  int? have,
  int? need,
}) => NudoApiException(
  requestOptions: RequestOptions(path: '/'),
  kind: kind,
  body: body,
  retryAfter: retryAfter,
  have: have,
  need: need,
);

/// A device with a session, as `GET /devices` answers it.
Device aDevice(String id, {bool current = false}) =>
    Device(id: id, deviceName: id, createdAt: _epoch, current: current);

/// A user of the instance; the admin unless [isAdmin] says otherwise.
User aUser({String name = 'Diego', bool isAdmin = false}) =>
    User(id: 'u-$name', name: name, isAdmin: isAdmin);

/// A member of a project, the owner or an editor; [user] is a name as `aUser` takes it.
ProjectMember aMember(String user, {Role role = Role.editor, bool pending = false}) =>
    ProjectMember(userId: 'u-$user', name: user, role: role, addedAt: _epoch, pending: pending);

ProjectInvitation anInvitation(String project, {String from = 'Ana', List<String>? keys}) =>
    ProjectInvitation(
      projectId: ProjectId(project),
      name: project,
      keys: keys ?? ['forge/$project'],
      role: Role.editor,
      invitedBy: from,
      invitedAt: _epoch,
    );

/// A comment of the task `t1`; [id] and [replyTo] are short names that become ids.
Comment aComment(
  String id, {
  String? body,
  String author = 'Ana',
  String? replyTo,
  List<String> options = const [],
  bool question = false,
  DateTime? withdrawnAt,
}) => Comment(
  id: CommentId(id),
  shortId: id,
  taskId: const TaskId('t1'),
  bodyMd: body ?? 'Comment $id',
  author: author,
  createdAt: _epoch,
  kind: question || options.isNotEmpty ? CommentKind.question : CommentKind.note,
  options: options,
  replyTo: replyTo == null ? null : CommentId(replyTo),
  withdrawnAt: withdrawnAt,
);

/// A link of a task, to the issue #[remote] unless said otherwise.
TaskLink aLink(
  String id, {
  LinkKind kind = LinkKind.issue,
  String remote = '251',
  String name = '',
  String title = '',
  LinkState state = LinkState.open,
}) => TaskLink(
  id: LinkId(id),
  shortId: id,
  source: 'github',
  kind: kind,
  remoteId: remote,
  url: 'https://example.com/$id',
  title: title,
  state: state,
  name: name,
);
