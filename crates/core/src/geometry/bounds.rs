/// Bounding box types for geographic and pixel coordinates.
///
/// Provides axis-aligned bounding boxes for spatial queries,
/// viewport calculations, and containment tests.
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

use super::point::{LatLng, Point};

/// Geographic bounding box in WGS84 coordinates.
///
/// Defined by southwest and northeast corners.
///
/// # Examples
///
/// ```
/// use widget_map_core::geometry::{LatLng, LatLngBounds};
///
/// let sw = LatLng::new(55.0, 37.0);
/// let ne = LatLng::new(56.0, 38.0);
/// let bounds = LatLngBounds::new(sw, ne);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[wasm_bindgen]
pub struct LatLngBounds {
    sw: LatLng,
    ne: LatLng
}

#[wasm_bindgen]
impl LatLngBounds {
    /// Creates a new geographic bounding box.
    ///
    /// # Arguments
    ///
    /// * `sw` - Southwest corner (minimum lat/lng)
    /// * `ne` - Northeast corner (maximum lat/lng)
    ///
    /// # Examples
    ///
    /// ```
    /// use widget_map_core::geometry::{LatLng, LatLngBounds};
    ///
    /// let bounds = LatLngBounds::new(
    ///     LatLng::new(55.0, 37.0),
    ///     LatLng::new(56.0, 38.0)
    /// );
    /// ```
    #[wasm_bindgen(constructor)]
    #[must_use]
    pub fn new(sw: LatLng, ne: LatLng) -> Self {
        Self { sw, ne }
    }

    /// Creates bounds from corner coordinates.
    ///
    /// # Arguments
    ///
    /// * `south` - Southern latitude
    /// * `west` - Western longitude
    /// * `north` - Northern latitude
    /// * `east` - Eastern longitude
    #[wasm_bindgen(js_name = fromCoordinates)]
    #[must_use]
    pub fn from_coordinates(south: f64, west: f64, north: f64, east: f64) -> Self {
        Self {
            sw: LatLng::new(south, west),
            ne: LatLng::new(north, east)
        }
    }

    /// Returns the southwest corner.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn sw(&self) -> LatLng {
        self.sw
    }

    /// Returns the northeast corner.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn ne(&self) -> LatLng {
        self.ne
    }

    /// Returns the northwest corner.
    #[wasm_bindgen(js_name = getNorthWest)]
    #[must_use]
    pub fn north_west(&self) -> LatLng {
        LatLng::new(self.ne.lat(), self.sw.lng())
    }

    /// Returns the southeast corner.
    #[wasm_bindgen(js_name = getSouthEast)]
    #[must_use]
    pub fn south_east(&self) -> LatLng {
        LatLng::new(self.sw.lat(), self.ne.lng())
    }

    /// Returns the center point of the bounds.
    ///
    /// # Examples
    ///
    /// ```
    /// use widget_map_core::geometry::{LatLng, LatLngBounds};
    ///
    /// let bounds = LatLngBounds::from_coordinates(55.0, 37.0, 56.0, 38.0);
    /// let center = bounds.center();
    /// assert!((center.lat() - 55.5).abs() < 1e-10);
    /// assert!((center.lng() - 37.5).abs() < 1e-10);
    /// ```
    #[wasm_bindgen(js_name = getCenter)]
    #[must_use]
    pub fn center(&self) -> LatLng {
        LatLng::new(
            (self.sw.lat() + self.ne.lat()) / 2.0,
            (self.sw.lng() + self.ne.lng()) / 2.0
        )
    }

    /// Checks if a point is within the bounds.
    ///
    /// # Arguments
    ///
    /// * `point` - Point to test
    ///
    /// # Returns
    ///
    /// `true` if the point is inside or on the boundary.
    ///
    /// # Examples
    ///
    /// ```
    /// use widget_map_core::geometry::{LatLng, LatLngBounds};
    ///
    /// let bounds = LatLngBounds::from_coordinates(55.0, 37.0, 56.0, 38.0);
    /// assert!(bounds.contains(&LatLng::new(55.5, 37.5)));
    /// assert!(!bounds.contains(&LatLng::new(60.0, 37.5)));
    /// ```
    #[must_use]
    pub fn contains(&self, point: &LatLng) -> bool {
        let lat_in = point.lat() >= self.sw.lat() && point.lat() <= self.ne.lat();
        let lng_in = point.lng() >= self.sw.lng() && point.lng() <= self.ne.lng();
        lat_in && lng_in
    }

    /// Checks if this bounds intersects with another.
    ///
    /// # Arguments
    ///
    /// * `other` - Bounds to test intersection with
    ///
    /// # Returns
    ///
    /// `true` if the bounds overlap.
    #[must_use]
    pub fn intersects(&self, other: &LatLngBounds) -> bool {
        let lat_overlap = self.sw.lat() <= other.ne.lat() && self.ne.lat() >= other.sw.lat();
        let lng_overlap = self.sw.lng() <= other.ne.lng() && self.ne.lng() >= other.sw.lng();
        lat_overlap && lng_overlap
    }

    /// Extends the bounds to include a point.
    ///
    /// # Arguments
    ///
    /// * `point` - Point to include
    ///
    /// # Returns
    ///
    /// New bounds that include the original bounds and the point.
    #[must_use]
    pub fn extend(&self, point: &LatLng) -> Self {
        Self {
            sw: LatLng::new(self.sw.lat().min(point.lat()), self.sw.lng().min(point.lng())),
            ne: LatLng::new(self.ne.lat().max(point.lat()), self.ne.lng().max(point.lng()))
        }
    }

    /// Returns the width of the bounds in degrees.
    #[wasm_bindgen(js_name = getWidth)]
    #[must_use]
    pub fn width(&self) -> f64 {
        self.ne.lng() - self.sw.lng()
    }

    /// Returns the height of the bounds in degrees.
    #[wasm_bindgen(js_name = getHeight)]
    #[must_use]
    pub fn height(&self) -> f64 {
        self.ne.lat() - self.sw.lat()
    }

    /// Checks if the bounds are valid (non-inverted).
    #[wasm_bindgen(js_name = isValid)]
    #[must_use]
    pub fn is_valid(&self) -> bool {
        self.sw.lat() <= self.ne.lat()
            && self.sw.lng() <= self.ne.lng()
            && self.sw.is_valid()
            && self.ne.is_valid()
    }
}

/// Pixel-space bounding box.
///
/// Used for screen coordinates, tile bounds, and rendering regions.
///
/// # Examples
///
/// ```
/// use widget_map_core::geometry::{Point, Bounds};
///
/// let bounds = Bounds::new(Point::new(0.0, 0.0), Point::new(100.0, 100.0));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[wasm_bindgen]
pub struct Bounds {
    min: Point,
    max: Point
}

#[wasm_bindgen]
impl Bounds {
    /// Creates a new pixel bounding box.
    ///
    /// # Arguments
    ///
    /// * `min` - Top-left corner (minimum x/y)
    /// * `max` - Bottom-right corner (maximum x/y)
    #[wasm_bindgen(constructor)]
    #[must_use]
    pub fn new(min: Point, max: Point) -> Self {
        Self { min, max }
    }

    /// Creates bounds from coordinates.
    ///
    /// # Arguments
    ///
    /// * `min_x` - Minimum X coordinate
    /// * `min_y` - Minimum Y coordinate
    /// * `max_x` - Maximum X coordinate
    /// * `max_y` - Maximum Y coordinate
    #[wasm_bindgen(js_name = fromCoordinates)]
    #[must_use]
    pub fn from_coordinates(min_x: f64, min_y: f64, max_x: f64, max_y: f64) -> Self {
        Self {
            min: Point::new(min_x, min_y),
            max: Point::new(max_x, max_y)
        }
    }

    /// Returns the minimum (top-left) corner.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn min(&self) -> Point {
        self.min
    }

    /// Returns the maximum (bottom-right) corner.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn max(&self) -> Point {
        self.max
    }

    /// Returns the center point of the bounds.
    #[wasm_bindgen(js_name = getCenter)]
    #[must_use]
    pub fn center(&self) -> Point {
        Point::new(
            (self.min.x() + self.max.x()) / 2.0,
            (self.min.y() + self.max.y()) / 2.0
        )
    }

    /// Returns the width of the bounds.
    #[wasm_bindgen(js_name = getWidth)]
    #[must_use]
    pub fn width(&self) -> f64 {
        self.max.x() - self.min.x()
    }

    /// Returns the height of the bounds.
    #[wasm_bindgen(js_name = getHeight)]
    #[must_use]
    pub fn height(&self) -> f64 {
        self.max.y() - self.min.y()
    }

    /// Checks if a point is within the bounds.
    ///
    /// # Arguments
    ///
    /// * `point` - Point to test
    ///
    /// # Returns
    ///
    /// `true` if the point is inside or on the boundary.
    #[must_use]
    pub fn contains_point(&self, point: &Point) -> bool {
        point.x() >= self.min.x()
            && point.x() <= self.max.x()
            && point.y() >= self.min.y()
            && point.y() <= self.max.y()
    }

    /// Checks if this bounds fully contains another bounds.
    ///
    /// # Arguments
    ///
    /// * `other` - Bounds to test containment of
    ///
    /// # Returns
    ///
    /// `true` if other is completely inside this bounds.
    #[must_use]
    pub fn contains_bounds(&self, other: &Bounds) -> bool {
        other.min.x() >= self.min.x()
            && other.max.x() <= self.max.x()
            && other.min.y() >= self.min.y()
            && other.max.y() <= self.max.y()
    }

    /// Checks if this bounds intersects with another.
    ///
    /// # Arguments
    ///
    /// * `other` - Bounds to test intersection with
    ///
    /// # Returns
    ///
    /// `true` if the bounds overlap.
    #[must_use]
    pub fn intersects(&self, other: &Bounds) -> bool {
        self.min.x() <= other.max.x()
            && self.max.x() >= other.min.x()
            && self.min.y() <= other.max.y()
            && self.max.y() >= other.min.y()
    }

    /// Extends the bounds to include a point.
    ///
    /// # Arguments
    ///
    /// * `point` - Point to include
    ///
    /// # Returns
    ///
    /// New bounds that include the original bounds and the point.
    #[must_use]
    pub fn extend_point(&self, point: &Point) -> Self {
        Self {
            min: Point::new(self.min.x().min(point.x()), self.min.y().min(point.y())),
            max: Point::new(self.max.x().max(point.x()), self.max.y().max(point.y()))
        }
    }

    /// Pads the bounds by a given amount on all sides.
    ///
    /// # Arguments
    ///
    /// * `padding` - Amount to add to each side
    ///
    /// # Returns
    ///
    /// New bounds expanded by the padding amount.
    #[must_use]
    pub fn pad(&self, padding: f64) -> Self {
        Self {
            min: Point::new(self.min.x() - padding, self.min.y() - padding),
            max: Point::new(self.max.x() + padding, self.max.y() + padding)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn latlng_bounds_contains() {
        let bounds = LatLngBounds::from_coordinates(55.0, 37.0, 56.0, 38.0);
        assert!(bounds.contains(&LatLng::new(55.5, 37.5)));
        assert!(bounds.contains(&LatLng::new(55.0, 37.0)));
        assert!(bounds.contains(&LatLng::new(56.0, 38.0)));
        assert!(!bounds.contains(&LatLng::new(54.0, 37.5)));
        assert!(!bounds.contains(&LatLng::new(55.5, 39.0)));
    }

    #[test]
    fn latlng_bounds_center() {
        let bounds = LatLngBounds::from_coordinates(55.0, 37.0, 56.0, 38.0);
        let center = bounds.center();
        assert!((center.lat() - 55.5).abs() < 1e-10);
        assert!((center.lng() - 37.5).abs() < 1e-10);
    }

    #[test]
    fn latlng_bounds_intersects() {
        let bounds1 = LatLngBounds::from_coordinates(55.0, 37.0, 56.0, 38.0);
        let bounds2 = LatLngBounds::from_coordinates(55.5, 37.5, 56.5, 38.5);
        let bounds3 = LatLngBounds::from_coordinates(60.0, 40.0, 61.0, 41.0);

        assert!(bounds1.intersects(&bounds2));
        assert!(!bounds1.intersects(&bounds3));
    }

    #[test]
    fn bounds_contains() {
        let bounds = Bounds::from_coordinates(0.0, 0.0, 100.0, 100.0);
        assert!(bounds.contains_point(&Point::new(50.0, 50.0)));
        assert!(bounds.contains_point(&Point::new(0.0, 0.0)));
        assert!(bounds.contains_point(&Point::new(100.0, 100.0)));
        assert!(!bounds.contains_point(&Point::new(-1.0, 50.0)));
        assert!(!bounds.contains_point(&Point::new(50.0, 101.0)));
    }

    #[test]
    fn bounds_pad() {
        let bounds = Bounds::from_coordinates(10.0, 10.0, 90.0, 90.0);
        let padded = bounds.pad(10.0);
        assert!((padded.min().x() - 0.0).abs() < f64::EPSILON);
        assert!((padded.min().y() - 0.0).abs() < f64::EPSILON);
        assert!((padded.max().x() - 100.0).abs() < f64::EPSILON);
        assert!((padded.max().y() - 100.0).abs() < f64::EPSILON);
    }
}
