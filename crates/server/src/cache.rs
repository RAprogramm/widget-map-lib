//! Tile caching using moka.
//!
//! In-memory cache for tile data with LRU eviction.

use std::sync::Arc;
use std::time::Duration;

use moka::sync::Cache;

/// Cached tile data.
#[derive(Debug, Clone)]
pub struct CachedTile {
    /// Raw tile bytes.
    pub data: Arc<Vec<u8>>,
    /// Content type (e.g., "image/png").
    pub content_type: String,
}

/// Thread-safe tile cache.
#[derive(Clone)]
pub struct TileCache {
    inner: Cache<String, CachedTile>,
}

impl TileCache {
    /// Creates a new tile cache with the given maximum size.
    #[must_use]
    pub fn new(max_size: usize) -> Self {
        let cache = Cache::builder()
            .max_capacity(max_size as u64)
            .time_to_live(Duration::from_secs(86400))
            .build();

        Self { inner: cache }
    }

    /// Generates a cache key for a tile.
    #[must_use]
    pub fn key(x: u32, y: u32, z: u8) -> String {
        format!("{z}/{x}/{y}")
    }

    /// Gets a tile from the cache.
    #[must_use]
    pub fn get(&self, x: u32, y: u32, z: u8) -> Option<CachedTile> {
        self.inner.get(&Self::key(x, y, z))
    }

    /// Inserts a tile into the cache.
    pub fn insert(&self, x: u32, y: u32, z: u8, tile: CachedTile) {
        self.inner.insert(Self::key(x, y, z), tile);
    }

    /// Returns the number of cached entries.
    #[must_use]
    pub fn len(&self) -> usize {
        self.inner.entry_count() as usize
    }

    /// Returns whether the cache is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Clears the entire cache.
    pub fn clear(&self) {
        self.inner.invalidate_all();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_insert_get() {
        let cache = TileCache::new(100);

        let tile = CachedTile {
            data: Arc::new(vec![1, 2, 3]),
            content_type: "image/png".to_owned(),
        };

        cache.insert(0, 0, 0, tile.clone());

        let retrieved = cache.get(0, 0, 0);
        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap().data.len(), 3);
    }

    #[test]
    fn cache_miss() {
        let cache = TileCache::new(100);
        assert!(cache.get(0, 0, 0).is_none());
    }
}
