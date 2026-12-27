//! Integration tests for SSE and WebSocket routes.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use ayas_server::{Body, Router, Server, SseEvent, WsMessage, sse_channel};
use futures_util::{SinkExt, StreamExt};

#[tokio::test]
async fn sse_channel_streams_ordered_frames_and_headers() {
    let router = Router::new().route(ayas_server::http::Method::GET, "/events", |_ctx| {
        let (sender, stream) = sse_channel(4);
        assert!(sender.send(SseEvent::new("one")));
        assert!(sender.send(SseEvent::new("two").event("tick")));
        drop(sender);
        Ok(stream.into_response())
    });
    let response = Server::new(router)
        .expect("server builds")
        .handle(
            ayas_server::http::Request::builder()
                .uri("/events")
                .body(Body::empty())
                .expect("request builds"),
        )
        .await;
    assert_eq!(response.status(), ayas_server::http::StatusCode::OK);
    assert_eq!(response.headers()["content-type"], "text/event-stream");
    assert_eq!(response.headers()["cache-control"], "no-cache");
    assert_eq!(
        response
            .into_body()
            .into_string()
            .await
            .expect("body reads"),
        "data: one\n\nevent: tick\ndata: two\n\n"
    );
}

#[test]
fn sse_sender_returns_false_when_channel_is_full_or_closed() {
    let (sender, _stream) = sse_channel(1);
    assert!(sender.send(SseEvent::new("first")));
    assert!(!sender.send(SseEvent::new("second")));
    drop(_stream);
    assert!(!sender.send(SseEvent::new("third")));
}

#[tokio::test]
async fn websocket_route_rejects_plain_http_get() {
    let router = Router::new().ws("/ws", |_ctx, _socket| Box::pin(async {}));
    let response = Server::new(router)
        .expect("server builds")
        .handle(
            ayas_server::http::Request::builder()
                .uri("/ws")
                .body(Body::empty())
                .expect("request builds"),
        )
        .await;
    assert_eq!(
        response.status(),
        ayas_server::http::StatusCode::BAD_REQUEST
    );
    assert!(
        response
            .into_body()
            .into_string()
            .await
            .expect("body reads")
            .contains("websocket upgrade required")
    );
}

#[tokio::test]
async fn websocket_route_echoes_over_real_socket() {
    use ayas_server::WsSocket;
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("port binds");
    let addr = listener.local_addr().expect("address reads");
    drop(listener);
    let router = Router::new().ws("/ws", |_ctx, mut socket: WsSocket| {
        Box::pin(async move {
            while let Some(message) = socket.recv().await {
                match message {
                    WsMessage::Text(text) => {
                        let _ = socket.send_text(&format!("echo: {text}")).await;
                    }
                    WsMessage::Close => {
                        let _ = socket.close().await;
                        break;
                    }
                    _ => {}
                }
            }
        })
    });
    let server = Server::new(router).expect("server builds");
    let bind_addr = addr.to_string();
    let task = tokio::spawn(async move { server.serve(&bind_addr).await });
    let (mut socket, _) = connect_when_ready(addr).await;
    socket
        .send(tokio_tungstenite::tungstenite::Message::Text("hi".into()))
        .await
        .expect("message sends");
    let message = socket
        .next()
        .await
        .expect("message arrives")
        .expect("message decodes");
    assert_eq!(message.into_text().expect("text response"), "echo: hi");
    socket.close(None).await.expect("socket closes");
    task.abort();
}

async fn connect_when_ready(
    addr: std::net::SocketAddr,
) -> (
    tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>,
    tokio_tungstenite::tungstenite::handshake::client::Response,
) {
    let url = format!("ws://{addr}/ws");
    let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(5);
    loop {
        if let Ok(result) = tokio_tungstenite::connect_async(&url).await {
            return result;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "server did not start"
        );
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
}
