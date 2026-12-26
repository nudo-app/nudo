import 'package:dio/dio.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/l10n/error_message.dart';
import 'package:nudo_api/nudo_api.dart';

NudoApiException failure(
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

NudoApiException coded(
  String code, {
  String error = 'server text',
  NudoApiExceptionKind kind = NudoApiExceptionKind.invalid,
  Map<String, String> args = const {},
  String? reason,
  String? entity,
  String? reference,
}) => failure(
  kind,
  body: ErrorBody(
    error: error,
    code: code,
    args: args,
    reason: reason,
    entity: entity,
    reference: reference,
  ),
);

void main() {
  late final Translations tEn;
  late final Translations tEs;
  setUpAll(() async {
    tEn = await AppLocale.en.build();
    tEs = await AppLocale.es.build();
  });

  group('network kinds', () {
    test('unreachable, timeout and badResponse', () {
      final unreachable = failure(NudoApiExceptionKind.unreachable);
      final timeout = failure(NudoApiExceptionKind.timeout);
      final bad = failure(NudoApiExceptionKind.badResponse);
      expect(errorMessage(tEn, unreachable), startsWith("Can't reach the server"));
      expect(errorMessage(tEs, unreachable), startsWith('No se puede llegar al servidor'));
      expect(errorMessage(tEn, timeout), 'The server did not answer in time');
      expect(errorMessage(tEs, timeout), 'El servidor no ha respondido a tiempo');
      expect(errorMessage(tEn, bad), contains("doesn't understand"));
      expect(errorMessage(tEs, bad), contains('no entiende'));
    });

    test('serverTooOld says both levels', () {
      final e = failure(NudoApiExceptionKind.serverTooOld, have: 3, need: 5);
      expect(errorMessage(tEn, e), contains('API level 3, the app needs 5'));
      expect(errorMessage(tEs, e), contains('nivel de API 3 y la app necesita 5'));
    });

    test('tooManyAttempts rounds retryAfter up to minutes', () {
      final e = failure(
        NudoApiExceptionKind.tooManyAttempts,
        retryAfter: const Duration(seconds: 90),
      );
      expect(errorMessage(tEn, e), endsWith('try again in 2 min'));
      expect(errorMessage(tEs, e), endsWith('vuelve a intentarlo en 2 min'));
      final short = failure(
        NudoApiExceptionKind.tooManyAttempts,
        retryAfter: const Duration(seconds: 5),
      );
      expect(errorMessage(tEn, short), endsWith('in 1 min'));
    });

    test('tooManyAttempts without retryAfter', () {
      final e = failure(NudoApiExceptionKind.tooManyAttempts);
      expect(errorMessage(tEn, e), endsWith('wait a few minutes and try again'));
      expect(errorMessage(tEs, e), endsWith('espera unos minutos y vuelve a intentarlo'));
    });

    test('the kind wins over the body', () {
      final e = failure(
        NudoApiExceptionKind.timeout,
        body: const ErrorBody(error: 'x', code: 'unauthorized'),
      );
      expect(errorMessage(tEn, e), 'The server did not answer in time');
    });
  });

  group('invalid reasons', () {
    final cases = <(String, Map<String, String>, String, String)>[
      (
        'id_too_short',
        {'id': 'ab', 'min': '4'},
        "ID 'ab' is too short: use at least 4 characters",
        "El ID 'ab' es demasiado corto: usa al menos 4 caracteres",
      ),
      ('invalid_id', {'id': 'x!'}, "Invalid ID: 'x!'", "ID no válido: 'x!'"),
      ('title_empty', {}, 'A task needs a title', 'Una tarea necesita un título'),
      (
        'title_too_long',
        {'max': '200', 'chars': '250'},
        'A task title can have at most 200 characters (this one has 250); put the details in the notes',
        'El título de una tarea puede tener como máximo 200 caracteres (este tiene 250); pon los detalles en las notas',
      ),
      (
        'parent_in_other_project',
        {},
        'A subtask must be in the same project as its parent',
        'Una subtarea debe estar en el mismo proyecto que su tarea padre',
      ),
      (
        'subtask_too_deep',
        {},
        'Only one level of subtasks is supported',
        'Solo se admite un nivel de subtareas',
      ),
      (
        'own_parent',
        {},
        'A task cannot be its own parent',
        'Una tarea no puede ser su propia tarea padre',
      ),
      (
        'parent_has_subtasks',
        {},
        'A task with subtasks cannot become a subtask',
        'Una tarea con subtareas no puede pasar a ser subtarea',
      ),
      (
        'under_own_subtask',
        {},
        "A task can't go under one of its own subtasks",
        'Una tarea no puede colgar de una de sus propias subtareas',
      ),
      ('comment_empty', {}, "A comment can't be empty", 'Un comentario no puede estar vacío'),
      (
        'label_added_and_removed',
        {},
        "A label can't be added and removed at once",
        'Una etiqueta no puede añadirse y quitarse a la vez',
      ),
      (
        'unrecognized_date',
        {'input': 'soon'},
        "Unrecognized date: 'soon'",
        "Fecha no reconocida: 'soon'",
      ),
      (
        'unrecognized_time',
        {'input': '25:99'},
        "Unrecognized time: '25:99'",
        "Hora no reconocida: '25:99'",
      ),
    ];
    for (final (reason, args, en, es) in cases) {
      test(reason, () {
        final e = coded('invalid', reason: reason, args: args);
        expect(errorMessage(tEn, e), en);
        expect(errorMessage(tEs, e), es);
      });
    }

    test('an unknown reason falls back to the server text', () {
      final e = coded('invalid', reason: 'brand_new', error: 'the server says so');
      expect(errorMessage(tEn, e), 'the server says so');
      expect(errorMessage(tEs, e), 'the server says so');
    });

    test('a reason without its args falls back to the server text', () {
      final e = coded('invalid', reason: 'id_too_short', error: 'ID too short');
      expect(errorMessage(tEn, e), 'ID too short');
    });

    test('invalid without a reason falls back to the server text', () {
      expect(errorMessage(tEn, coded('invalid', error: 'bad')), 'bad');
    });
  });

  group('not_found', () {
    const entities = {
      'task': ('Task not found: r1', 'Tarea no encontrada: r1'),
      'project': ('Project not found: r1', 'Proyecto no encontrado: r1'),
      'comment': ('Comment not found: r1', 'Comentario no encontrado: r1'),
      'link': ('Link not found: r1', 'Enlace no encontrado: r1'),
      'device': ('Device not found: r1', 'Dispositivo no encontrado: r1'),
      'label': ("Label not found: 'r1'", "Etiqueta no encontrada: 'r1'"),
      'project_path': ("Project path not found: 'r1'", "Ruta de proyecto no encontrada: 'r1'"),
      'dependency': ('Dependency not found: r1', 'Dependencia no encontrada: r1'),
      'user': ('User not found: r1', 'Usuario no encontrado: r1'),
    };
    entities.forEach((entity, texts) {
      test(entity, () {
        final e = coded(
          'not_found',
          kind: NudoApiExceptionKind.notFound,
          entity: entity,
          reference: 'r1',
        );
        expect(errorMessage(tEn, e), texts.$1);
        expect(errorMessage(tEs, e), texts.$2);
      });
    });

    test('an unknown entity or an older server cuts the text', () {
      final unknown = coded(
        'not_found',
        kind: NudoApiExceptionKind.notFound,
        entity: 'gadget',
        reference: 'g1',
        error: 'not found: gadget g1',
      );
      expect(errorMessage(tEn, unknown), 'Not found: gadget g1');
      expect(errorMessage(tEs, unknown), 'No encontrado: gadget g1');
      final old = coded(
        'not_found',
        kind: NudoApiExceptionKind.notFound,
        error: 'not found: task abc',
      );
      expect(errorMessage(tEn, old), 'Not found: task abc');
    });

    test('a text of another shape falls back to it', () {
      final e = coded('not_found', kind: NudoApiExceptionKind.notFound, error: 'gone');
      expect(errorMessage(tEn, e), 'gone');
    });
  });

  group('known codes', () {
    final cases = <(String, String, String)>[
      (
        'dependency_cycle',
        'It cannot depend on that task: it would be a cycle',
        'No puede depender de esa tarea: sería un ciclo',
      ),
      (
        'unauthorized',
        'This device has no valid session',
        'Este dispositivo no tiene una sesión válida',
      ),
      (
        'session_revoked',
        "This device's session was revoked",
        'La sesión de este dispositivo fue revocada',
      ),
      (
        'invalid_code',
        'This pairing code is not valid',
        'Este código de emparejamiento no es válido',
      ),
      ('auth_disabled', 'This server requires no session', 'Este servidor no exige sesión'),
      ('too_many_attempts', 'Too many failed attempts', 'Demasiados intentos fallidos'),
      ('payload_too_large', 'The request is too large', 'La petición es demasiado grande'),
      ('request_timeout', 'The request took too long', 'La petición tardó demasiado'),
      ('notes_changed', 'The notes changed elsewhere', 'Las notas cambiaron en otro sitio'),
      ('open_questions', 'The task has open questions', 'La tarea tiene preguntas abiertas'),
    ];
    for (final (code, en, es) in cases) {
      test(code, () {
        final e = coded(code, error: 'server text');
        expect(errorMessage(tEn, e), startsWith(en));
        expect(errorMessage(tEs, e), startsWith(es));
      });
    }

    test('a 408 says that nothing changed, a lost answer does not', () {
      final refused = coded('request_timeout', kind: NudoApiExceptionKind.timeout);
      expect(errorMessage(tEn, refused), endsWith('nothing changed'));
      final lost = failure(NudoApiExceptionKind.timeout);
      expect(errorMessage(tEn, lost), tEn.errors.timeout);
    });

    test('ambiguous by entity', () {
      String en(String? entity) => errorMessage(
        tEn,
        coded('ambiguous', entity: entity, reference: 'ab', kind: NudoApiExceptionKind.conflict),
      );
      expect(en('task'), "The prefix 'ab' matches more than one task");
      expect(en(null), "The prefix 'ab' matches more than one task");
      expect(en('comment'), "The prefix 'ab' matches more than one comment");
      expect(en('link'), "The prefix 'ab' matches more than one link");
      expect(en('device'), "The prefix 'ab' matches more than one device");
      final es = coded(
        'ambiguous',
        entity: 'device',
        reference: 'ab',
        kind: NudoApiExceptionKind.conflict,
      );
      expect(errorMessage(tEs, es), "El prefijo 'ab' coincide con más de un dispositivo");
    });

    test('ambiguous takes the prefix from the text of an older server', () {
      final e = coded(
        'ambiguous',
        error: "prefix 'zz' matches more than one task",
        kind: NudoApiExceptionKind.conflict,
      );
      expect(errorMessage(tEn, e), "The prefix 'zz' matches more than one task");
    });

    test('no_project', () {
      final e = coded(
        'no_project',
        error: "'/tmp/x' is not inside a git repo",
        kind: NudoApiExceptionKind.notFound,
      );
      expect(errorMessage(tEn, e), "'/tmp/x' is not inside a git repo or an initialized project");
      expect(errorMessage(tEs, e), startsWith("'/tmp/x' no está dentro de un repositorio git"));
    });

    final fields = <(String, String, String)>[
      ("a task title can't contain control characters", 'A task title', 'El título de una tarea'),
      (
        "task notes can't contain control characters other than line breaks and tabs",
        'Task notes',
        'Las notas de una tarea',
      ),
      (
        "a project name can't contain control characters",
        'A project name',
        'El nombre de un proyecto',
      ),
      (
        "a label name can't contain control characters",
        'A label name',
        'El nombre de una etiqueta',
      ),
      (
        "a comment can't contain control characters other than line breaks and tabs",
        'A comment can',
        'Un comentario no puede',
      ),
      (
        "a comment author can't contain control characters",
        'A comment author',
        'El autor de un comentario',
      ),
      (
        "a device name can't contain control characters",
        'A device name',
        'El nombre de un dispositivo',
      ),
      ("a stage name can't contain control characters", 'A stage name', 'El nombre de una etapa'),
      ("a user name can't contain control characters", 'A user name', 'El nombre de un usuario'),
    ];
    for (final (rule, en, es) in fields) {
      test('control_character: $rule', () {
        final e = coded('control_character', error: '$rule (found U+0007)');
        expect(errorMessage(tEn, e), allOf(startsWith(en), endsWith('(found U+0007)')));
        expect(errorMessage(tEs, e), allOf(startsWith(es), endsWith('(se encontró U+0007)')));
      });
    }

    test('control_character of an unknown shape falls back to the text', () {
      final e = coded('control_character', error: 'something else');
      expect(errorMessage(tEn, e), 'something else');
    });
  });

  group('fallbacks', () {
    test('an unknown code shows the server text', () {
      final e = coded('quota_exceeded', error: 'over the quota');
      expect(errorMessage(tEn, e), 'over the quota');
      expect(errorMessage(tEs, e), 'over the quota');
    });

    test('a failure without a body is generic', () {
      final e = failure(NudoApiExceptionKind.server);
      expect(errorMessage(tEn, e), 'Something went wrong');
      expect(errorMessage(tEs, e), 'Algo ha ido mal');
    });

    test('anything that is not a NudoApiException is generic', () {
      expect(errorMessage(tEn, StateError('x')), 'Something went wrong');
      expect(errorMessage(tEs, 'boom'), 'Algo ha ido mal');
    });
  });
}
