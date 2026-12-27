//! Request and response bodies.

use std::fmt;

use axum::body::Body as AxumBody;

/// Error returned when reading a response body fails.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BodyError {
    message: String,
}

impl BodyError {
    pub(crate) fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl fmt::Display for BodyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for BodyError {}

/// HTTP request/response body used by the Ayas server facade.
#[derive(Debug, Default)]
pub struct Body {
    inner: AxumBody,
}

impl Body {
    /// Empty body.
    pub fn empty() -> Self {
        Self {
            inner: AxumBody::empty(),
        }
    }

    /// Body from a text string (copied).
    pub fn from_text(text: impl Into<String>) -> Self {
        Self {
            inner: AxumBody::from(text.into()),
        }
    }

    /// Body from raw bytes (file contents, wasm, images).
    pub fn from_bytes(bytes: impl Into<Vec<u8>>) -> Self {
        Self {
            inner: AxumBody::from(bytes.into()),
        }
    }

    /// Reads the whole body into a string.
    pub async fn into_string(self) -> Result<String, BodyError> {
        let bytes = axum::body::to_bytes(self.inner, usize::MAX)
            .await
            .map_err(|err| BodyError::new(err.to_string()))?;
        String::from_utf8(bytes.to_vec()).map_err(|err| BodyError::new(err.to_string()))
    }

    pub(crate) fn into_axum(self) -> AxumBody {
        self.inner
    }

    pub(crate) fn from_axum(inner: AxumBody) -> Self {
        Self { inner }
    }
}

impl From<String> for Body {
    fn from(value: String) -> Self {
        Self::from_text(value)
    }
}

impl From<&str> for Body {
    fn from(value: &str) -> Self {
        Self::from_text(value)
    }
}
