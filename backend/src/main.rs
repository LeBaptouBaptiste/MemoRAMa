use std::{env, process::ExitCode};

use memorama::{app, healthcheck};
use tokio::{net::TcpListener, signal};

const DEFAULT_PORT: u16 = 8080;

fn port() -> u16 {
    env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(DEFAULT_PORT)
}

#[tokio::main]
async fn main() -> ExitCode {
    if env::args().nth(1).as_deref() == Some("healthcheck") {
        return if healthcheck::probe(port()).await {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        };
    }

    tracing_subscriber::fmt().init();
    let listener = match TcpListener::bind(("0.0.0.0", port())).await {
        Ok(listener) => listener,
        Err(error) => {
            tracing::error!(%error, port = port(), "cannot bind");
            return ExitCode::FAILURE;
        }
    };
    tracing::info!(port = port(), "listening");
    if let Err(error) = axum::serve(listener, app())
        .with_graceful_shutdown(shutdown_signal())
        .await
    {
        tracing::error!(%error, "server stopped");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut sig) = signal::unix::signal(signal::unix::SignalKind::terminate()) {
            sig.recv().await;
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! {
        () = ctrl_c => {},
        () = terminate => {},
    }
}
