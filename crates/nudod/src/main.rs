use std::net::{IpAddr, SocketAddr};
use std::path::PathBuf;
use std::process::Command;

use clap::Parser;
use nudo_core::Store;
use nudod::{AppState, router};

/// nudo server: owns the task database and serves the HTTP API.
#[derive(Parser)]
#[command(version)]
struct Args {
    /// SQLite database file (created if missing).
    #[arg(long, env = "NUDO_DB", default_value = "nudo.db")]
    db: PathBuf,

    /// Address to listen on. Use `tailscale:<port>` to bind only to this machine's
    /// Tailscale IPv4 address.
    #[arg(long, env = "NUDO_LISTEN", default_value = "127.0.0.1:7878")]
    listen: String,

    /// Optional bearer token required by every route except `/health`.
    #[arg(long, env = "NUDO_TOKEN", hide_env_values = true)]
    token: Option<String>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt().init();
    let args = Args::parse();

    let addr = listen_addr(&args.listen)?;
    let store = Store::open(&args.db)?;
    let state = AppState::new(store, args.token.clone());

    if args.token.is_none() && !addr.ip().is_loopback() {
        tracing::warn!(
            "listening on {addr} without a token: anyone who can reach it has full access"
        );
    }

    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!("nudod listening on {addr}, database {}", args.db.display());
    axum::serve(listener, router(state))
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
}

fn listen_addr(listen: &str) -> Result<SocketAddr, Box<dyn std::error::Error>> {
    let Some(port) = listen.strip_prefix("tailscale:") else {
        return Ok(listen.parse()?);
    };
    let out = Command::new("tailscale").args(["ip", "-4"]).output()?;
    if !out.status.success() {
        return Err(format!(
            "`tailscale ip -4` failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        )
        .into());
    }
    let ip: IpAddr = String::from_utf8(out.stdout)?
        .lines()
        .next()
        .ok_or("`tailscale ip -4` returned no address")?
        .trim()
        .parse()?;
    Ok(SocketAddr::new(ip, port.parse()?))
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut sig) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            sig.recv().await;
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
    tracing::info!("shutting down");
}
