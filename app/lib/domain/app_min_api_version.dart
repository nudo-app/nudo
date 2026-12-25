import 'package:nudo_api/nudo_api.dart';

/// The API level of nudod the app needs (ADR 0051): it reads the hash of the notes of every
/// task and saves them on condition that they have not changed (ADR 0115), so it needs
/// [apiVersionNotesPrecondition]. It is checked when pairing, not at startup, so that starting
/// does not depend on the network.
const appMinApiVersion = apiVersionNotesPrecondition;
