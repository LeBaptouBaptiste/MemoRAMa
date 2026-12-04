use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
};

pub const HEALTH_PATH: &str = "/health";
const OK_STATUS_LINE: &[u8] = b"HTTP/1.1 200";

/// Chemin sondable : absolu, sans espace ni caractere de controle (rien a injecter dans la requete).
fn valid_path(path: &str) -> bool {
    path.starts_with('/') && path.bytes().all(|b| b.is_ascii_graphic())
}

// L'image FROM scratch n'a ni curl ni wget : le binaire sert de sonde.
// `memorama healthcheck` sonde /health ; `memorama healthcheck /api/cells` un autre chemin.
pub async fn probe(port: u16, path: &str) -> bool {
    if !valid_path(path) {
        return false;
    }
    let Ok(mut stream) = TcpStream::connect(("127.0.0.1", port)).await else {
        return false;
    };
    let request = format!("GET {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n");
    if stream.write_all(request.as_bytes()).await.is_err() {
        return false;
    }
    let mut status_line = [0u8; OK_STATUS_LINE.len()];
    stream.read_exact(&mut status_line).await.is_ok() && status_line == OK_STATUS_LINE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_plain_absolute_paths() {
        assert!(valid_path("/health"));
        assert!(valid_path("/api/cells/0x01"));
        for path in ["health", "/a b", "/x\r\nHost: evil", ""] {
            assert!(!valid_path(path), "{path:?}");
        }
    }
}
