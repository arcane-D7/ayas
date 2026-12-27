//! Integration coverage for the loopback HMR transport.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

use ayas_dev::hmr::HmrHandle;
use futures_util::StreamExt;
use tokio_tungstenite::tungstenite::Message;

#[tokio::test(flavor = "current_thread")]
async fn serves_client_and_broadcasts_css_then_reload() {
    let handle = HmrHandle::start().expect("start HMR");
    let mut stream = TcpStream::connect(("127.0.0.1", handle.port())).expect("connect HTTP");
    stream
        .set_read_timeout(Some(Duration::from_secs(2)))
        .expect("timeout");
    write!(
        stream,
        "GET /__ayas/hmr.js HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n"
    )
    .expect("request");
    let mut reply = String::new();
    stream.read_to_string(&mut reply).expect("read response");
    assert!(reply.contains("200 OK") && reply.contains("WebSocket"));
    let address = format!("ws://127.0.0.1:{}/__ayas/hmr", handle.port());
    let (mut socket, _) = tokio_tungstenite::connect_async(address)
        .await
        .expect("connect WS");
    assert!(next_text(&mut socket).await.contains("connected"));
    handle.broadcast_css();
    assert!(next_text(&mut socket).await.contains("\"type\":\"css\""));
    handle.broadcast_reload();
    assert!(next_text(&mut socket).await.contains("\"type\":\"reload\""));
}

async fn next_text<S>(socket: &mut tokio_tungstenite::WebSocketStream<S>) -> String
where
    S: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin,
{
    loop {
        if let Some(Ok(Message::Text(text))) = socket.next().await {
            return text.to_string();
        }
    }
}
