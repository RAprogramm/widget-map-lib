/// Tile loading and caching.
///
/// Handles asynchronous tile loading from remote servers with
/// in-memory caching and prioritized loading strategies.
use std::collections::{HashMap, HashSet, VecDeque};

use wasm_bindgen::prelude::*;

use super::coord::TileCoord;

/// Maximum number of concurrent tile requests.
pub const MAX_CONCURRENT_REQUESTS: usize = 6;

/// Maximum number of tiles to keep in cache.
pub const MAX_CACHE_SIZE: usize = 256;

/// Tile loading state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TileState {
    /// Tile is pending in the load queue.
    Pending,
    /// Tile is currently being loaded.
    Loading,
    /// Tile has been loaded successfully.
    Loaded,
    /// Tile loading failed.
    Failed
}

/// Cached tile data.
#[derive(Debug, Clone)]
pub struct CachedTile {
    /// Tile coordinate.
    pub coord: TileCoord,
    /// Loading state.
    pub state: TileState,
    /// Last access timestamp (for LRU eviction).
    pub last_access: f64
}

impl CachedTile {
    /// Creates a new cached tile entry.
    #[must_use]
    pub fn new(coord: TileCoord, state: TileState, timestamp: f64) -> Self {
        Self {
            coord,
            state,
            last_access: timestamp
        }
    }

    /// Updates the last access time.
    pub fn touch(&mut self, timestamp: f64) {
        self.last_access = timestamp;
    }
}

/// Manages tile loading queue and cache.
///
/// Implements prioritized loading based on viewport distance and
/// LRU cache eviction for memory management.
///
/// # Examples
///
/// ```
/// use widget_map_core::tiles::TileLoader;
///
/// let mut loader = TileLoader::new();
/// ```
#[wasm_bindgen]
pub struct TileLoader {
    cache:              HashMap<String, CachedTile>,
    load_queue:         VecDeque<TileCoord>,
    loading:            HashSet<String>,
    max_cache_size:     usize,
    max_concurrent:     usize,
    total_loaded: usize,
    total_failed: usize
}

#[wasm_bindgen]
impl TileLoader {
    /// Creates a new tile loader.
    ///
    /// # Examples
    ///
    /// ```
    /// use widget_map_core::tiles::TileLoader;
    ///
    /// let loader = TileLoader::new();
    /// ```
    #[wasm_bindgen(constructor)]
    #[must_use]
    pub fn new() -> Self {
        Self {
            cache:          HashMap::with_capacity(MAX_CACHE_SIZE),
            load_queue:     VecDeque::with_capacity(64),
            loading:        HashSet::with_capacity(MAX_CONCURRENT_REQUESTS),
            max_cache_size: MAX_CACHE_SIZE,
            max_concurrent: MAX_CONCURRENT_REQUESTS,
            total_loaded:   0,
            total_failed:   0
        }
    }

    /// Returns the number of cached tiles.
    #[wasm_bindgen(js_name = cacheSize)]
    #[must_use]
    pub fn cache_size(&self) -> usize {
        self.cache.len()
    }

    /// Returns the number of tiles currently loading.
    #[wasm_bindgen(js_name = loadingCount)]
    #[must_use]
    pub fn loading_count(&self) -> usize {
        self.loading.len()
    }

    /// Returns the number of tiles in the load queue.
    #[wasm_bindgen(js_name = queueSize)]
    #[must_use]
    pub fn queue_size(&self) -> usize {
        self.load_queue.len()
    }

    /// Returns total tiles loaded successfully.
    #[wasm_bindgen(js_name = totalLoaded)]
    #[must_use]
    pub fn total_loaded(&self) -> usize {
        self.total_loaded
    }

    /// Returns total tiles that failed to load.
    #[wasm_bindgen(js_name = totalFailed)]
    #[must_use]
    pub fn total_failed(&self) -> usize {
        self.total_failed
    }

    /// Sets the maximum cache size.
    #[wasm_bindgen(js_name = setMaxCacheSize)]
    pub fn set_max_cache_size(&mut self, size: usize) {
        self.max_cache_size = size;
    }

    /// Sets the maximum concurrent requests.
    #[wasm_bindgen(js_name = setMaxConcurrent)]
    pub fn set_max_concurrent(&mut self, count: usize) {
        self.max_concurrent = count;
    }

    /// Checks if a tile is in the cache.
    #[wasm_bindgen(js_name = isCached)]
    #[must_use]
    pub fn is_cached(&self, coord: &TileCoord) -> bool {
        self.cache.contains_key(&coord.key())
    }

    /// Checks if a tile is currently loading.
    #[wasm_bindgen(js_name = isLoading)]
    #[must_use]
    pub fn is_loading(&self, coord: &TileCoord) -> bool {
        self.loading.contains(&coord.key())
    }

    /// Clears the entire cache.
    pub fn clear_cache(&mut self) {
        self.cache.clear();
        self.load_queue.clear();
        self.loading.clear();
    }

    /// Clears tiles outside the given zoom range.
    #[wasm_bindgen(js_name = clearOutsideZoom)]
    pub fn clear_outside_zoom(&mut self, min_zoom: u8, max_zoom: u8) {
        self.cache.retain(|_, tile| {
            let z = tile.coord.z();
            z >= min_zoom && z <= max_zoom
        });
    }

    /// Returns whether there are more tiles to load.
    #[wasm_bindgen(js_name = hasMoreToLoad)]
    #[must_use]
    pub fn has_more_to_load(&self) -> bool {
        !self.load_queue.is_empty()
    }

    /// Returns whether more requests can be started.
    #[wasm_bindgen(js_name = canStartMore)]
    #[must_use]
    pub fn can_start_more(&self) -> bool {
        self.loading.len() < self.max_concurrent && !self.load_queue.is_empty()
    }
}

impl TileLoader {
    /// Gets the state of a tile.
    #[must_use]
    pub fn get_state(&self, coord: &TileCoord) -> Option<TileState> {
        self.cache.get(&coord.key()).map(|t| t.state)
    }

    /// Queues a tile for loading if not already cached or loading.
    ///
    /// # Arguments
    ///
    /// * `coord` - Tile coordinate to load
    /// * `priority` - If true, adds to front of queue
    ///
    /// # Returns
    ///
    /// `true` if the tile was added to the queue.
    pub fn queue_tile(&mut self, coord: TileCoord, priority: bool) -> bool {
        let key = coord.key();

        if self.cache.contains_key(&key) || self.loading.contains(&key) {
            return false;
        }

        if self.load_queue.iter().any(|c| c == &coord) {
            return false;
        }

        if priority {
            self.load_queue.push_front(coord);
        } else {
            self.load_queue.push_back(coord);
        }

        true
    }

    /// Queues multiple tiles for loading.
    ///
    /// # Arguments
    ///
    /// * `coords` - Iterator of tile coordinates
    /// * `priority` - If true, adds to front of queue
    pub fn queue_tiles(&mut self, coords: impl IntoIterator<Item = TileCoord>, priority: bool) {
        for coord in coords {
            self.queue_tile(coord, priority);
        }
    }

    /// Gets the next tile from the queue to start loading.
    ///
    /// # Returns
    ///
    /// Next tile coordinate, or `None` if queue is empty or at max concurrent.
    pub fn next_tile(&mut self) -> Option<TileCoord> {
        if self.loading.len() >= self.max_concurrent {
            return None;
        }

        self.load_queue.pop_front()
    }

    /// Marks a tile as loading.
    ///
    /// # Arguments
    ///
    /// * `coord` - Tile that started loading
    pub fn mark_loading(&mut self, coord: &TileCoord) {
        self.loading.insert(coord.key());
    }

    /// Marks a tile as successfully loaded.
    ///
    /// # Arguments
    ///
    /// * `coord` - Tile that finished loading
    /// * `timestamp` - Current timestamp
    pub fn mark_loaded(&mut self, coord: &TileCoord, timestamp: f64) {
        let key = coord.key();
        self.loading.remove(&key);
        self.total_loaded += 1;

        self.cache.insert(key, CachedTile::new(*coord, TileState::Loaded, timestamp));
        self.evict_if_needed(timestamp);
    }

    /// Marks a tile as failed to load.
    ///
    /// # Arguments
    ///
    /// * `coord` - Tile that failed loading
    /// * `timestamp` - Current timestamp
    pub fn mark_failed(&mut self, coord: &TileCoord, timestamp: f64) {
        let key = coord.key();
        self.loading.remove(&key);
        self.total_failed += 1;

        self.cache.insert(key, CachedTile::new(*coord, TileState::Failed, timestamp));
    }

    /// Updates last access time for a cached tile.
    ///
    /// # Arguments
    ///
    /// * `coord` - Tile to touch
    /// * `timestamp` - Current timestamp
    pub fn touch(&mut self, coord: &TileCoord, timestamp: f64) {
        if let Some(tile) = self.cache.get_mut(&coord.key()) {
            tile.touch(timestamp);
        }
    }

    /// Cancels all pending and loading tiles.
    pub fn cancel_all(&mut self) {
        self.load_queue.clear();
        self.loading.clear();
    }

    /// Cancels tiles not in the given set.
    ///
    /// # Arguments
    ///
    /// * `keep` - Set of tile keys to keep
    pub fn cancel_outside(&mut self, keep: &HashSet<String>) {
        self.load_queue.retain(|coord| keep.contains(&coord.key()));
    }

    /// Evicts tiles if cache exceeds maximum size.
    fn evict_if_needed(&mut self, _current_time: f64) {
        while self.cache.len() > self.max_cache_size {
            let oldest_key = self
                .cache
                .iter()
                .filter(|(_, tile)| tile.state != TileState::Loading)
                .min_by(|(_, a), (_, b)| {
                    a.last_access.partial_cmp(&b.last_access).unwrap_or(std::cmp::Ordering::Equal)
                })
                .map(|(key, _)| key.clone());

            if let Some(key) = oldest_key {
                self.cache.remove(&key);
            } else {
                break;
            }
        }
    }

    /// Gets tiles that need to be rendered.
    ///
    /// # Arguments
    ///
    /// * `coords` - Tile coordinates to check
    ///
    /// # Returns
    ///
    /// Vector of loaded tile coordinates.
    pub fn get_loaded_tiles<'a>(
        &self,
        coords: impl IntoIterator<Item = &'a TileCoord>
    ) -> Vec<TileCoord> {
        coords
            .into_iter()
            .filter(|coord| {
                self.cache
                    .get(&coord.key())
                    .map_or(false, |t| t.state == TileState::Loaded)
            })
            .copied()
            .collect()
    }
}

impl Default for TileLoader {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queue_tile() {
        let mut loader = TileLoader::new();
        let coord = TileCoord::new(0, 0, 0);

        assert!(loader.queue_tile(coord, false));
        assert!(!loader.queue_tile(coord, false));
        assert_eq!(loader.queue_size(), 1);
    }

    #[test]
    fn mark_loading() {
        let mut loader = TileLoader::new();
        let coord = TileCoord::new(0, 0, 0);

        loader.queue_tile(coord, false);
        let next = loader.next_tile();
        assert!(next.is_some());

        loader.mark_loading(&coord);
        assert!(loader.is_loading(&coord));
    }

    #[test]
    fn mark_loaded() {
        let mut loader = TileLoader::new();
        let coord = TileCoord::new(0, 0, 0);

        loader.mark_loading(&coord);
        loader.mark_loaded(&coord, 1000.0);

        assert!(!loader.is_loading(&coord));
        assert!(loader.is_cached(&coord));
        assert_eq!(loader.get_state(&coord), Some(TileState::Loaded));
    }

    #[test]
    fn cache_eviction() {
        let mut loader = TileLoader::new();
        loader.set_max_cache_size(5);

        for i in 0..10 {
            let coord = TileCoord::new(i, 0, 5);
            loader.mark_loaded(&coord, f64::from(i));
        }

        assert_eq!(loader.cache_size(), 5);
    }

    #[test]
    fn priority_queue() {
        let mut loader = TileLoader::new();

        loader.queue_tile(TileCoord::new(0, 0, 0), false);
        loader.queue_tile(TileCoord::new(1, 1, 1), true);

        let next = loader.next_tile();
        assert_eq!(next, Some(TileCoord::new(1, 1, 1)));
    }

    #[test]
    fn max_concurrent() {
        let mut loader = TileLoader::new();
        loader.set_max_concurrent(2);

        for i in 0..5 {
            loader.queue_tile(TileCoord::new(i, 0, 5), false);
        }

        let tile1 = loader.next_tile().unwrap();
        loader.mark_loading(&tile1);
        let tile2 = loader.next_tile().unwrap();
        loader.mark_loading(&tile2);

        assert!(loader.next_tile().is_none());
        assert_eq!(loader.loading_count(), 2);
    }
}
