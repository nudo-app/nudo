import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/services/error_wire.dart';
import 'package:nudo_api/nudo_api.dart';

/// The text to show a person for a failure, in the language of [t].
///
/// Mirrors the CLI (`crates/nudo-cli/src/error.rs`): the network kinds first, then `invalid`
/// by `reason`, `not_found` and `ambiguous` by `entity`, the other known `code`s, and the
/// server's own English text for anything this build has no message for. A failure that is
/// not a [NudoApiException] gets a generic message.
String errorMessage(Translations t, Object error) {
  if (error is! NudoApiException) return t.errors.generic;
  return _network(t, error) ?? _body(t, error.body) ?? error.body?.error ?? t.errors.generic;
}

String? _network(Translations t, NudoApiException e) {
  switch (e.kind) {
    case NudoApiExceptionKind.unreachable:
      return t.errors.unreachable;
    case NudoApiExceptionKind.timeout:
      // The server's 408 says that nothing changed, which a lost answer cannot.
      final answered = ErrorCode.parse(e.body?.code) == ErrorCode.requestTimeout;
      return answered ? null : t.errors.timeout;
    case NudoApiExceptionKind.serverTooOld:
      return t.errors.serverTooOld(have: e.have ?? '?', need: e.need ?? '?');
    case NudoApiExceptionKind.badResponse:
      return t.errors.badResponse;
    case NudoApiExceptionKind.tooManyAttempts:
      final wait = e.retryAfter;
      if (wait == null) return t.errors.tooManyAttempts;
      final minutes = (wait.inSeconds / 60).ceil().clamp(1, 1 << 30);
      return t.errors.tooManyAttemptsWait(minutes: minutes);
    default:
      return null;
  }
}

String? _body(Translations t, ErrorBody? body) {
  final code = ErrorCode.parse(body?.code);
  if (body == null || code == null) return null;
  final e = t.errors;
  return switch (code) {
    ErrorCode.invalid => _reason(t, body),
    ErrorCode.notFound => _notFound(t, body),
    ErrorCode.ambiguous => _ambiguous(t, body),
    ErrorCode.noProject => _quoted(body.error)?.let((path) => e.noProject(path: path)),
    ErrorCode.unauthorized => e.unauthorized,
    ErrorCode.sessionRevoked => e.sessionRevoked,
    ErrorCode.invalidCode => e.invalidCode,
    ErrorCode.authDisabled => e.authDisabled,
    ErrorCode.forbidden => e.forbidden,
    // They name no one on the wire: the page that sent the name words them.
    ErrorCode.nameTaken || ErrorCode.keyTaken || ErrorCode.labelExists => null,
    ErrorCode.tooManyAttempts => e.tooManyAttempts,
    ErrorCode.payloadTooLarge => e.payloadTooLarge,
    ErrorCode.requestTimeout => e.requestTimeout,
    ErrorCode.stageInUse => _stageInUse(t, body.error),
    ErrorCode.notesChanged => e.notesChanged,
    ErrorCode.openQuestions => e.openQuestions,
    ErrorCode.dependencyCycle => e.dependencyCycle,
    ErrorCode.controlCharacter => _controlCharacter(t, body.error),
  };
}

/// A reason whose values are missing falls back to the server's text, like an unknown one.
String? _reason(Translations t, ErrorBody body) {
  final reason = ErrorReason.parse(body.reason);
  if (reason == null) return null;
  final r = t.errors.reason;
  final a = body.args;
  return switch (reason) {
    ErrorReason.idTooShort =>
      a.id == null || a.min == null ? null : r.idTooShort(id: a.id!, min: a.min!),
    ErrorReason.invalidId => a.id == null ? null : r.invalidId(id: a.id!),
    ErrorReason.titleEmpty => r.titleEmpty,
    ErrorReason.titleTooLong =>
      a.max == null || a.chars == null ? null : r.titleTooLong(max: a.max!, chars: a.chars!),
    ErrorReason.parentInOtherProject => r.parentInOtherProject,
    ErrorReason.subtaskTooDeep => r.subtaskTooDeep,
    ErrorReason.ownParent => r.ownParent,
    ErrorReason.parentHasSubtasks => r.parentHasSubtasks,
    ErrorReason.underOwnSubtask => r.underOwnSubtask,
    ErrorReason.commentEmpty => r.commentEmpty,
    ErrorReason.labelAddedAndRemoved => r.labelAddedAndRemoved,
    ErrorReason.unrecognizedDate => a.input?.let((input) => r.unrecognizedDate(input: input)),
    ErrorReason.unrecognizedTime => a.input?.let((input) => r.unrecognizedTime(input: input)),
  };
}

String? _notFound(Translations t, ErrorBody body) {
  final e = t.errors;
  final entity = ErrorEntity.parse(body.entity);
  final reference = body.reference;
  if (entity != null && reference != null) {
    return switch (entity) {
      ErrorEntity.task => e.notFoundTask(reference: reference),
      ErrorEntity.project => e.notFoundProject(reference: reference),
      ErrorEntity.comment => e.notFoundComment(reference: reference),
      ErrorEntity.link => e.notFoundLink(reference: reference),
      ErrorEntity.device => e.notFoundDevice(reference: reference),
      ErrorEntity.label => e.notFoundLabel(reference: reference),
      ErrorEntity.projectPath => e.notFoundProjectPath(reference: reference),
      ErrorEntity.dependency => e.notFoundDependency(reference: reference),
      ErrorEntity.user => e.notFoundUser(reference: reference),
    };
  }
  // An older server, or an entity this build does not know: cut it from the text.
  if (!body.error.startsWith(notFoundPrefix)) return null;
  return e.notFound(what: body.error.substring(notFoundPrefix.length));
}

String? _ambiguous(Translations t, ErrorBody body) {
  final e = t.errors;
  final prefix = body.reference ?? _quoted(body.error);
  if (prefix == null) return null;
  return switch (ErrorEntity.parse(body.entity)) {
    ErrorEntity.comment => e.ambiguousComment(prefix: prefix),
    ErrorEntity.link => e.ambiguousLink(prefix: prefix),
    ErrorEntity.device => e.ambiguousDevice(prefix: prefix),
    _ => e.ambiguous(prefix: prefix),
  };
}

// What the server says, to read the values from.
final _stageInUseText = RegExp(r"^stage '(.+)' has (\d+) task"); // i18n-ignore: a pattern, not text

String? _stageInUse(Translations t, String message) {
  final found = _stageInUseText.firstMatch(message);
  return found == null ? null : t.errors.stageInUse(stage: found.group(1)!, tasks: found.group(2)!);
}

String? _controlCharacter(Translations t, String message) {
  final e = t.errors;
  final parsed = ControlField.parse(message);
  if (parsed == null) return null;
  final (field, char) = parsed;
  return switch (field) {
    ControlField.title => e.controlCharacterTitle(char: char),
    ControlField.notes => e.controlCharacterNotes(char: char),
    ControlField.projectName => e.controlCharacterProjectName(char: char),
    ControlField.label => e.controlCharacterLabel(char: char),
    ControlField.comment => e.controlCharacterComment(char: char),
    ControlField.author => e.controlCharacterAuthor(char: char),
    ControlField.deviceName => e.controlCharacterDeviceName(char: char),
    ControlField.stageName => e.controlCharacterStageName(char: char),
    ControlField.userName => e.controlCharacterUserName(char: char),
  };
}

/// The text between the first and the last quote mark.
String? _quoted(String text) {
  final start = text.indexOf('\'') + 1;
  final end = text.lastIndexOf('\'');
  return start > 0 && start <= end ? text.substring(start, end) : null;
}

extension on String {
  R let<R>(R Function(String) f) => f(this);
}
