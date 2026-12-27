//! WebSocket route vocabulary and socket wrapper.

use std::future::Future;
use std::pin::Pin;

use axum::extract::ws::{Message, WebSocket};

/// Boxed asynchronous WebSocket handler future.
pub type WsFuture = Pin<Box<dyn Future<Output = ()> + Send + 'static>>;

/// Error returned by a WebSocket send or close operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WsError {
    message: String,
}

impl WsError {
    pub(crate) fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl std::fmt::Display for WsError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}
impl std::error::Error for WsError {}

/// A message received from a WebSocket peer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WsMessage {
    /// UTF-8 text message.
    Text(String),
    /// Binary message bytes.
    Binary(Vec<u8>),
    /// Peer sent a close frame.
    Close,
}

/// WebSocket connection wrapper that keeps axum out of the public API.
pub struct WsSocket {
    inner: WebSocket,
}

impl WsSocket {
    pub(crate) fn new(inner: WebSocket) -> Self {
        Self { inner }
    }

    /// Receives the next data or close message, skipping ping and pong frames.
    pub async fn recv(&mut self) -> Option<WsMessage> {
        loop {
            match self.inner.recv().await? {
                Ok(Message::Text(text)) => return Some(WsMessage::Text(text.to_string())),
                Ok(Message::Binary(bytes)) => return Some(WsMessage::Binary(bytes.to_vec())),
                Ok(Message::Close(_)) => return Some(WsMessage::Close),
                Ok(Message::Ping(_)) | Ok(Message::Pong(_)) => {}
                Err(_) => return None,
            }
        }
    }

    /// Sends a UTF-8 text message.
    pub async fn send_text(&mut self, text: &str) -> Result<(), WsError> {
        self.inner
            .send(Message::Text(text.to_owned().into()))
            .await
            .map_err(|error| WsError::new(error.to_string()))
    }

    /// Sends a binary message.
    pub async fn send_binary(&mut self, bytes: &[u8]) -> Result<(), WsError> {
        self.inner
            .send(Message::Binary(bytes.to_vec().into()))
            .await
            .map_err(|error| WsError::new(error.to_string()))
    }

    /// Closes the connection.
    pub async fn close(&mut self) -> Result<(), WsError> {
        self.inner
            .send(Message::Close(None))
            .await
            .map_err(|error| WsError::new(error.to_string()))
    }
}
