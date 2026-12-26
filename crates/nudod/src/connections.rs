//! The connection loop, in place of `axum::serve`, which does not let the time the headers
//! of a request may take to arrive be limited.

use std::io;
use std::net::SocketAddr;
use std::time::Duration;

use axum::Router;
use axum::extract::connect_info::IntoMakeServiceWithConnectInfo;
use axum::serve::Listener;
use hyper::server::conn::http1;
use hyper_util::rt::{TokioIo, TokioTimer};
use hyper_util::server::graceful::GracefulShutdown;
use hyper_util::service::TowerToHyperService;
use tokio::net::TcpListener;
use tower::Service;

use crate::AppState;
use crate::cli::shutdown_signal;

/// How long the headers of a request have to arrive. It counts from when the server starts
/// waiting for them, so it also closes idle connections.
pub(crate) const HEADER_TIMEOUT: Duration = Duration::from_secs(30);

/// How the server stopped: every connection finished, or the drain timed out.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Drain {
    Finished,
    TimedOut,
}

/// Serves until a shutdown is requested, then gives open connections `drain` to finish.
/// Connections still open after that are not waited for: they close when the runtime
/// shuts down as `nudod` exits.
pub(crate) async fn serve_until_shutdown(
    listener: TcpListener,
    app: IntoMakeServiceWithConnectInfo<Router, SocketAddr>,
    state: AppState,
    drain: Duration,
    header_timeout: Duration,
) -> io::Result<Drain> {
    let watcher = state.clone();
    let serving = serve(listener, app, state, header_timeout);
    tokio::select! {
        () = serving => Ok(Drain::Finished),
        () = async {
            watcher.shutdown_requested().await;
            tokio::time::sleep(drain).await;
        } => {
            tracing::warn!("open connections did not finish in {drain:?}; closing them");
            Ok(Drain::TimedOut)
        }
    }
}

/// Accepts connections until a shutdown is requested, then waits for the open ones.
async fn serve(
    mut listener: TcpListener,
    mut app: IntoMakeServiceWithConnectInfo<Router, SocketAddr>,
    state: AppState,
    header_timeout: Duration,
) {
    let mut http = http1::Builder::new();
    http.timer(TokioTimer::new())
        .header_read_timeout(header_timeout);
    let graceful = GracefulShutdown::new();
    let signal = shutdown_signal(state.clone());
    tokio::pin!(signal);

    loop {
        // axum's accept, which logs errors and retries.
        let (stream, peer) = tokio::select! {
            accepted = Listener::accept(&mut listener) => accepted,
            () = &mut signal => break,
        };
        let Ok(service) = app.call(peer).await;
        let connection =
            http.serve_connection(TokioIo::new(stream), TowerToHyperService::new(service));
        let connection = graceful.watch(connection);
        tokio::spawn(async move {
            if let Err(err) = connection.await {
                tracing::trace!("connection from {peer} failed: {err}");
            }
        });
    }

    drop(listener);
    graceful.shutdown().await;
}

#[cfg(test)]
mod tests {
    use std::convert::Infallible;

    use axum::body::{Body, Bytes};
    use axum::extract::ConnectInfo;
    use axum::routing::get;
    use nudo_core::Store;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpStream;
    use tokio::task::JoinHandle;
    use tokio::time::{sleep, timeout};

    use super::*;

    /// The header deadline of these tests.
    const SHORT: Duration = Duration::from_millis(400);
    /// Long enough that a test only sees it when something hangs.
    const PATIENCE: Duration = Duration::from_secs(5);

    struct Server {
        addr: SocketAddr,
        state: AppState,
        task: JoinHandle<io::Result<Drain>>,
    }

    async fn start() -> Server {
        let slow = || async {
            sleep(SHORT * 2).await;
            "done"
        };
        // A stream with one chunk before the deadline and one after it, as `/events`.
        let events = || async {
            let chunks = futures_util::stream::unfold(0, |n| async move {
                if n == 2 {
                    return None;
                }
                sleep(SHORT * 2 * n).await;
                Some((Ok::<_, Infallible>(Bytes::from(format!("event{n}"))), n + 1))
            });
            Body::from_stream(chunks)
        };
        let app = Router::new()
            .route(
                "/peer",
                get(|ConnectInfo(peer): ConnectInfo<SocketAddr>| async move { peer.to_string() }),
            )
            .route("/slow", get(slow))
            .route("/events", get(events))
            .into_make_service_with_connect_info::<SocketAddr>();

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let state = AppState::new(Store::open_in_memory().unwrap(), None);
        let task = tokio::spawn(serve_until_shutdown(
            listener,
            app,
            state.clone(),
            PATIENCE * 2,
            SHORT,
        ));
        Server { addr, state, task }
    }

    async fn send(addr: SocketAddr, bytes: &str) -> TcpStream {
        let mut client = TcpStream::connect(addr).await.unwrap();
        client.write_all(bytes.as_bytes()).await.unwrap();
        client
    }

    /// Everything the server sends until it closes the connection.
    async fn until_closed(client: &mut TcpStream) -> String {
        let mut received = Vec::new();
        timeout(PATIENCE, client.read_to_end(&mut received))
            .await
            .expect("the connection stayed open")
            .unwrap();
        String::from_utf8(received).unwrap()
    }

    /// Reads until the response received so far contains `text`.
    async fn until(client: &mut TcpStream, text: &str) {
        let mut received = Vec::new();
        timeout(PATIENCE, async {
            while !String::from_utf8_lossy(&received).contains(text) {
                assert_ne!(client.read_buf(&mut received).await.unwrap(), 0);
            }
        })
        .await
        .expect("the response did not arrive");
    }

    fn request(path: &str, extra: &str) -> String {
        format!("GET {path} HTTP/1.1\r\nHost: localhost\r\n{extra}\r\n")
    }

    #[tokio::test]
    async fn headers_that_do_not_arrive_in_time_close_the_connection() {
        let server = start().await;

        let mut silent = send(server.addr, "").await;
        assert_eq!(until_closed(&mut silent).await, "");

        let mut half = send(server.addr, "GET /peer HTTP/1.1\r\nHost: local").await;
        assert_eq!(until_closed(&mut half).await, "");

        // A byte now and then does not restart the deadline.
        let (mut read, mut write) = TcpStream::connect(server.addr).await.unwrap().into_split();
        let drip = tokio::spawn(async move {
            while write.write_all(b"G").await.is_ok() {
                sleep(SHORT / 8).await;
            }
        });
        let mut received = Vec::new();
        // The close may arrive as a reset, since bytes are still on their way.
        let _ = timeout(PATIENCE, read.read_to_end(&mut received))
            .await
            .expect("the connection stayed open");
        drip.abort();
    }

    #[tokio::test]
    async fn an_idle_connection_is_closed_and_each_request_restarts_the_deadline() {
        let server = start().await;
        let mut client = TcpStream::connect(server.addr).await.unwrap();
        let peer = client.local_addr().unwrap().to_string();

        let started = std::time::Instant::now();
        // Together these outlast the deadline.
        for _ in 0..4 {
            sleep(SHORT / 2).await;
            client
                .write_all(request("/peer", "").as_bytes())
                .await
                .unwrap();
            until(&mut client, &peer).await;
        }
        assert!(started.elapsed() >= SHORT * 2);
        assert_eq!(until_closed(&mut client).await, "");
    }

    #[tokio::test]
    async fn a_stream_and_a_slow_response_outlive_the_deadline() {
        let server = start().await;
        for (path, last) in [("/events", "event1"), ("/slow", "done")] {
            let mut client = send(server.addr, &request(path, "Connection: close\r\n")).await;
            let response = until_closed(&mut client).await;
            assert!(response.contains(last), "{path}: {response}");
        }
    }

    #[tokio::test]
    async fn a_shutdown_lets_the_request_in_progress_finish() {
        let server = start().await;
        let mut client = send(server.addr, &request("/slow", "")).await;
        sleep(SHORT / 2).await;
        server.state.shutdown();
        assert!(until_closed(&mut client).await.ends_with("done"));
        let drain = timeout(PATIENCE, server.task).await.unwrap().unwrap();
        assert_eq!(drain.unwrap(), Drain::Finished);
    }

    #[tokio::test]
    async fn a_shutdown_does_not_wait_for_a_connection_that_sent_nothing() {
        let server = start().await;
        let mut silent = send(server.addr, "").await;
        sleep(SHORT / 4).await;
        let started = std::time::Instant::now();
        server.state.shutdown();
        let drain = timeout(PATIENCE, server.task).await.unwrap().unwrap();
        assert_eq!(drain.unwrap(), Drain::Finished);
        assert!(started.elapsed() < SHORT / 2, "the deadline closed it");
        assert_eq!(until_closed(&mut silent).await, "");
    }
}
