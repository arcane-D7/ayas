//! Minimal error type shared with the wasm client stubs.

use std::fmt;

/// Client-side error for server function calls (status code plus message).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerError {
    status: u16,
    message: String,
}

impl ServerError {
    /// Creates an error with an HTTP numeric status and message.
    pub fn new(status: u16, message: impl Into<String>) -> Self {
        Self {
            status,
            message: message.into(),
        }
    }

    /// A 500 error.
    pub fn internal(message: impl Into<String>) -> Self {
        Self::new(500, message)
    }

    /// A 400 error.
    pub fn bad_request(message: impl Into<String>) -> Self {
        Self::new(400, message)
    }

    /// A 404 error.
    pub fn not_found(message: impl Into<String>) -> Self {
        Self::new(404, message)
    }

    /// Numeric HTTP status.
    pub fn status(&self) -> u16 {
        self.status
    }

    /// Error message.
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for ServerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.status, self.message)
    }
}

impl std::error::Error for ServerError {}
