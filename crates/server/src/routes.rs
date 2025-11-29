//! HTTP route definitions.

use axum::extract::{Path, State};
use axum::http::header;
use axum::response::IntoResponse;
use axum::routing::get;
use axum::Router;

use crate::error::ServerError;
use crate::proxy::{fetch_tile, validate_coords};
use crate::AppState;

/// Returns tile serving routes.
pub fn tile_routes() -> Router<AppState> {
    Router::new().route("/tiles/{z}/{x}/{y}", get(get_tile))
}

/// Returns health check routes.
pub fn health_routes() -> Router<AppState> {
    Router::new()
        .route("/health", get(health_check))
        .route("/", get(root))
}

/// Health check endpoint.
async fn health_check() -> &'static str {
    "OK"
}

/// Root endpoint with server info.
async fn root() -> &'static str {
    "Widget Map Tile Server v0.1.0"
}

/// Tile endpoint handler.
///
/// Fetches a tile from cache or upstream.
/// Handles both `/tiles/10/618/320` and `/tiles/10/618/320.png`.
async fn get_tile(
    State(state): State<AppState>,
    Path((z, x, y_str)): Path<(u8, u32, String)>,
) -> Result<impl IntoResponse, ServerError> {
    let y: u32 = y_str
        .split('.')
        .next()
        .and_then(|s| s.parse().ok())
        .ok_or(ServerError::InvalidCoordinates)?;

    if !validate_coords(x, y, z) {
        return Err(ServerError::InvalidCoordinates);
    }

    let tile = fetch_tile(&state.cache, &state.client, &state.config, x, y, z).await?;

    Ok((
        [
            (header::CONTENT_TYPE, tile.content_type),
            (header::CACHE_CONTROL, "public, max-age=86400".to_owned()),
        ],
        tile.data.to_vec(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn health_check_route() {
        let _routes = health_routes();
    }

    #[test]
    fn tile_routes_exist() {
        let _routes = tile_routes();
    }
}
