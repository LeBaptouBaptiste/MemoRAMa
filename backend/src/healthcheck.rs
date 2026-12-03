use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
};

const REQUEST: &[u8] = b"GET /health HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n";
const OK_STATUS_LINE: &[u8] = b"HTTP/1.1 200";

// L'image FROM scratch n'a ni curl ni wget : le binaire sert de sonde.
pub async fn probe(port: u16) -> bool {
    let Ok(mut stream) = TcpStream::connect(("127.0.0.1", port)).await else {
        return false;
    };
    if stream.write_all(REQUEST).await.is_err() {
        return false;
    }
    let mut status_line = [0u8; OK_STATUS_LINE.len()];
    stream.read_exact(&mut status_line).await.is_ok() && status_line == OK_STATUS_LINE
}
