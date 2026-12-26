/// The names nudod puts in an error body (`code`, `reason`, `entity` and the keys of
/// `args`), as Dart types, so that the presentation layer words them without literals.
///
/// Every name is a text on the wire, not an enum: a name this build does not know parses
/// to `null` and the caller falls back to the server's own text.
library;

/// The `code` of an error body that has a message of its own in the app.
enum ErrorCode {
  invalid('invalid'),
  notFound('not_found'),
  ambiguous('ambiguous'),
  noProject('no_project'),
  unauthorized('unauthorized'),
  sessionRevoked('session_revoked'),
  invalidCode('invalid_code'),
  authDisabled('auth_disabled'),
  forbidden('forbidden'),
  nameTaken('name_taken'),
  keyTaken('key_taken'),
  labelExists('label_exists'),
  stageInUse('stage_in_use'),
  tooManyAttempts('too_many_attempts'),
  payloadTooLarge('payload_too_large'),
  requestTimeout('request_timeout'),
  notesChanged('notes_changed'),
  openQuestions('open_questions'),
  dependencyCycle('dependency_cycle'),
  controlCharacter('control_character');

  const ErrorCode(this.wire);

  final String wire;

  static ErrorCode? parse(String? wire) => _byWire(values, (c) => c.wire, wire);
}

/// The `reason` of an `invalid` error (`Rejection::reason` in nudo_core).
enum ErrorReason {
  idTooShort('id_too_short'),
  invalidId('invalid_id'),
  titleEmpty('title_empty'),
  titleTooLong('title_too_long'),
  parentInOtherProject('parent_in_other_project'),
  subtaskTooDeep('subtask_too_deep'),
  ownParent('own_parent'),
  parentHasSubtasks('parent_has_subtasks'),
  underOwnSubtask('under_own_subtask'),
  commentEmpty('comment_empty'),
  labelAddedAndRemoved('label_added_and_removed'),
  unrecognizedDate('unrecognized_date'),
  unrecognizedTime('unrecognized_time');

  const ErrorReason(this.wire);

  final String wire;

  static ErrorReason? parse(String? wire) => _byWire(values, (r) => r.wire, wire);
}

/// What a `not_found` or `ambiguous` error was about.
enum ErrorEntity {
  task('task'),
  project('project'),
  comment('comment'),
  link('link'),
  device('device'),
  label('label'),
  projectPath('project_path'),
  dependency('dependency'),
  user('user');

  const ErrorEntity(this.wire);

  final String wire;

  static ErrorEntity? parse(String? wire) => _byWire(values, (e) => e.wire, wire);
}

/// The text a `control_character` error is about. The server does not send it by name:
/// its English message starts with the rule the text breaks (`TextField::rule` in
/// nudo_core) and ends `(found X)`, which is how the field is found.
enum ControlField {
  title("a task title can't contain control characters"),
  notes("task notes can't contain control characters other than line breaks and tabs"),
  projectName("a project name can't contain control characters"),
  label("a label name can't contain control characters"),
  comment("a comment can't contain control characters other than line breaks and tabs"),
  author("a comment author can't contain control characters"),
  deviceName("a device name can't contain control characters"),
  stageName("a stage name can't contain control characters"),
  userName("a user name can't contain control characters");

  const ControlField(this.rule);

  final String rule;

  /// The field and the offending character of `message`, or `null` if it has another shape.
  static (ControlField, String)? parse(String message) {
    final found = RegExp(r' \(found (.*)\)$', dotAll: true).firstMatch(message)?.group(1);
    if (found == null) return null;
    for (final field in values) {
      if (message.startsWith('${field.rule} (found ')) return (field, found);
    }
    return null;
  }
}

/// The values of an error body's `args`, by the names the reasons give them.
extension ReasonArgs on Map<String, String> {
  String? get id => this['id'];
  String? get min => this['min'];
  String? get max => this['max'];
  String? get chars => this['chars'];
  String? get input => this['input'];
}

/// The prefix of the English message of a `not_found` error; older servers send no
/// `entity` and the app cuts the subject from the text.
const notFoundPrefix = 'not found: ';

T? _byWire<T>(List<T> values, String Function(T) wire, String? name) {
  for (final value in values) {
    if (wire(value) == name) return value;
  }
  return null;
}
