import 'dart:convert';
import 'dart:io';

import 'package:nudo_api/nudo_api.dart';
import 'package:test/test.dart';

import 'support/fake_adapter.dart';

/// The JSON the server writes, from the fixtures of the contract (ADR 0067).
Object fixture(String name) =>
    (jsonDecode(File('test/fixtures/wire/$name.json').readAsStringSync()) as Map)['json']!
        as Object;

const task = '0190a8a0-0000-7000-8000-000000000010';
const project = '0190a8a0-0000-7000-8000-000000000001';

void main() {
  group('every request', () {
    test('carries the client, the session and the token', () async {
      final adapter = FakeAdapter.json(fixture('health'));
      await clientOver(adapter).api.health();
      final request = adapter.seen.single;
      expect(request.method, 'GET');
      expect(request.uri.toString(), 'https://nudo.test/health');
      expect(request.header('nudo-client'), 'nudo-app/1.2.3');
      expect(request.header('nudo-session-id'), '00000000-0000-7000-8000-000000000001');
      expect(request.header('Authorization'), 'Bearer secret');
    });

    test('has no Authorization without a token', () async {
      final adapter = FakeAdapter.json(fixture('health'));
      await clientOver(adapter, token: null).api.health();
      expect(adapter.seen.single.options.headers.containsKey('Authorization'), isFalse);
    });

    test('keeps the path of a server under one, with or without a trailing slash', () async {
      for (final base in ['https://h/nudo', 'https://h/nudo/', 'https://h/nudo//']) {
        final adapter = FakeAdapter((request) {
          return FakeResponse(200, json: request.uri.path == '/nudo/tasks' ? [] : null);
        });
        await clientOver(adapter, baseUrl: base).api.tasks(const TaskFilter());
        expect(
          adapter.seen.single.uri.toString(),
          startsWith('https://h/nudo/tasks?'),
          reason: base,
        );
      }
    });
  });

  group('the routes', () {
    test('health, pair and inbox', () async {
      final adapter = FakeAdapter((request) {
        return FakeResponse(
          200,
          json: switch (request.uri.path) {
            '/health' => fixture('health'),
            '/pair' => fixture('paired'),
            _ => fixture('project_inbox'),
          },
        );
      });
      final api = clientOver(adapter).api;
      expect((await api.health()).apiVersion, 4);
      final paired = await api.pair(const PairRequest(code: 'ABCD-1234'));
      expect(paired.token, 'nudo_x');
      expect((await api.inbox()).kind, ProjectKind.inbox);
      expect(adapter.seen[1].method, 'POST');
      expect(jsonDecode(adapter.seen[1].body), {'code': 'ABCD-1234'});
      expect(adapter.seen[2].uri.path, '/projects/inbox');
    });

    test('me, users and inviteUser', () async {
      final adapter = FakeAdapter((request) {
        return FakeResponse(
          request.method == 'POST' ? 201 : 200,
          json: switch (request.uri.path) {
            '/me' => fixture('user'),
            '/users' => [fixture('user')],
            _ => fixture('pairing'),
          },
        );
      });
      final api = clientOver(adapter).api;
      final me = await api.me();
      expect((await api.users()).single, me);
      final pairing = await api.inviteUser(const CreateInvitation(name: 'Ana'));
      expect(pairing.code, 'ABCD-EFGH');
      expect(adapter.seen[0].uri.path, '/me');
      expect(adapter.seen[1].uri.path, '/users');
      expect(adapter.seen[2].method, 'POST');
      expect(adapter.seen[2].uri.path, '/users/invitations');
      expect(jsonDecode(adapter.seen[2].body), {'name': 'Ana'});
    });

    test('createProject posts the id and the name', () async {
      final adapter = FakeAdapter((_) => FakeResponse(201, json: fixture('project_inbox')));
      final api = clientOver(adapter).api;
      await api.createProject(const ProjectId('p1'), 'Groceries');
      final request = adapter.seen.single;
      expect('${request.method} ${request.uri.path}', 'POST /projects');
      expect(jsonDecode(request.body), {'id': 'p1', 'name': 'Groceries'});
    });

    test('renameProject and deleteProject', () async {
      final adapter = FakeAdapter((request) {
        return request.method == 'DELETE'
            ? FakeResponse(204)
            : FakeResponse(200, json: fixture('project_inbox'));
      });
      final api = clientOver(adapter).api;
      await api.renameProject(const ProjectId('p1'), 'Home');
      await api.deleteProject(const ProjectId('p1'));
      expect(
        [for (final r in adapter.seen) '${r.method} ${r.uri.path}'],
        ['PATCH /projects/p1', 'DELETE /projects/p1'],
      );
      expect(jsonDecode(adapter.seen.first.body), {'name': 'Home'});
    });

    test('updateLabel sends only what changes, and deleteLabel', () async {
      final adapter = FakeAdapter((request) {
        return switch (request.method) {
          'PATCH' => FakeResponse(200, json: fixture('label')),
          _ => FakeResponse(204),
        };
      });
      final api = clientOver(adapter).api;
      await api.updateLabel(const LabelId('l1'), const UpdateLabel(name: 'ui'));
      await api.updateLabel(const LabelId('l1'), const UpdateLabel(color: '#112233'));
      await api.deleteLabel(const LabelId('l1'));

      expect(
        [for (final request in adapter.seen) '${request.method} ${request.uri.path}'],
        ['PATCH /labels/l1', 'PATCH /labels/l1', 'DELETE /labels/l1'],
      );
      expect(jsonDecode(adapter.seen[0].body), {'name': 'ui'});
      expect(jsonDecode(adapter.seen[1].body), {'color': '#112233'});
    });

    test('devices and revokeDevice', () async {
      final adapter = FakeAdapter((request) {
        return request.method == 'DELETE'
            ? FakeResponse(204)
            : FakeResponse(200, json: [fixture('device_used')]);
      });
      final api = clientOver(adapter).api;
      final devices = await api.devices();
      await api.revokeDevice('d/1');
      expect(devices, hasLength(1));
      expect(
        [for (final r in adapter.seen) '${r.method} ${r.uri.path}'],
        ['GET /devices', 'DELETE /devices/d%2F1'],
      );
    });

    test('editComment sends the new body, and deleteComment', () async {
      final adapter = FakeAdapter((request) {
        return switch (request.method) {
          'PATCH' => FakeResponse(200, json: fixture('comment')),
          _ => FakeResponse(204),
        };
      });
      final api = clientOver(adapter).api;
      await api.editComment(const CommentId('c1'), const EditComment(bodyMd: 'New text'));
      await api.deleteComment(const CommentId('c1'));

      expect(
        [for (final request in adapter.seen) '${request.method} ${request.uri.path}'],
        ['PATCH /comments/c1', 'DELETE /comments/c1'],
      );
      expect(jsonDecode(adapter.seen[0].body), {'body_md': 'New text'});
    });

    test('setStages puts the whole list and where the tasks go', () async {
      final adapter = FakeAdapter((request) => FakeResponse(200, json: fixture('project_dir')));
      await clientOver(adapter).api.setStages(
        const ProjectId('p1'),
        const SetStages(
          stages: [StageDef(id: 'open', color: '5fafff', tone: StageTone.blue)],
          moves: {'ready': 'open', 'review': null},
        ),
      );

      final request = adapter.seen.single;
      expect('${request.method} ${request.uri.path}', 'PUT /projects/p1/stages');
      expect(jsonDecode(request.body), {
        'stages': [
          {
            'id': 'open',
            'color': '5fafff',
            'color_light': null,
            'name': null,
            'blink': false,
            'tone': 'blue',
          },
        ],
        'moves': {'ready': 'open', 'review': null},
      });
    });

    test('members, addMember and removeMember', () async {
      final adapter = FakeAdapter((request) {
        return switch (request.method) {
          'DELETE' => FakeResponse(204),
          'POST' => FakeResponse(201, json: fixture('project_member')),
          _ => FakeResponse(200, json: [fixture('project_member')]),
        };
      });
      final api = clientOver(adapter).api;
      final members = await api.members(const ProjectId('p1'));
      final added = await api.addMember(const ProjectId('p1'), const AddMember(userId: 'u/2'));
      await api.removeMember(const ProjectId('p1'), 'u/2');
      expect(members.single, added);
      expect(members.single.role, Role.editor);
      expect(
        [for (final r in adapter.seen) '${r.method} ${r.uri.path}'],
        [
          'GET /projects/p1/members',
          'POST /projects/p1/members',
          'DELETE /projects/p1/members/u%2F2',
        ],
      );
      expect(jsonDecode(adapter.seen[1].body), {'user_id': 'u/2', 'role': 'editor'});
    });

    test('projects sends today only when given', () async {
      final adapter = FakeAdapter.json([fixture('project_summary')]);
      final api = clientOver(adapter).api;
      final projects = await api.projects();
      await api.projects(ProjectsQuery(today: LocalDate(2026, 11, 28)));
      expect(projects.single.openTasks, 4);
      expect(adapter.seen[0].uri.query, '');
      expect(adapter.seen[1].uri.queryParameters, {'today': '2026-11-28'});
    });

    test('tasks and countTasks send the filter', () async {
      final adapter = FakeAdapter((request) {
        return FakeResponse(
          200,
          json: request.uri.path == '/tasks/count' ? fixture('task_count') : [fixture('task_bare')],
        );
      });
      final api = clientOver(adapter).api;
      final filter = TaskFilter(
        projectId: const ProjectId(project),
        status: StatusFilter.completed,
        limit: 20,
        unblocked: true,
        today: LocalDate(2026, 11, 28),
      );
      expect((await api.tasks(filter)).single.title, 'Write it');
      expect((await api.countTasks(filter)).total, 5);
      expect(adapter.seen[0].uri.path, '/tasks');
      expect(adapter.seen[1].uri.path, '/tasks/count');
      for (final request in adapter.seen) {
        expect(request.uri.queryParameters, {
          'project_id': project,
          'status': 'completed',
          'limit': '20',
          'unblocked': 'true',
          'descendants': 'false',
          'today': '2026-11-28',
        });
      }
    });

    test('a task reference stays in its path segment', () async {
      final adapter = FakeAdapter.json(fixture('task_bare'));
      final api = clientOver(adapter).api;
      await api.task('00/..?x=1#y');
      await api.task('0190a8a0');
      expect(adapter.seen[0].uri.path, '/tasks/00%2F..%3Fx%3D1%23y');
      expect(adapter.seen[0].uri.hasQuery, isFalse);
      expect(adapter.seen[1].uri.path, '/tasks/0190a8a0');
    });

    test('addTask and editTask send their bodies', () async {
      final adapter = FakeAdapter.json(fixture('task_bare'));
      final api = clientOver(adapter).api;
      await api.addTask(
        const NewTask(title: 'Write it', id: TaskId(task), projectId: ProjectId(project)),
      );
      await api.editTask(
        'abc',
        TaskPatch(title: 'New', dueDate: const Patch.clear(), addLabels: ['bug']),
      );
      expect(adapter.seen[0].method, 'POST');
      expect(adapter.seen[0].uri.path, '/tasks');
      expect(jsonDecode(adapter.seen[0].body), containsPair('id', task));
      expect(adapter.seen[1].method, 'PATCH');
      expect(adapter.seen[1].uri.path, '/tasks/abc');
      expect(
        jsonDecode(adapter.seen[1].body),
        allOf(
          containsPair('title', 'New'),
          containsPair('due_date', null),
          containsPair('add_labels', ['bug']),
          isNot(contains('due_time')),
        ),
      );
    });

    test('the task actions use their verbs and paths', () async {
      final adapter = FakeAdapter((request) {
        return request.method == 'DELETE'
            ? FakeResponse(204)
            : FakeResponse(200, json: fixture('task_bare'));
      });
      final api = clientOver(adapter).api;
      await api.deleteTask(const TaskId(task));
      await api.complete(const TaskId(task));
      await api.complete(const TaskId(task), Completion(completedAt: DateTime.utc(2026, 11, 1)));
      await api.uncomplete(const TaskId(task));
      await api.reorder(const TaskId(task), const ReorderRequest(after: TaskId(task)));
      await api.restore(const TaskId(task));
      expect(
        [for (final r in adapter.seen) '${r.method} ${r.uri.path}'],
        [
          'DELETE /tasks/$task',
          'POST /tasks/$task/complete',
          'POST /tasks/$task/complete',
          'POST /tasks/$task/uncomplete',
          'POST /tasks/$task/reorder',
          'POST /tasks/$task/restore',
        ],
      );
      expect(jsonDecode(adapter.seen[1].body), isEmpty);
      expect(jsonDecode(adapter.seen[2].body), {'completed_at': '2026-11-01T00:00:00Z'});
      expect(jsonDecode(adapter.seen[4].body), {'after': task});
    });

    test('addComment, labels and search', () async {
      final adapter = FakeAdapter((request) {
        return FakeResponse(
          200,
          json: switch (request.uri.path) {
            '/labels' => [fixture('label_summary')],
            '/search' => [fixture('search_hit')],
            _ => fixture('comment'),
          },
        );
      });
      final api = clientOver(adapter).api;
      final comment = await api.addComment('abc', const AddComment(author: 'me', bodyMd: 'Seen'));
      final labels = await api.labels(const ProjectId(project));
      final hits = await api.search('write & it', const TaskFilter(limit: 5));
      expect(comment.bodyMd, 'Seen **twice**');
      expect(labels.single.name, 'bug');
      expect(hits.single.snippet, '…write <b>it</b>…');
      expect(adapter.seen[0].uri.path, '/tasks/abc/comments');
      expect(jsonDecode(adapter.seen[0].body), {
        'author': 'me',
        'body_md': 'Seen',
        'kind': 'note',
        'options': <String>[],
        'reply_to': null,
      });
      expect(adapter.seen[1].uri.queryParameters, {'project': project});
      expect(adapter.seen[2].uri.queryParameters, containsPair('q', 'write & it'));
      expect(adapter.seen[2].uri.queryParameters, containsPair('limit', '5'));
    });

    test('completions of a project and of all, with since in UTC', () async {
      final adapter = FakeAdapter((_) => FakeResponse(200, json: fixture('completion_history')));
      final api = clientOver(adapter).api;
      final history = await api.completions(
        const ProjectId(project),
        since: DateTime.utc(2025, 12, 1, 23),
      );
      await api.allCompletions();
      expect(history.slots.single.count, 1);
      expect(history.slots.single.start, DateTime.utc(2026, 11, 9));
      expect(adapter.seen.map((r) => r.uri.path), [
        '/projects/$project/completions',
        '/completions',
      ]);
      expect(adapter.seen[0].uri.queryParameters, {'since': '2025-12-01T23:00:00Z'});
      expect(adapter.seen[1].uri.queryParameters, isEmpty);
    });

    test('a body that is not what the API says is a bad response', () async {
      final adapter = FakeAdapter.json({'unexpected': true});
      final error = await clientOver(adapter).api
          .task('abc')
          .then<Object>((_) => 0, onError: (Object e) => e);
      expect(error, isA<NudoApiException>());
      expect((error as NudoApiException).kind, NudoApiExceptionKind.badResponse);
    });
  });

  group('dependencies', () {
    const other = '0190a8a0-0000-7000-8000-000000000011';

    test('addDependency posts the other task and returns the one that waits', () async {
      final adapter = FakeAdapter((_) => FakeResponse(201, json: fixture('task_full')));
      final waits = await clientOver(adapter).api
          .addDependency(const TaskId(task), const AddDependency(dependsOn: other));
      final request = adapter.seen.single;
      expect(request.method, 'POST');
      expect(request.uri.path, '/tasks/$task/dependencies');
      expect(jsonDecode(request.body), {'depends_on': other});
      expect(waits.shortId, isNotEmpty);
    });

    test('removeDependency deletes it', () async {
      final adapter = FakeAdapter((_) => FakeResponse(204));
      await clientOver(adapter).api.removeDependency(const TaskId(task), const TaskId(other));
      final request = adapter.seen.single;
      expect(request.method, 'DELETE');
      expect(request.uri.path, '/tasks/$task/dependencies/$other');
    });
  });

  group('requireApiVersion', () {
    test('health renews the level of an updated server', () async {
      var level = apiVersionDevices;
      final adapter = FakeAdapter(
        (_) => FakeResponse(200, json: {'status': 'ok', 'version': '1', 'api_version': level}),
      );
      final client = clientOver(adapter);
      await expectLater(
        client.requireApiVersion(apiVersionClientIds),
        throwsA(isA<NudoApiException>()),
      );

      level = apiVersionClientIds;
      expect((await client.health()).apiVersion, apiVersionClientIds);
      await client.requireApiVersion(apiVersionClientIds);
      expect(adapter.seen, hasLength(2));
    });

    test('accepts a server at or above the level, and asks /health once', () async {
      final adapter = FakeAdapter.json(fixture('health'));
      final client = clientOver(adapter);
      await client.requireApiVersion(apiVersionClientIds);
      await client.requireApiVersion(apiVersionDevices);
      expect(adapter.seen, hasLength(1));
    });

    test('refuses an older server with both levels', () async {
      final adapter = FakeAdapter.json({'status': 'ok', 'version': '0.0.1', 'api_version': 1});
      final client = clientOver(adapter);
      for (var i = 0; i < 2; i++) {
        final error = await client
            .requireApiVersion(apiVersionClientIds)
            .then<Object>((_) => 0, onError: (Object e) => e);
        expect(error, isA<NudoApiException>());
        final exception = error as NudoApiException;
        expect(exception.kind, NudoApiExceptionKind.serverTooOld);
        expect((exception.have, exception.need), (1, 3));
      }
      expect(adapter.seen, hasLength(1));
    });

    test('a server that does not say its level is level 0', () async {
      final adapter = FakeAdapter.json({'status': 'ok', 'version': '0.0.1'});
      await expectLater(
        clientOver(adapter).requireApiVersion(apiVersionDevices),
        throwsA(isA<NudoApiException>().having((e) => e.have, 'have', 0)),
      );
    });

    test('a failure of /health is not cached', () async {
      var up = false;
      final adapter = FakeAdapter((_) {
        return up
            ? FakeResponse(200, json: fixture('health'))
            : FakeResponse.error(500, 'internal');
      });
      final client = clientOver(adapter);
      await expectLater(
        client.requireApiVersion(1),
        throwsA(isA<NudoApiException>().having((e) => e.kind, 'kind', NudoApiExceptionKind.server)),
      );
      up = true;
      await client.requireApiVersion(1);
    });
  });
}
