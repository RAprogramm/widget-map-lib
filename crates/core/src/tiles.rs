/// Tile management for map rendering.
///
/// Handles tile coordinates, layers, and loading strategies
/// for efficient map tile display.

mod coord;
mod layer;
mod loader;

pub use coord::{TileCoord, TileRange};
pub use layer::{
    DEFAULT_MAX_ZOOM, DEFAULT_MIN_ZOOM, DEFAULT_TILE_SIZE, TileLayer, TileLayerBuilder
};
pub use loader::{
    CachedTile, MAX_CACHE_SIZE, MAX_CONCURRENT_REQUESTS, TileLoader, TileState
};
