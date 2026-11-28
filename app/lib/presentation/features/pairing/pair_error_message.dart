import 'package:nudo/i18n/strings.g.dart';
import 'package:nudo/presentation/features/pairing/pair_controller.dart';
import 'package:nudo/presentation/l10n/error_message.dart';
import 'package:nudo/services/error_wire.dart';
import 'package:nudo_api/nudo_api.dart';

/// The text for a failure of pairing: the input errors of the app, the `invalid_code` of the
/// server with the way to get another code, and [errorMessage] for the rest (unreachable,
/// too many attempts with its wait, server too old, not a nudo server).
String pairErrorMessage(Translations t, Object error) {
  if (error is PairInputError) {
    return switch (error) {
      PairInputError.invalidUrl => t.pairing.invalidUrl,
      PairInputError.insecureUrl => t.pairing.insecureUrl,
      PairInputError.emptyCode => t.pairing.emptyCode,
    };
  }
  if (error is NudoApiException && ErrorCode.parse(error.code) == ErrorCode.invalidCode) {
    return t.pairing.invalidCode;
  }
  return errorMessage(t, error);
}
