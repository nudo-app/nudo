import 'package:nudo_api/nudo_api.dart';

/// The API level of nudod the app needs (ADR 0051): the app creates its tasks with an id of
/// its own from the start (ADR 0068), so it needs [apiVersionClientIds]. It is checked when
/// pairing, not at startup, so that starting does not depend on the network.
const appMinApiVersion = apiVersionClientIds;
