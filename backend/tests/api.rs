use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use tower::ServiceExt;

async fn get(path: &str) -> (StatusCode, String) {
    let response = memorama::app(memorama::AppState::in_memory())
        .oneshot(Request::get(path).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let body = response.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8_lossy(&body).into_owned())
}

#[tokio::test]
async fn health_is_ok() {
    let (status, body) = get("/health").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, r#"{"status":"ok"}"#);
}

#[tokio::test]
async fn unknown_api_route_is_404_not_spa() {
    let (status, _) = get("/api/nope").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn lists_rom_cells_with_hex_addresses() {
    let (status, body) = get("/api/cells").await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        body.starts_with(r#"[{"address":"0x00","zone":"rom""#),
        "{body}"
    );
}

#[tokio::test]
async fn reads_a_cell_by_hex_address() {
    let (status, body) = get("/api/cells/0x01").await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains(r#""address":"0x01""#), "{body}");
    assert!(body.contains(r#""summary":"#), "{body}");
}

#[tokio::test]
async fn empty_cell_is_a_problem_404() {
    let (status, body) = get("/api/cells/0xFF").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(body.contains("0xFF"), "{body}");
}

#[tokio::test]
async fn invalid_address_is_a_problem_400() {
    let (status, _) = get("/api/cells/0x1FF").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn lists_the_themed_rooms() {
    let (status, body) = get("/api/rooms").await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.starts_with(r#"["energy","#), "{body}");
}
