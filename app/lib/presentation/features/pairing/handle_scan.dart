import 'package:nudo_api/nudo_api.dart';

/// What a QR read is: the pairing link of `nudo device add`, or `null` if it is something
/// else (another QR in front of the camera), which the scanner ignores with a notice.
PairLink? handleScan(String raw) => PairLink.parse(raw.trim());
