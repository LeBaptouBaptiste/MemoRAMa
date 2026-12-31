use std::io::Read;

use axum::{
    http::{HeaderMap, StatusCode, Uri, header},
    response::{IntoResponse, Response},
};
use flate2::read::GzDecoder;
use rust_embed::{EmbeddedFile, RustEmbed};

use crate::{cells::address::Address, problem::Problem};

// Front SvelteKit (adapter-static) compile dans le binaire.
// allow_missing : `cargo test` doit tourner sans build du front.
#[derive(RustEmbed)]
#[folder = "../frontend/build"]
#[allow_missing = true]
struct Assets;

const SPA_ENTRY: &str = "index.html";
// L'image embarque les fichiers texte deja compresses (`npm run compress`) : moins d'octets dans
// le binaire et sur le reseau, et aucune compression a refaire a chaque requete
const GZIP_SUFFIX: &str = ".gz";
const GZIP: &str = "gzip";

struct Asset {
    /// Chemin d'origine, qui donne le type MIME.
    path: String,
    file: EmbeddedFile,
    gzipped: bool,
}

fn find(path: &str) -> Option<Asset> {
    if path.is_empty() {
        return None;
    }
    let asset = |name: String, gzipped| {
        Assets::get(&name).map(|file| Asset {
            path: path.to_owned(),
            file,
            gzipped,
        })
    };
    asset(path.to_owned(), false).or_else(|| asset(format!("{path}{GZIP_SUFFIX}"), true))
}

/// Le client accepte-t-il gzip ? (`gzip;q=0` vaut refus.)
fn accepts_gzip(headers: &HeaderMap) -> bool {
    headers
        .get_all(header::ACCEPT_ENCODING)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(','))
        .any(|coding| {
            let mut parts = coding.split(';').map(str::trim);
            let name = parts.next().unwrap_or_default();
            let refused = parts.any(|param| param.replace(' ', "") == "q=0");
            (name.eq_ignore_ascii_case(GZIP) || name == "*") && !refused
        })
}

fn gunzip(data: &[u8]) -> std::io::Result<Vec<u8>> {
    let mut plain = Vec::new();
    GzDecoder::new(data).read_to_end(&mut plain)?;
    Ok(plain)
}

/// Pages du front : l'accueil et une case (`routes/[address]`).
fn is_page(path: &str) -> bool {
    path.is_empty() || Address::parse(path).is_some()
}

pub async fn serve(uri: Uri, headers: HeaderMap) -> Response {
    let path = uri.path().trim_start_matches('/');
    if path.starts_with("api/") {
        return StatusCode::NOT_FOUND.into_response();
    }
    let client_gzip = accepts_gzip(&headers);
    if let Some(asset) = find(path) {
        return respond(StatusCode::OK, asset, client_gzip);
    }
    // Ailleurs, la SPA affiche son erreur, mais avec un 404 : un 200 sur /.env ou /wp-admin
    // fait croire aux robots qu'ils ont trouve quelque chose, et ils insistent
    let status = if is_page(path) {
        StatusCode::OK
    } else {
        StatusCode::NOT_FOUND
    };
    match find(SPA_ENTRY) {
        Some(entry) => respond(status, entry, client_gzip),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

fn respond(status: StatusCode, asset: Asset, client_gzip: bool) -> Response {
    let mime = mime_guess::from_path(&asset.path).first_or_octet_stream();
    // Les fichiers de _app/immutable ont un hash dans le nom : cache long
    let cache = if asset.path.starts_with("_app/immutable/") {
        "public, max-age=31536000, immutable"
    } else {
        "no-cache"
    };
    let common = [
        (header::CONTENT_TYPE, mime.as_ref().to_owned()),
        (header::CACHE_CONTROL, cache.to_owned()),
        (header::VARY, header::ACCEPT_ENCODING.as_str().to_owned()),
    ];
    if !asset.gzipped {
        return (status, common, asset.file.data).into_response();
    }
    if client_gzip {
        return (
            status,
            common,
            [(header::CONTENT_ENCODING, GZIP)],
            asset.file.data,
        )
            .into_response();
    }
    // Client sans gzip (rare) : on decompresse pour lui
    match gunzip(&asset.file.data) {
        Ok(plain) => (status, common, plain).into_response(),
        Err(error) => Problem::internal(error).into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderValue;
    use flate2::{Compression, write::GzEncoder};
    use std::io::Write;

    fn encoding(value: &'static str) -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert(header::ACCEPT_ENCODING, HeaderValue::from_static(value));
        headers
    }

    #[test]
    fn reads_accept_encoding() {
        assert!(accepts_gzip(&encoding("gzip, deflate, br, zstd")));
        assert!(accepts_gzip(&encoding("br;q=1.0, GZIP;q=0.8")));
        assert!(accepts_gzip(&encoding("*")));
        assert!(!accepts_gzip(&encoding("gzip;q=0, br")));
        assert!(!accepts_gzip(&encoding("identity")));
        assert!(!accepts_gzip(&HeaderMap::new()));
    }

    #[test]
    fn only_the_home_and_the_cells_are_pages() {
        for path in ["", "0x00", "0x1F", "ff"] {
            assert!(is_page(path), "{path}");
        }
        for path in [".env", ".git/config", "wp-admin/", "admin", "0x100"] {
            assert!(!is_page(path), "{path}");
        }
    }

    #[test]
    fn gunzip_restores_the_original() {
        let mut encoder = GzEncoder::new(Vec::new(), Compression::best());
        encoder
            .write_all(b"<!doctype html><title>MemoRAMa</title>")
            .unwrap();
        let compressed = encoder.finish().unwrap();
        assert_eq!(
            gunzip(&compressed).unwrap(),
            b"<!doctype html><title>MemoRAMa</title>"
        );
        assert!(gunzip(b"pas du gzip").is_err());
    }
}
