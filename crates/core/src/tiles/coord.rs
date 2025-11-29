/// Tile coordinate types and utilities.
///
/// Provides strongly-typed tile coordinates for managing map tiles
/// at different zoom levels with conversion and comparison operations.
use std::hash::{Hash, Hasher};

use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

use crate::geometry::projection::{TILE_SIZE, WebMercator};

/// Represents a single tile coordinate (x, y, z).
///
/// Tile coordinates follow the standard web map tile scheme:
/// - `x`: Column from west (0) to east
/// - `y`: Row from north (0) to south
/// - `z`: Zoom level (0 = world in one tile)
///
/// # Examples
///
/// ```
/// use widget_map_core::tiles::TileCoord;
///
/// let tile = TileCoord::new(618, 320, 10);
/// assert!(tile.is_valid());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[wasm_bindgen]
pub struct TileCoord {
    x: u32,
    y: u32,
    z: u8
}

impl Hash for TileCoord {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_u32(self.x);
        state.write_u32(self.y);
        state.write_u8(self.z);
    }
}

#[wasm_bindgen]
impl TileCoord {
    /// Creates a new tile coordinate.
    ///
    /// # Arguments
    ///
    /// * `x` - Tile column index
    /// * `y` - Tile row index
    /// * `z` - Zoom level
    ///
    /// # Examples
    ///
    /// ```
    /// use widget_map_core::tiles::TileCoord;
    ///
    /// let tile = TileCoord::new(0, 0, 0);
    /// ```
    #[wasm_bindgen(constructor)]
    #[must_use]
    pub fn new(x: u32, y: u32, z: u8) -> Self {
        Self { x, y, z }
    }

    /// Returns the X (column) coordinate.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn x(&self) -> u32 {
        self.x
    }

    /// Returns the Y (row) coordinate.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn y(&self) -> u32 {
        self.y
    }

    /// Returns the zoom level.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn z(&self) -> u8 {
        self.z
    }

    /// Checks if the tile coordinates are valid for the zoom level.
    ///
    /// # Returns
    ///
    /// `true` if x and y are within bounds for the zoom level.
    ///
    /// # Examples
    ///
    /// ```
    /// use widget_map_core::tiles::TileCoord;
    ///
    /// assert!(TileCoord::new(0, 0, 0).is_valid());
    /// assert!(!TileCoord::new(1, 0, 0).is_valid()); // Only 1 tile at zoom 0
    /// ```
    #[wasm_bindgen(js_name = isValid)]
    #[must_use]
    pub fn is_valid(&self) -> bool {
        let max = 1u32 << self.z;
        self.x < max && self.y < max
    }

    /// Returns the maximum tile index for this zoom level.
    #[wasm_bindgen(js_name = maxIndex)]
    #[must_use]
    pub fn max_index(&self) -> u32 {
        (1u32 << self.z) - 1
    }

    /// Creates a unique string key for this tile.
    ///
    /// # Returns
    ///
    /// String in format "z/x/y".
    ///
    /// # Examples
    ///
    /// ```
    /// use widget_map_core::tiles::TileCoord;
    ///
    /// let tile = TileCoord::new(618, 320, 10);
    /// assert_eq!(tile.key(), "10/618/320");
    /// ```
    #[must_use]
    pub fn key(&self) -> String {
        format!("{}/{}/{}", self.z, self.x, self.y)
    }

    /// Returns the quadrant position within the parent tile.
    ///
    /// # Returns
    ///
    /// Quadrant index (0-3): 0=NW, 1=NE, 2=SW, 3=SE.
    #[must_use]
    pub fn quadrant(&self) -> u8 {
        let qx = (self.x % 2) as u8;
        let qy = (self.y % 2) as u8;
        qy * 2 + qx
    }

    /// Wraps the X coordinate for continuous horizontal scrolling.
    ///
    /// # Returns
    ///
    /// New tile with wrapped X coordinate.
    #[must_use]
    pub fn wrap_x(&self) -> Self {
        let max = 1u32 << self.z;
        Self {
            x: self.x.rem_euclid(max),
            y: self.y,
            z: self.z
        }
    }
}

impl TileCoord {
    /// Returns the parent tile at zoom level z-1.
    ///
    /// # Returns
    ///
    /// Parent tile coordinate, or `None` if at zoom 0.
    ///
    /// # Examples
    ///
    /// ```
    /// use widget_map_core::tiles::TileCoord;
    ///
    /// let tile = TileCoord::new(4, 4, 3);
    /// let parent = tile.parent().unwrap();
    /// assert_eq!(parent.x(), 2);
    /// assert_eq!(parent.y(), 2);
    /// assert_eq!(parent.z(), 2);
    /// ```
    #[must_use]
    pub fn parent(&self) -> Option<Self> {
        if self.z == 0 {
            return None;
        }
        Some(Self {
            x: self.x / 2,
            y: self.y / 2,
            z: self.z - 1
        })
    }

    /// Returns the four child tiles at zoom level z+1.
    ///
    /// # Returns
    ///
    /// Array of four child tiles in order: NW, NE, SW, SE.
    ///
    /// # Examples
    ///
    /// ```
    /// use widget_map_core::tiles::TileCoord;
    ///
    /// let tile = TileCoord::new(0, 0, 0);
    /// let children = tile.children();
    /// assert_eq!(children.len(), 4);
    /// ```
    #[must_use]
    pub fn children(&self) -> [Self; 4] {
        let x2 = self.x * 2;
        let y2 = self.y * 2;
        let z1 = self.z + 1;

        [
            Self::new(x2, y2, z1),
            Self::new(x2 + 1, y2, z1),
            Self::new(x2, y2 + 1, z1),
            Self::new(x2 + 1, y2 + 1, z1)
        ]
    }

    /// Calculates the pixel offset of this tile in world coordinates.
    ///
    /// # Returns
    ///
    /// Tuple of (x_offset, y_offset) in pixels.
    #[must_use]
    pub fn pixel_offset(&self) -> (f64, f64) {
        (f64::from(self.x) * TILE_SIZE, f64::from(self.y) * TILE_SIZE)
    }
}

/// Represents a range of tiles to load.
///
/// Used for determining which tiles are visible in the current viewport.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TileRange {
    /// Minimum X coordinate.
    pub min_x: u32,
    /// Maximum X coordinate.
    pub max_x: u32,
    /// Minimum Y coordinate.
    pub min_y: u32,
    /// Maximum Y coordinate.
    pub max_y: u32,
    /// Zoom level.
    pub z: u8
}

impl TileRange {
    /// Creates a new tile range.
    ///
    /// # Arguments
    ///
    /// * `min_x` - Minimum X coordinate
    /// * `max_x` - Maximum X coordinate
    /// * `min_y` - Minimum Y coordinate
    /// * `max_y` - Maximum Y coordinate
    /// * `z` - Zoom level
    #[must_use]
    pub fn new(min_x: u32, max_x: u32, min_y: u32, max_y: u32, z: u8) -> Self {
        Self {
            min_x,
            max_x,
            min_y,
            max_y,
            z
        }
    }

    /// Returns the total number of tiles in this range.
    #[must_use]
    pub fn count(&self) -> usize {
        let width = (self.max_x - self.min_x + 1) as usize;
        let height = (self.max_y - self.min_y + 1) as usize;
        width * height
    }

    /// Iterates over all tile coordinates in this range.
    ///
    /// # Returns
    ///
    /// Iterator yielding `TileCoord` for each tile in the range.
    pub fn iter(&self) -> impl Iterator<Item = TileCoord> + '_ {
        let z = self.z;
        (self.min_y..=self.max_y)
            .flat_map(move |y| (self.min_x..=self.max_x).map(move |x| TileCoord::new(x, y, z)))
    }

    /// Checks if a tile coordinate is within this range.
    #[must_use]
    pub fn contains(&self, coord: &TileCoord) -> bool {
        coord.z == self.z
            && coord.x >= self.min_x
            && coord.x <= self.max_x
            && coord.y >= self.min_y
            && coord.y <= self.max_y
    }

    /// Expands the range by a given number of tiles on each side.
    ///
    /// # Arguments
    ///
    /// * `amount` - Number of tiles to expand
    ///
    /// # Returns
    ///
    /// New expanded range, clamped to valid tile coordinates.
    #[must_use]
    pub fn expand(&self, amount: u32) -> Self {
        let proj = WebMercator::new();
        let max_tile = proj.tiles_at_zoom(self.z) - 1;

        Self {
            min_x: self.min_x.saturating_sub(amount),
            max_x: (self.max_x + amount).min(max_tile),
            min_y: self.min_y.saturating_sub(amount),
            max_y: (self.max_y + amount).min(max_tile),
            z:     self.z
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tile_validity() {
        assert!(TileCoord::new(0, 0, 0).is_valid());
        assert!(!TileCoord::new(1, 0, 0).is_valid());

        assert!(TileCoord::new(0, 0, 1).is_valid());
        assert!(TileCoord::new(1, 1, 1).is_valid());
        assert!(!TileCoord::new(2, 0, 1).is_valid());
    }

    #[test]
    fn tile_parent() {
        let tile = TileCoord::new(4, 4, 3);
        let parent = tile.parent();
        assert!(parent.is_some());

        let parent = parent.unwrap();
        assert_eq!(parent.x(), 2);
        assert_eq!(parent.y(), 2);
        assert_eq!(parent.z(), 2);

        assert!(TileCoord::new(0, 0, 0).parent().is_none());
    }

    #[test]
    fn tile_children() {
        let tile = TileCoord::new(1, 1, 1);
        let children = tile.children();

        assert_eq!(children[0], TileCoord::new(2, 2, 2));
        assert_eq!(children[1], TileCoord::new(3, 2, 2));
        assert_eq!(children[2], TileCoord::new(2, 3, 2));
        assert_eq!(children[3], TileCoord::new(3, 3, 2));
    }

    #[test]
    fn tile_key() {
        let tile = TileCoord::new(618, 320, 10);
        assert_eq!(tile.key(), "10/618/320");
    }

    #[test]
    fn tile_wrap() {
        let tile = TileCoord::new(4, 0, 2);
        let wrapped = tile.wrap_x();
        assert_eq!(wrapped.x(), 0);
    }

    #[test]
    fn range_count() {
        let range = TileRange::new(0, 2, 0, 2, 2);
        assert_eq!(range.count(), 9);
    }

    #[test]
    fn range_iter() {
        let range = TileRange::new(0, 1, 0, 1, 1);
        let tiles: Vec<_> = range.iter().collect();
        assert_eq!(tiles.len(), 4);
    }

    #[test]
    fn range_contains() {
        let range = TileRange::new(5, 10, 5, 10, 5);
        assert!(range.contains(&TileCoord::new(7, 7, 5)));
        assert!(!range.contains(&TileCoord::new(7, 7, 6)));
        assert!(!range.contains(&TileCoord::new(4, 7, 5)));
    }
}
