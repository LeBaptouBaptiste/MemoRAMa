mod accounts;
mod cells;
pub mod healthcheck;
mod mcp;
mod problem;
mod rate_limit;
mod security_headers;
mod state;
mod static_files;
mod store;

use axum::{Json, Router, extract::DefaultBodyLimit, middleware, routing::get};
use serde::Serialize;

pub use state::{AppState, now_s};

/// Une invention tient en quelques centaines d'octets : inutile d'accepter plus.
pub(crate) const MAX_BODY_BYTES: usize = 16 * 1024;

#[derive(Serialize)]
struct Health {
    status: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Info {
    name: &'static str,
    version: &'static str,
}

async fn health() -> Json<Health> {
    Json(Health { status: "ok" })
}

async fn info() -> Json<Info> {
    Json(Info {
        name: env!("CARGO_PKG_NAME"),
        version: env!("CARGO_PKG_VERSION"),
    })
}

pub fn app(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/api/info", get(info))
        .merge(accounts::routes(&state))
        .merge(cells::routes(&state))
        .merge(mcp::routes(&state))
        .fallback(cells::text::page)
        .layer(DefaultBodyLimit::max(MAX_BODY_BYTES))
        .layer(middleware::map_response(security_headers::add))
        .with_state(state)
}
