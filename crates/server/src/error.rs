//! Error handling for the tile server.

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};

/// Server error type.
#[derive(Debug)]
#[allow(dead_code)]
pub enum ServerError {
    /// Invalid tile coordinates.
    InvalidCoordinates,
    /// Failed to fetch tile from upstream.
    UpstreamError(String),
    /// Internal server error.
    Internal(String),
}

impl IntoResponse for ServerError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            Self::InvalidCoordinates => (StatusCode::BAD_REQUEST, "Invalid tile coordinates"),
            Self::UpstreamError(_) => (StatusCode::BAD_GATEWAY, "Failed to fetch tile"),
            Self::Internal(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Internal server error"),
        };

        (status, message).into_response()
    }
}

impl From<reqwest::Error> for ServerError {
    fn from(err: reqwest::Error) -> Self {
        Self::UpstreamError(err.to_string())
    }
}
