/// Geographic and pixel point types.
///
/// Provides strongly-typed point representations for geographic coordinates
/// and screen/pixel positions with conversion utilities.
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

/// Geographic coordinates in WGS84 datum.
///
/// Latitude ranges from -90 to 90 degrees.
/// Longitude ranges from -180 to 180 degrees.
///
/// # Examples
///
/// ```
/// use widget_map_core::geometry::LatLng;
///
/// let moscow = LatLng::new(55.7558, 37.6173);
/// assert!(moscow.is_valid());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[wasm_bindgen]
pub struct LatLng {
    lat: f64,
    lng: f64
}

#[wasm_bindgen]
impl LatLng {
    /// Creates a new geographic point.
    ///
    /// # Arguments
    ///
    /// * `lat` - Latitude in degrees (-90 to 90)
    /// * `lng` - Longitude in degrees (-180 to 180)
    ///
    /// # Examples
    ///
    /// ```
    /// use widget_map_core::geometry::LatLng;
    ///
    /// let point = LatLng::new(55.7558, 37.6173);
    /// ```
    #[wasm_bindgen(constructor)]
    #[must_use]
    pub fn new(lat: f64, lng: f64) -> Self {
        Self { lat, lng }
    }

    /// Returns the latitude component.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn lat(&self) -> f64 {
        self.lat
    }

    /// Returns the longitude component.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn lng(&self) -> f64 {
        self.lng
    }

    /// Sets the latitude component.
    #[wasm_bindgen(setter)]
    pub fn set_lat(&mut self, lat: f64) {
        self.lat = lat;
    }

    /// Sets the longitude component.
    #[wasm_bindgen(setter)]
    pub fn set_lng(&mut self, lng: f64) {
        self.lng = lng;
    }

    /// Checks if coordinates are within valid geographic bounds.
    ///
    /// # Returns
    ///
    /// `true` if latitude is in [-90, 90] and longitude is in [-180, 180].
    ///
    /// # Examples
    ///
    /// ```
    /// use widget_map_core::geometry::LatLng;
    ///
    /// let valid = LatLng::new(55.0, 37.0);
    /// assert!(valid.is_valid());
    ///
    /// let invalid = LatLng::new(91.0, 0.0);
    /// assert!(!invalid.is_valid());
    /// ```
    #[wasm_bindgen(js_name = isValid)]
    #[must_use]
    pub fn is_valid(&self) -> bool {
        (-90.0..=90.0).contains(&self.lat) && (-180.0..=180.0).contains(&self.lng)
    }

    /// Normalizes longitude to [-180, 180] range.
    ///
    /// # Examples
    ///
    /// ```
    /// use widget_map_core::geometry::LatLng;
    ///
    /// let mut point = LatLng::new(0.0, 200.0);
    /// point.wrap();
    /// assert!((point.lng() - (-160.0)).abs() < 1e-10);
    /// ```
    pub fn wrap(&mut self) {
        self.lng = ((self.lng + 180.0).rem_euclid(360.0)) - 180.0;
    }

    /// Creates a wrapped copy of the point.
    ///
    /// # Returns
    ///
    /// New `LatLng` with longitude normalized to [-180, 180].
    #[must_use]
    pub fn wrapped(&self) -> Self {
        let mut copy = *self;
        copy.wrap();
        copy
    }

    /// Calculates approximate distance to another point in meters.
    ///
    /// Uses the Haversine formula for spherical Earth approximation.
    ///
    /// # Arguments
    ///
    /// * `other` - Target point
    ///
    /// # Returns
    ///
    /// Distance in meters.
    ///
    /// # Examples
    ///
    /// ```
    /// use widget_map_core::geometry::LatLng;
    ///
    /// let moscow = LatLng::new(55.7558, 37.6173);
    /// let spb = LatLng::new(59.9343, 30.3351);
    /// let distance = moscow.distance_to(&spb);
    /// assert!((distance - 634_000.0).abs() < 10_000.0);
    /// ```
    #[wasm_bindgen(js_name = distanceTo)]
    #[must_use]
    pub fn distance_to(&self, other: &LatLng) -> f64 {
        const EARTH_RADIUS: f64 = 6_371_000.0;

        let lat1 = self.lat.to_radians();
        let lat2 = other.lat.to_radians();
        let delta_lat = (other.lat - self.lat).to_radians();
        let delta_lng = (other.lng - self.lng).to_radians();

        let a = (delta_lat / 2.0).sin().powi(2)
            + lat1.cos() * lat2.cos() * (delta_lng / 2.0).sin().powi(2);
        let c = 2.0 * a.sqrt().atan2((1.0 - a).sqrt());

        EARTH_RADIUS * c
    }
}

/// Screen/pixel coordinates.
///
/// Represents a position in pixel space relative to the map container
/// or tile coordinate space.
///
/// # Examples
///
/// ```
/// use widget_map_core::geometry::Point;
///
/// let point = Point::new(100.0, 200.0);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[wasm_bindgen]
pub struct Point {
    x: f64,
    y: f64
}

#[wasm_bindgen]
impl Point {
    /// Creates a new pixel point.
    ///
    /// # Arguments
    ///
    /// * `x` - Horizontal position
    /// * `y` - Vertical position
    #[wasm_bindgen(constructor)]
    #[must_use]
    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    /// Creates a point at the origin (0, 0).
    #[must_use]
    pub fn zero() -> Self {
        Self { x: 0.0, y: 0.0 }
    }

    /// Returns the X coordinate.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn x(&self) -> f64 {
        self.x
    }

    /// Returns the Y coordinate.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn y(&self) -> f64 {
        self.y
    }

    /// Sets the X coordinate.
    #[wasm_bindgen(setter)]
    pub fn set_x(&mut self, x: f64) {
        self.x = x;
    }

    /// Sets the Y coordinate.
    #[wasm_bindgen(setter)]
    pub fn set_y(&mut self, y: f64) {
        self.y = y;
    }

    /// Adds another point's coordinates to this point.
    ///
    /// # Arguments
    ///
    /// * `other` - Point to add
    ///
    /// # Returns
    ///
    /// New point with summed coordinates.
    #[must_use]
    pub fn add(&self, other: &Point) -> Self {
        Self {
            x: self.x + other.x,
            y: self.y + other.y
        }
    }

    /// Subtracts another point's coordinates from this point.
    ///
    /// # Arguments
    ///
    /// * `other` - Point to subtract
    ///
    /// # Returns
    ///
    /// New point with subtracted coordinates.
    #[must_use]
    pub fn subtract(&self, other: &Point) -> Self {
        Self {
            x: self.x - other.x,
            y: self.y - other.y
        }
    }

    /// Multiplies coordinates by a scalar.
    ///
    /// # Arguments
    ///
    /// * `factor` - Multiplication factor
    ///
    /// # Returns
    ///
    /// New point with scaled coordinates.
    #[must_use]
    pub fn multiply(&self, factor: f64) -> Self {
        Self {
            x: self.x * factor,
            y: self.y * factor
        }
    }

    /// Divides coordinates by a scalar.
    ///
    /// # Arguments
    ///
    /// * `divisor` - Division factor (must be non-zero)
    ///
    /// # Returns
    ///
    /// New point with divided coordinates.
    #[must_use]
    pub fn divide(&self, divisor: f64) -> Self {
        Self {
            x: self.x / divisor,
            y: self.y / divisor
        }
    }

    /// Calculates the Euclidean distance to another point.
    ///
    /// # Arguments
    ///
    /// * `other` - Target point
    ///
    /// # Returns
    ///
    /// Distance in pixels.
    #[wasm_bindgen(js_name = distanceTo)]
    #[must_use]
    pub fn distance_to(&self, other: &Point) -> f64 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        (dx * dx + dy * dy).sqrt()
    }

    /// Rounds coordinates to the nearest integer values.
    ///
    /// # Returns
    ///
    /// New point with rounded coordinates.
    #[must_use]
    pub fn round(&self) -> Self {
        Self {
            x: self.x.round(),
            y: self.y.round()
        }
    }

    /// Floors coordinates to integer values.
    ///
    /// # Returns
    ///
    /// New point with floored coordinates.
    #[must_use]
    pub fn floor(&self) -> Self {
        Self {
            x: self.x.floor(),
            y: self.y.floor()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn latlng_validity() {
        assert!(LatLng::new(0.0, 0.0).is_valid());
        assert!(LatLng::new(90.0, 180.0).is_valid());
        assert!(LatLng::new(-90.0, -180.0).is_valid());
        assert!(!LatLng::new(91.0, 0.0).is_valid());
        assert!(!LatLng::new(0.0, 181.0).is_valid());
    }

    #[test]
    fn latlng_wrap() {
        let mut point = LatLng::new(0.0, 200.0);
        point.wrap();
        assert!((point.lng() - (-160.0)).abs() < 1e-10);

        let mut point2 = LatLng::new(0.0, -200.0);
        point2.wrap();
        assert!((point2.lng() - 160.0).abs() < 1e-10);
    }

    #[test]
    fn latlng_distance() {
        let moscow = LatLng::new(55.7558, 37.6173);
        let spb = LatLng::new(59.9343, 30.3351);
        let distance = moscow.distance_to(&spb);
        assert!((distance - 634_000.0).abs() < 10_000.0);
    }

    #[test]
    fn point_operations() {
        let p1 = Point::new(10.0, 20.0);
        let p2 = Point::new(5.0, 10.0);

        let sum = p1.add(&p2);
        assert!((sum.x() - 15.0).abs() < f64::EPSILON);
        assert!((sum.y() - 30.0).abs() < f64::EPSILON);

        let diff = p1.subtract(&p2);
        assert!((diff.x() - 5.0).abs() < f64::EPSILON);
        assert!((diff.y() - 10.0).abs() < f64::EPSILON);

        let scaled = p1.multiply(2.0);
        assert!((scaled.x() - 20.0).abs() < f64::EPSILON);
        assert!((scaled.y() - 40.0).abs() < f64::EPSILON);
    }

    #[test]
    fn point_distance() {
        let p1 = Point::new(0.0, 0.0);
        let p2 = Point::new(3.0, 4.0);
        assert!((p1.distance_to(&p2) - 5.0).abs() < f64::EPSILON);
    }
}
