//! Tile proxy logic.
//!
//! Handles fetching tiles from upstream and caching.

use std::sync::Arc;

use crate::cache::{CachedTile, TileCache};
use crate::config::Config;
use crate::error::ServerError;

/// Fetches a tile, using cache if available.
///
/// # Arguments
///
/// * `cache` - Tile cache
/// * `client` - HTTP client
/// * `config` - Server configuration
/// * `x` - Tile X coordinate
/// * `y` - Tile Y coordinate
/// * `z` - Zoom level
///
/// # Errors
///
/// Returns error if tile fetch fails.
pub async fn fetch_tile(
    cache: &TileCache,
    client: &reqwest::Client,
    config: &Config,
    x: u32,
    y: u32,
    z: u8,
) -> Result<CachedTile, ServerError> {
    if let Some(cached) = cache.get(x, y, z) {
        tracing::debug!("Cache hit for tile {}/{}/{}", z, x, y);
        return Ok(cached);
    }

    tracing::debug!("Cache miss for tile {}/{}/{}, fetching from upstream", z, x, y);

    let url = config.tile_url(x, y, z);
    let response = client.get(&url).send().await?;

    if !response.status().is_success() {
        return Err(ServerError::UpstreamError(format!(
            "Upstream returned {}",
            response.status()
        )));
    }

    let content_type = response
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("image/png")
        .to_owned();

    let data = response.bytes().await?.to_vec();

    let tile = CachedTile {
        data: Arc::new(data),
        content_type,
    };

    cache.insert(x, y, z, tile.clone());

    Ok(tile)
}

/// Validates tile coordinates.
///
/// # Returns
///
/// `true` if coordinates are valid for the zoom level.
#[must_use]
pub fn validate_coords(x: u32, y: u32, z: u8) -> bool {
    if z > 22 {
        return false;
    }

    let max = 1u32 << z;
    x < max && y < max
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_coords_zoom_0() {
        assert!(validate_coords(0, 0, 0));
        assert!(!validate_coords(1, 0, 0));
    }

    #[test]
    fn validate_coords_zoom_1() {
        assert!(validate_coords(0, 0, 1));
        assert!(validate_coords(1, 1, 1));
        assert!(!validate_coords(2, 0, 1));
    }

    #[test]
    fn validate_coords_zoom_22() {
        assert!(validate_coords(0, 0, 22));
        assert!(!validate_coords(0, 0, 23));
    }
}
