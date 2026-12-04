// Mode terminal : `curl site/0x1F` et `curl site/` en texte de 80 colonnes.
use axum::{
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use memorama::{AppState, app};
use tower::ServiceExt;

const CURL: &str = "curl/8.11.1";
const FIREFOX: &str = "Mozilla/5.0 (X11; Linux x86_64; rv:140.0) Gecko/20100101 Firefox/140.0";
const WIDTH: usize = 80;

async fn get(path: &str, agent: &str) -> (StatusCode, String, String) {
    let request = Request::get(path)
        .header(header::USER_AGENT, agent)
        .header(header::HOST, "memorama.test")
        .body(Body::empty())
        .unwrap();
    let response = app(AppState::in_memory()).oneshot(request).await.unwrap();
    let status = response.status();
    let content_type = response
        .headers()
        .get(header::CONTENT_TYPE)
        .map(|value| value.to_str().unwrap().to_owned())
        .unwrap_or_default();
    let body = response.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        content_type,
        String::from_utf8(body.to_vec()).unwrap(),
    )
}

fn assert_fits(text: &str) {
    for line in text.lines() {
        assert!(
            line.chars().count() <= WIDTH,
            "{} colonnes : {line}",
            line.chars().count()
        );
    }
}

#[tokio::test]
async fn curl_gets_a_cell_as_80_column_text() {
    let (status, content_type, text) = get("/0x01", CURL).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(content_type, "text/plain; charset=utf-8");
    assert_fits(&text);
    assert!(text.contains("0x01  ROM, collection permanente"), "{text}");
    assert!(text.contains("Le smartphone à écran tactile"), "{text}");
    assert!(text.contains("-- Dump mémoire --"), "{text}");
    assert!(text.contains("0x01:0000  55 6E 20"), "{text}");
    assert!(text.contains("curl memorama.test/0x00"), "{text}");
    assert!(text.contains("curl memorama.test/0x02"), "{text}");
}

#[tokio::test]
async fn navigation_wraps_around_the_module() {
    let (_, _, text) = get("/0x00", CURL).await;
    assert!(
        text.contains("Précédente : curl memorama.test/0x21"),
        "{text}"
    );
}

#[tokio::test]
async fn curl_gets_the_whole_collection_at_the_root() {
    let (status, _, text) = get("/", CURL).await;
    assert_eq!(status, StatusCode::OK);
    assert_fits(&text);
    let rows = text.lines().filter(|line| line.starts_with("0x")).count();
    assert_eq!(rows, 34);
    assert!(
        text.contains("0x21    2044   Énergie        La fusion raccordée au réseau"),
        "{text}"
    );
}

#[tokio::test]
async fn an_empty_cell_is_a_text_404() {
    let (status, content_type, text) = get("/0x80", CURL).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(content_type.starts_with("text/plain"));
    assert_fits(&text);
    assert!(text.contains("MALLOC"), "{text}");
    assert!(text.contains("0x80:0000  00 00"), "{text}");
}

#[tokio::test]
async fn browsers_and_assets_never_get_the_text_version() {
    let (_, content_type, _) = get("/0x01", FIREFOX).await;
    assert!(!content_type.starts_with("text/plain"), "{content_type}");
    let (_, content_type, _) = get("/favicon.svg", CURL).await;
    assert!(!content_type.starts_with("text/plain"), "{content_type}");
}
