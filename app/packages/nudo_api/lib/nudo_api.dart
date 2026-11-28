/// Typed client, wire types and SSE stream of the nudod API.
///
/// The wire types are generated from `nudo_core` (ADR 0067); the client is Dio and Retrofit.
/// A pure Dart package: the app injects the HTTP adapter and the settings.
library;

export 'src/api_version.dart';
export 'src/events.dart'
    show
        ChangeKind,
        EventsPolicy,
        LiveChanged,
        LiveConnected,
        LiveDisconnected,
        LiveEvent,
        LiveTaskChanged,
        OfflineReason;
export 'src/local_date.dart';
export 'src/local_time.dart';
export 'src/nudo_api.dart';
export 'src/nudo_api_exception.dart';
export 'src/nudo_client.dart';
export 'src/pair_link.dart';
export 'src/patch.dart';
export 'src/server_url.dart';
export 'src/settings.dart';
export 'src/wire/wire.dart';
export 'src/wire_time.dart' show formatUtc, parseUtc;
