/// Riverpod retries a failing provider by default. The snapshot does not: its error is shown
/// with a Retry button, and the live stream reloads it as soon as the server is back.
Duration? noRetry(int retryCount, Object error) => null;
