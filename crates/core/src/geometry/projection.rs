/// Web Mercator projection (EPSG:3857).
///
/// Converts between geographic coordinates (WGS84) and pixel coordinates
/// for web mapping applications. This is the standard projection used by
/// most web map tile services including OpenStreetMap.
use std::f64::consts::PI;

use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

use super::point::{LatLng, Point};

/// Maximum latitude supported by Web Mercator projection.
///
/// The Web Mercator projection cannot represent latitudes at or beyond
/// approximately 85.051129 degrees, where the projection extends to infinity.
pub const MAX_LATITUDE: f64 = 85.051_128_779_806_59;

/// Tile size in pixels at each zoom level.
pub const TILE_SIZE: f64 = 256.0;

/// Web Mercator projection implementation.
///
/// Provides bidirectional conversion between geographic coordinates (lat/lng)
/// and world pixel coordinates at a given zoom level.
///
/// # Coordinate Systems
///
/// - **Geographic (LatLng)**: WGS84 latitude/longitude in degrees
/// - **World Pixels**: Absolute pixel position from top-left of the world
/// - **Tile Coordinates**: Integer tile indices at a zoom level
///
/// # Examples
///
/// ```
/// use widget_map_core::geometry::{LatLng, projection::WebMercator};
///
/// let proj = WebMercator::new();
/// let moscow = LatLng::new(55.7558, 37.6173);
/// let pixel = proj.project(&moscow, 10);
/// let back = proj.unproject(&pixel, 10);
/// ```
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
#[wasm_bindgen]
pub struct WebMercator;

#[wasm_bindgen]
impl WebMercator {
    /// Creates a new Web Mercator projection instance.
    #[wasm_bindgen(constructor)]
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// Projects geographic coordinates to world pixel coordinates.
    ///
    /// # Arguments
    ///
    /// * `latlng` - Geographic coordinates to project
    /// * `zoom` - Zoom level (0-22)
    ///
    /// # Returns
    ///
    /// Pixel coordinates in world space at the specified zoom level.
    ///
    /// # Examples
    ///
    /// ```
    /// use widget_map_core::geometry::{LatLng, projection::WebMercator};
    ///
    /// let proj = WebMercator::new();
    /// let point = proj.project(&LatLng::new(0.0, 0.0), 0);
    /// assert!((point.x() - 128.0).abs() < 0.001);
    /// assert!((point.y() - 128.0).abs() < 0.001);
    /// ```
    #[must_use]
    pub fn project(&self, latlng: &LatLng, zoom: u8) -> Point {
        let scale = self.scale(zoom);
        let x = self.lng_to_x(latlng.lng(), scale);
        let y = self.lat_to_y(latlng.lat(), scale);
        Point::new(x, y)
    }

    /// Unprojects world pixel coordinates to geographic coordinates.
    ///
    /// # Arguments
    ///
    /// * `point` - Pixel coordinates in world space
    /// * `zoom` - Zoom level (0-22)
    ///
    /// # Returns
    ///
    /// Geographic coordinates.
    ///
    /// # Examples
    ///
    /// ```
    /// use widget_map_core::geometry::{Point, projection::WebMercator};
    ///
    /// let proj = WebMercator::new();
    /// let latlng = proj.unproject(&Point::new(128.0, 128.0), 0);
    /// assert!(latlng.lat().abs() < 0.001);
    /// assert!(latlng.lng().abs() < 0.001);
    /// ```
    #[must_use]
    pub fn unproject(&self, point: &Point, zoom: u8) -> LatLng {
        let scale = self.scale(zoom);
        let lng = self.x_to_lng(point.x(), scale);
        let lat = self.y_to_lat(point.y(), scale);
        LatLng::new(lat, lng)
    }

    /// Calculates the world size in pixels at a zoom level.
    ///
    /// # Arguments
    ///
    /// * `zoom` - Zoom level (0-22)
    ///
    /// # Returns
    ///
    /// World size in pixels (width and height are equal for Mercator).
    ///
    /// # Examples
    ///
    /// ```
    /// use widget_map_core::geometry::projection::WebMercator;
    ///
    /// let proj = WebMercator::new();
    /// assert!((proj.scale(0) - 256.0).abs() < 0.001);
    /// assert!((proj.scale(1) - 512.0).abs() < 0.001);
    /// ```
    #[must_use]
    pub fn scale(&self, zoom: u8) -> f64 {
        TILE_SIZE * f64::from(1u32 << zoom)
    }

    /// Calculates the number of tiles at a zoom level.
    ///
    /// # Arguments
    ///
    /// * `zoom` - Zoom level (0-22)
    ///
    /// # Returns
    ///
    /// Number of tiles in one dimension (total tiles = n^2).
    #[wasm_bindgen(js_name = tilesAtZoom)]
    #[must_use]
    pub fn tiles_at_zoom(&self, zoom: u8) -> u32 {
        1u32 << zoom
    }

    /// Calculates ground resolution in meters per pixel.
    ///
    /// # Arguments
    ///
    /// * `lat` - Latitude in degrees
    /// * `zoom` - Zoom level
    ///
    /// # Returns
    ///
    /// Meters per pixel at the given latitude and zoom.
    ///
    /// # Examples
    ///
    /// ```
    /// use widget_map_core::geometry::projection::WebMercator;
    ///
    /// let proj = WebMercator::new();
    /// let resolution = proj.resolution(0.0, 10);
    /// ```
    #[must_use]
    pub fn resolution(&self, lat: f64, zoom: u8) -> f64 {
        const EARTH_CIRCUMFERENCE: f64 = 40_075_016.686;
        let lat_rad = lat.to_radians();
        (EARTH_CIRCUMFERENCE * lat_rad.cos()) / self.scale(zoom)
    }
}

impl WebMercator {
    /// Converts longitude to X pixel coordinate.
    #[inline]
    fn lng_to_x(&self, lng: f64, scale: f64) -> f64 {
        (lng + 180.0) / 360.0 * scale
    }

    /// Converts X pixel coordinate to longitude.
    #[inline]
    fn x_to_lng(&self, x: f64, scale: f64) -> f64 {
        x / scale * 360.0 - 180.0
    }

    /// Converts latitude to Y pixel coordinate.
    #[inline]
    fn lat_to_y(&self, lat: f64, scale: f64) -> f64 {
        let clamped_lat = lat.clamp(-MAX_LATITUDE, MAX_LATITUDE);
        let lat_rad = clamped_lat.to_radians();
        let y = (1.0 - ((PI / 4.0 + lat_rad / 2.0).tan()).ln() / PI) / 2.0;
        (y * scale).clamp(0.0, scale)
    }

    /// Converts Y pixel coordinate to latitude.
    #[inline]
    fn y_to_lat(&self, y: f64, scale: f64) -> f64 {
        let n = PI - 2.0 * PI * y / scale;
        (0.5 * (n.exp() - (-n).exp())).atan().to_degrees()
    }
}

/// Converts geographic bounds to tile range at a zoom level.
///
/// # Arguments
///
/// * `sw` - Southwest corner
/// * `ne` - Northeast corner
/// * `zoom` - Zoom level
///
/// # Returns
///
/// Tuple of (min_x, min_y, max_x, max_y) tile coordinates.
///
/// # Examples
///
/// ```
/// use widget_map_core::geometry::{LatLng, projection::bounds_to_tile_range};
///
/// let sw = LatLng::new(55.0, 37.0);
/// let ne = LatLng::new(56.0, 38.0);
/// let (min_x, min_y, max_x, max_y) = bounds_to_tile_range(&sw, &ne, 10);
/// ```
#[must_use]
pub fn bounds_to_tile_range(sw: &LatLng, ne: &LatLng, zoom: u8) -> (u32, u32, u32, u32) {
    let proj = WebMercator::new();
    let sw_pixel = proj.project(sw, zoom);
    let ne_pixel = proj.project(ne, zoom);

    let min_x = (sw_pixel.x() / TILE_SIZE).floor() as u32;
    let max_x = (ne_pixel.x() / TILE_SIZE).floor() as u32;
    let min_y = (ne_pixel.y() / TILE_SIZE).floor() as u32;
    let max_y = (sw_pixel.y() / TILE_SIZE).floor() as u32;

    let max_tile = proj.tiles_at_zoom(zoom) - 1;

    (
        min_x.min(max_tile),
        min_y.min(max_tile),
        max_x.min(max_tile),
        max_y.min(max_tile)
    )
}

/// Converts tile coordinates to geographic bounds.
///
/// # Arguments
///
/// * `x` - Tile X coordinate
/// * `y` - Tile Y coordinate
/// * `zoom` - Zoom level
///
/// # Returns
///
/// Tuple of (southwest, northeast) corners.
///
/// # Examples
///
/// ```
/// use widget_map_core::geometry::projection::tile_to_bounds;
///
/// let (sw, ne) = tile_to_bounds(0, 0, 0);
/// ```
#[must_use]
pub fn tile_to_bounds(x: u32, y: u32, zoom: u8) -> (LatLng, LatLng) {
    let proj = WebMercator::new();

    let nw_pixel = Point::new(f64::from(x) * TILE_SIZE, f64::from(y) * TILE_SIZE);
    let se_pixel = Point::new(
        (f64::from(x) + 1.0) * TILE_SIZE,
        (f64::from(y) + 1.0) * TILE_SIZE
    );

    let nw = proj.unproject(&nw_pixel, zoom);
    let se = proj.unproject(&se_pixel, zoom);

    (LatLng::new(se.lat(), nw.lng()), LatLng::new(nw.lat(), se.lng()))
}

/// Converts a geographic point to tile coordinates.
///
/// # Arguments
///
/// * `latlng` - Geographic coordinates
/// * `zoom` - Zoom level
///
/// # Returns
///
/// Tuple of (tile_x, tile_y) coordinates.
///
/// # Examples
///
/// ```
/// use widget_map_core::geometry::{LatLng, projection::latlng_to_tile};
///
/// let moscow = LatLng::new(55.7558, 37.6173);
/// let (x, y) = latlng_to_tile(&moscow, 10);
/// ```
#[must_use]
pub fn latlng_to_tile(latlng: &LatLng, zoom: u8) -> (u32, u32) {
    let proj = WebMercator::new();
    let pixel = proj.project(latlng, zoom);

    let x = (pixel.x() / TILE_SIZE).floor() as u32;
    let y = (pixel.y() / TILE_SIZE).floor() as u32;

    let max_tile = proj.tiles_at_zoom(zoom) - 1;
    (x.min(max_tile), y.min(max_tile))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPSILON: f64 = 1e-6;

    #[test]
    fn project_origin() {
        let proj = WebMercator::new();
        let origin = LatLng::new(0.0, 0.0);
        let pixel = proj.project(&origin, 0);

        assert!((pixel.x() - 128.0).abs() < EPSILON);
        assert!((pixel.y() - 128.0).abs() < EPSILON);
    }

    #[test]
    fn project_roundtrip() {
        let proj = WebMercator::new();
        let moscow = LatLng::new(55.7558, 37.6173);

        for zoom in 0..=18 {
            let pixel = proj.project(&moscow, zoom);
            let back = proj.unproject(&pixel, zoom);

            assert!(
                (back.lat() - moscow.lat()).abs() < EPSILON,
                "Latitude mismatch at zoom {zoom}"
            );
            assert!(
                (back.lng() - moscow.lng()).abs() < EPSILON,
                "Longitude mismatch at zoom {zoom}"
            );
        }
    }

    #[test]
    fn scale_calculation() {
        let proj = WebMercator::new();

        assert!((proj.scale(0) - 256.0).abs() < EPSILON);
        assert!((proj.scale(1) - 512.0).abs() < EPSILON);
        assert!((proj.scale(2) - 1024.0).abs() < EPSILON);
        assert!((proj.scale(10) - 262_144.0).abs() < EPSILON);
    }

    #[test]
    fn tiles_count() {
        let proj = WebMercator::new();

        assert_eq!(proj.tiles_at_zoom(0), 1);
        assert_eq!(proj.tiles_at_zoom(1), 2);
        assert_eq!(proj.tiles_at_zoom(2), 4);
        assert_eq!(proj.tiles_at_zoom(10), 1024);
    }

    #[test]
    fn tile_coordinates() {
        let moscow = LatLng::new(55.7558, 37.6173);
        let (x, y) = latlng_to_tile(&moscow, 10);

        assert!(x > 0 && x < 1024);
        assert!(y > 0 && y < 1024);
    }

    #[test]
    fn tile_bounds_roundtrip() {
        let (sw, ne) = tile_to_bounds(618, 320, 10);

        let center = LatLng::new(
            (sw.lat() + ne.lat()) / 2.0,
            (sw.lng() + ne.lng()) / 2.0
        );
        let (x, y) = latlng_to_tile(&center, 10);

        assert_eq!(x, 618);
        assert_eq!(y, 320);
    }

    #[test]
    fn latitude_clamping() {
        let proj = WebMercator::new();

        let extreme_north = LatLng::new(80.0, 0.0);
        let pixel = proj.project(&extreme_north, 10);
        assert!(pixel.y() > 0.0);

        let over_limit = LatLng::new(90.0, 0.0);
        let pixel_over = proj.project(&over_limit, 10);
        assert!(pixel_over.y() >= 0.0);
    }
}
