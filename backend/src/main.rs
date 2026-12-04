use std::{env, path::PathBuf, process::ExitCode};

use memorama::{AppState, app, healthcheck};
use tokio::{net::TcpListener, signal};

const DEFAULT_PORT: u16 = 8080;
const DEFAULT_DATA_DIR: &str = "data";

fn port() -> u16 {
    env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(DEFAULT_PORT)
}

#[tokio::main]
async fn main() -> ExitCode {
    if env::args().nth(1).as_deref() == Some("healthcheck") {
        let path = env::args().nth(2);
        let path = path.as_deref().unwrap_or(healthcheck::HEALTH_PATH);
        return if healthcheck::probe(port(), path).await {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        };
    }

    tracing_subscriber::fmt().init();
    let Some(state) = open_state().await else {
        return ExitCode::FAILURE;
    };
    state.spawn_sweeper();
    let listener = match TcpListener::bind(("0.0.0.0", port())).await {
        Ok(listener) => listener,
        Err(error) => {
            tracing::error!(%error, port = port(), "cannot bind");
            return ExitCode::FAILURE;
        }
    };
    tracing::info!(port = port(), "listening");
    if let Err(error) = axum::serve(listener, app(state))
        .with_graceful_shutdown(shutdown_signal())
        .await
    {
        tracing::error!(%error, "server stopped");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

/// Charge les donnees de DATA_DIR et, si ADMIN_PASSWORD est fourni, le compte de moderation.
async fn open_state() -> Option<AppState> {
    let dir =
        env::var_os("DATA_DIR").map_or_else(|| PathBuf::from(DEFAULT_DATA_DIR), PathBuf::from);
    let state = match AppState::open(&dir) {
        Ok(state) => state,
        Err(error) => {
            tracing::error!(%error, dir = %dir.display(), "cannot open data");
            return None;
        }
    };
    if let Ok(password) = env::var("ADMIN_PASSWORD") {
        if state.ensure_admin(password).await.is_err() {
            tracing::error!("cannot set up the admin account");
            return None;
        }
        tracing::info!("admin account ready");
    }
    with_mcp_writes(state)
}

/// Si MCP_TOKEN est fourni, l'assistant IA peut ecrire par MCP ; sinon, lecture seule.
fn with_mcp_writes(state: AppState) -> Option<AppState> {
    let Ok(token) = env::var("MCP_TOKEN") else {
        return Some(state);
    };
    match state.with_mcp_token(&token) {
        Ok(state) => {
            tracing::info!("mcp writes enabled");
            Some(state)
        }
        Err(_) => {
            tracing::error!("MCP_TOKEN is too short");
            None
        }
    }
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
