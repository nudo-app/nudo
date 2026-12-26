import 'package:nudo_api/nudo_api.dart';

/// Whether the write that threw [error] may have been applied: the server did not say that
/// it refused it.
bool isResultUnknown(Object error) =>
    error is! NudoApiException ||
    switch (error.kind) {
      NudoApiExceptionKind.invalid ||
      NudoApiExceptionKind.conflict ||
      NudoApiExceptionKind.notFound ||
      NudoApiExceptionKind.unauthorized ||
      NudoApiExceptionKind.sessionRevoked ||
      NudoApiExceptionKind.forbidden ||
      NudoApiExceptionKind.tooManyAttempts ||
      NudoApiExceptionKind.serverTooOld => false,
      _ => true,
    };
