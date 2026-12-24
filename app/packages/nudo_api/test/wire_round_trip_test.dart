// The contract with the Rust types (ADR 0067): every fixture is JSON that the server writes.
// Reading it and writing it back must give the same JSON, so a field that Dart loses fails
// here. The `unknown_` fixtures are what a newer server may send: they only have to read.
import 'dart:convert';
import 'dart:io';

import 'package:nudo_api/nudo_api.dart';
import 'package:nudo_api/src/wire/codecs.dart';
import 'package:test/test.dart';

Directory get _fixtures => Directory('test/fixtures/wire');

/// [value] without the empty lists and maps: the server leaves them out
/// (`skip_serializing_if`) and Dart writes them, and a server reads both the same way.
Object? _withoutEmpties(Object? value) {
  if (value is Map) {
    return {
      for (final entry in value.entries)
        if (!_isEmpty(entry.value)) entry.key: _withoutEmpties(entry.value),
    };
  }
  if (value is List) return value.map(_withoutEmpties).toList();
  return value;
}

bool _isEmpty(Object? value) => (value is List && value.isEmpty) || (value is Map && value.isEmpty);

void main() {
  final files =
      _fixtures.listSync().whereType<File>().where((f) => f.path.endsWith('.json')).toList()
        ..sort((a, b) => a.path.compareTo(b.path));

  test('there are fixtures', () => expect(files, isNotEmpty));

  for (final file in files) {
    final name = file.uri.pathSegments.last.replaceAll('.json', '');
    final fixture = jsonDecode(file.readAsStringSync()) as Map<String, dynamic>;
    final type = fixture['type'] as String;
    final json = fixture['json'] as Map<String, dynamic>;

    test(name, () {
      final codec = wireCodecs[type];
      expect(codec, isNotNull, reason: 'no codec for $type: regenerate the wire types');
      final value = codec!.fromJson(json);
      if (fixture['unknown'] == true) return;
      // Through JSON text, as it travels.
      final written = jsonDecode(jsonEncode(codec.toJson(value)));
      expect(_withoutEmpties(written), _withoutEmpties(json));
    });
  }

  test('an unknown event reads as the fallback of its union', () {
    expect(Event.fromJson({'type': 'mystery'}), isA<EventUnknown>());
    final envelope = EventEnvelope.fromJson({'type': 'mystery', 'session_id': 'abc'});
    expect(envelope.event, isA<EventUnknown>());
    expect(envelope.sessionId, 'abc');
  });

  test('unknown enum values read as unknown', () {
    final project = Project.fromJson({
      'id': '0190a8a0-0000-7000-8000-000000000001',
      'key': 'k',
      'name': 'n',
      'kind': 'folder',
      'created_at': '2026-11-09T00:00:00Z',
      'updated_at': '2026-11-09T00:00:00Z',
      'archived_at': null,
    });
    expect(project.kind, ProjectKind.unknown);
  });

  group('TaskPatch tells keep, clear and set apart', () {
    test('absent is keep, null is clear, a value is set', () {
      final patch = TaskPatch.fromJson({'due_date': null, 'due_time': '09:30:00'});
      expect(patch.dueDate, const Patch<LocalDate>.clear());
      expect(patch.dueTime, const Patch<LocalTime>.set(LocalTime(9, 30)));
      expect(patch.parentId, const Patch<TaskId>.keep());
    });

    test('keep leaves the key out and clear writes null', () {
      const patch = TaskPatch(dueDate: Patch.clear(), title: 'x');
      expect(patch.toJson(), {
        'title': 'x',
        'due_date': null,
        'add_labels': <String>[],
        'remove_labels': <String>[],
      });
    });
  });

  test('dates and times are not instants', () {
    expect(LocalDate.parse('2026-12-01').toJson(), '2026-12-01');
    expect(LocalTime.parse('09:30').toJson(), '09:30:00');
    expect(LocalTime.parse('09:30:15.5').toJson(), '09:30:15.500');
  });

  test('timestamps keep microseconds and write the way the server does', () {
    expect(formatUtc(parseUtc('2026-11-09T10:20:30.123456789Z')), '2026-11-09T10:20:30.123456Z');
    expect(formatUtc(parseUtc('2026-11-09T11:20:30+01:00')), '2026-11-09T10:20:30Z');
  });

  test('a query has only the parameters that are set', () {
    final filter = TaskFilter(
      projectId: ProjectId('0190a8a0-0000-7000-8000-000000000001'),
      status: StatusFilter.completed,
      due: DueFilter.noDate,
      today: LocalDate(2026, 11, 28),
      completedSince: DateTime.utc(2026, 11, 1),
      limit: 20,
      unblocked: true,
    );
    expect(filter.toQueryParameters(), {
      'project_id': '0190a8a0-0000-7000-8000-000000000001',
      'status': 'completed',
      'due': 'no_date',
      'today': '2026-11-28',
      'completed_since': '2026-11-01T00:00:00Z',
      'limit': '20',
      'unblocked': 'true',
      'descendants': 'false',
    });
    expect(const TaskFilter().toQueryParameters(), {
      'status': 'open',
      'unblocked': 'false',
      'descendants': 'false',
    });
  });
}
