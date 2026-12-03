use axum::{
    http::{StatusCode, Uri, header},
    response::{IntoResponse, Response},
};
use rust_embed::RustEmbed;

// Front SvelteKit (adapter-static) compile dans le binaire.
// allow_missing : `cargo test` doit tourner sans build du front.
#[derive(RustEmbed)]
#[folder = "../frontend/build"]
#[allow_missing = true]
struct Assets;

const SPA_ENTRY: &str = "index.html";

pub async fn serve(uri: Uri) -> Response {
    let path = uri.path().trim_start_matches('/');
    if path.starts_with("api/") {
        return StatusCode::NOT_FOUND.into_response();
    }
    match Assets::get(path).filter(|_| !path.is_empty()) {
        Some(file) => file_response(path, file),
        // Route client : la SPA gere elle-meme le chemin
        None => match Assets::get(SPA_ENTRY) {
            Some(file) => file_response(SPA_ENTRY, file),
            None => StatusCode::NOT_FOUND.into_response(),
        },
    }
}

fn file_response(path: &str, file: rust_embed::EmbeddedFile) -> Response {
    let mime = mime_guess::from_path(path).first_or_octet_stream();
    // Les fichiers de _app/immutable ont un hash dans le nom : cache long
    let cache = if path.starts_with("_app/immutable/") {
        "public, max-age=31536000, immutable"
    } else {
        "no-cache"
    };
    (
        [
            (header::CONTENT_TYPE, mime.as_ref()),
            (header::CACHE_CONTROL, cache),
        ],
        file.data,
    )
        .into_response()
}
