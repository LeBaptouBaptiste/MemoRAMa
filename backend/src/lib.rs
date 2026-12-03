mod cells;
pub mod healthcheck;
mod problem;
mod static_files;

use axum::{Json, Router, routing::get};
use serde::Serialize;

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

pub fn app() -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/api/info", get(info))
        .merge(cells::routes())
        .fallback(static_files::serve)
}
