/// Typed client, wire types and SSE stream of the nudod API.
///
/// The wire types are generated from `nudo_core` (ADR 0067); the client comes with the Dio
/// and Retrofit layer.
library;

export 'src/local_date.dart';
export 'src/local_time.dart';
export 'src/patch.dart';
export 'src/wire/wire.dart';
export 'src/wire_time.dart' show formatUtc, parseUtc;
