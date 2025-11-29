/// Viewport transformation for map rendering.
///
/// Manages the relationship between world coordinates, screen coordinates,
/// and the current view state including center position and zoom level.
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

use crate::geometry::{
    Bounds, LatLng, LatLngBounds, Point,
    projection::{TILE_SIZE, WebMercator}
};

/// Minimum allowed zoom level.
pub const MIN_ZOOM: u8 = 0;

/// Maximum allowed zoom level.
pub const MAX_ZOOM: u8 = 22;

/// Viewport transformation state.
///
/// Tracks the current view position, zoom level, and container dimensions.
/// Provides methods to convert between geographic, world pixel, and screen
/// coordinates.
///
/// # Examples
///
/// ```
/// use widget_map_core::viewport::Transform;
/// use widget_map_core::geometry::LatLng;
///
/// let mut transform = Transform::new(800.0, 600.0);
/// transform.set_center(LatLng::new(55.7558, 37.6173));
/// transform.set_zoom(10.0);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
#[wasm_bindgen]
pub struct Transform {
    width:      f64,
    height:     f64,
    center:     LatLng,
    zoom:       f64,
    min_zoom:   u8,
    max_zoom:   u8,
    projection: WebMercator
}

#[wasm_bindgen]
impl Transform {
    /// Creates a new transform with the given container dimensions.
    ///
    /// # Arguments
    ///
    /// * `width` - Container width in pixels
    /// * `height` - Container height in pixels
    ///
    /// # Examples
    ///
    /// ```
    /// use widget_map_core::viewport::Transform;
    ///
    /// let transform = Transform::new(800.0, 600.0);
    /// ```
    #[wasm_bindgen(constructor)]
    #[must_use]
    pub fn new(width: f64, height: f64) -> Self {
        Self {
            width,
            height,
            center: LatLng::new(0.0, 0.0),
            zoom: 0.0,
            min_zoom: MIN_ZOOM,
            max_zoom: MAX_ZOOM,
            projection: WebMercator::new()
        }
    }

    /// Returns the container width.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn width(&self) -> f64 {
        self.width
    }

    /// Returns the container height.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn height(&self) -> f64 {
        self.height
    }

    /// Sets the container dimensions.
    ///
    /// # Arguments
    ///
    /// * `width` - New width in pixels
    /// * `height` - New height in pixels
    pub fn resize(&mut self, width: f64, height: f64) {
        self.width = width;
        self.height = height;
    }

    /// Returns the current center position.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn center(&self) -> LatLng {
        self.center
    }

    /// Sets the center position.
    ///
    /// # Arguments
    ///
    /// * `center` - New center position in geographic coordinates
    #[wasm_bindgen(setter)]
    pub fn set_center(&mut self, center: LatLng) {
        self.center = center.wrapped();
    }

    /// Returns the current zoom level.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn zoom(&self) -> f64 {
        self.zoom
    }

    /// Sets the zoom level.
    ///
    /// The zoom is clamped to the configured min/max range.
    ///
    /// # Arguments
    ///
    /// * `zoom` - New zoom level
    #[wasm_bindgen(setter)]
    pub fn set_zoom(&mut self, zoom: f64) {
        self.zoom = zoom.clamp(f64::from(self.min_zoom), f64::from(self.max_zoom));
    }

    /// Returns the minimum zoom level.
    #[wasm_bindgen(getter, js_name = minZoom)]
    #[must_use]
    pub fn min_zoom(&self) -> u8 {
        self.min_zoom
    }

    /// Sets the minimum zoom level.
    #[wasm_bindgen(setter, js_name = minZoom)]
    pub fn set_min_zoom(&mut self, min_zoom: u8) {
        self.min_zoom = min_zoom.min(self.max_zoom);
        self.zoom = self.zoom.max(f64::from(self.min_zoom));
    }

    /// Returns the maximum zoom level.
    #[wasm_bindgen(getter, js_name = maxZoom)]
    #[must_use]
    pub fn max_zoom(&self) -> u8 {
        self.max_zoom
    }

    /// Sets the maximum zoom level.
    #[wasm_bindgen(setter, js_name = maxZoom)]
    pub fn set_max_zoom(&mut self, max_zoom: u8) {
        self.max_zoom = max_zoom.max(self.min_zoom).min(MAX_ZOOM);
        self.zoom = self.zoom.min(f64::from(self.max_zoom));
    }

    /// Returns the integer zoom level for tile loading.
    #[wasm_bindgen(js_name = tileZoom)]
    #[must_use]
    pub fn tile_zoom(&self) -> u8 {
        self.zoom.floor() as u8
    }

    /// Returns the current scale (pixels per world unit).
    #[must_use]
    pub fn scale(&self) -> f64 {
        TILE_SIZE * 2f64.powf(self.zoom)
    }

    /// Converts screen coordinates to geographic coordinates.
    ///
    /// # Arguments
    ///
    /// * `point` - Screen position relative to container
    ///
    /// # Returns
    ///
    /// Geographic coordinates at that screen position.
    ///
    /// # Examples
    ///
    /// ```
    /// use widget_map_core::viewport::Transform;
    /// use widget_map_core::geometry::Point;
    ///
    /// let transform = Transform::new(800.0, 600.0);
    /// let latlng = transform.screen_to_latlng(&Point::new(400.0, 300.0));
    /// ```
    #[wasm_bindgen(js_name = screenToLatLng)]
    #[must_use]
    pub fn screen_to_latlng(&self, point: &Point) -> LatLng {
        let world = self.screen_to_world(point);
        self.world_to_latlng(&world)
    }

    /// Converts geographic coordinates to screen coordinates.
    ///
    /// # Arguments
    ///
    /// * `latlng` - Geographic coordinates
    ///
    /// # Returns
    ///
    /// Screen position relative to container.
    ///
    /// # Examples
    ///
    /// ```
    /// use widget_map_core::viewport::Transform;
    /// use widget_map_core::geometry::LatLng;
    ///
    /// let transform = Transform::new(800.0, 600.0);
    /// let screen = transform.latlng_to_screen(&LatLng::new(55.7558, 37.6173));
    /// ```
    #[wasm_bindgen(js_name = latLngToScreen)]
    #[must_use]
    pub fn latlng_to_screen(&self, latlng: &LatLng) -> Point {
        let world = self.latlng_to_world(latlng);
        self.world_to_screen(&world)
    }

    /// Converts screen coordinates to world pixel coordinates.
    ///
    /// # Arguments
    ///
    /// * `point` - Screen position
    ///
    /// # Returns
    ///
    /// World pixel coordinates at the current zoom level.
    #[must_use]
    pub fn screen_to_world(&self, point: &Point) -> Point {
        let center_world = self.center_world();
        Point::new(
            center_world.x() + (point.x() - self.width / 2.0),
            center_world.y() + (point.y() - self.height / 2.0)
        )
    }

    /// Converts world pixel coordinates to screen coordinates.
    ///
    /// # Arguments
    ///
    /// * `point` - World pixel coordinates
    ///
    /// # Returns
    ///
    /// Screen position relative to container.
    #[must_use]
    pub fn world_to_screen(&self, point: &Point) -> Point {
        let center_world = self.center_world();
        Point::new(
            point.x() - center_world.x() + self.width / 2.0,
            point.y() - center_world.y() + self.height / 2.0
        )
    }

    /// Converts geographic coordinates to world pixel coordinates.
    ///
    /// # Arguments
    ///
    /// * `latlng` - Geographic coordinates
    ///
    /// # Returns
    ///
    /// World pixel coordinates at the current zoom level.
    #[must_use]
    pub fn latlng_to_world(&self, latlng: &LatLng) -> Point {
        self.projection.project(latlng, self.tile_zoom())
    }

    /// Converts world pixel coordinates to geographic coordinates.
    ///
    /// # Arguments
    ///
    /// * `point` - World pixel coordinates
    ///
    /// # Returns
    ///
    /// Geographic coordinates.
    #[must_use]
    pub fn world_to_latlng(&self, point: &Point) -> LatLng {
        self.projection.unproject(point, self.tile_zoom())
    }

    /// Returns the visible geographic bounds.
    ///
    /// # Returns
    ///
    /// Bounding box of the currently visible map area.
    #[wasm_bindgen(js_name = getBounds)]
    #[must_use]
    pub fn bounds(&self) -> LatLngBounds {
        let sw = self.screen_to_latlng(&Point::new(0.0, self.height));
        let ne = self.screen_to_latlng(&Point::new(self.width, 0.0));
        LatLngBounds::new(sw, ne)
    }

    /// Returns the visible pixel bounds in world coordinates.
    ///
    /// # Returns
    ///
    /// Pixel bounds of the visible area.
    #[must_use]
    pub fn pixel_bounds(&self) -> Bounds {
        let min = self.screen_to_world(&Point::new(0.0, 0.0));
        let max = self.screen_to_world(&Point::new(self.width, self.height));
        Bounds::new(min, max)
    }

    /// Pans the map by a pixel offset.
    ///
    /// # Arguments
    ///
    /// * `dx` - Horizontal offset in pixels (positive = east)
    /// * `dy` - Vertical offset in pixels (positive = south)
    pub fn pan_by(&mut self, dx: f64, dy: f64) {
        let new_center = self.screen_to_latlng(&Point::new(
            self.width / 2.0 + dx,
            self.height / 2.0 + dy
        ));
        self.set_center(new_center);
    }

    /// Zooms the map around a screen point.
    ///
    /// # Arguments
    ///
    /// * `delta` - Zoom level change (positive = zoom in)
    /// * `anchor` - Screen point to keep fixed during zoom
    pub fn zoom_around(&mut self, delta: f64, anchor: &Point) {
        let before = self.screen_to_latlng(anchor);
        self.set_zoom(self.zoom + delta);
        let after = self.latlng_to_screen(&before);

        let dx = anchor.x() - after.x();
        let dy = anchor.y() - after.y();
        self.pan_by(-dx, -dy);
    }

    /// Fits the view to contain the given bounds.
    ///
    /// # Arguments
    ///
    /// * `bounds` - Geographic bounds to fit
    /// * `padding` - Optional padding in pixels
    #[wasm_bindgen(js_name = fitBounds)]
    pub fn fit_bounds(&mut self, bounds: &LatLngBounds, padding: Option<f64>) {
        let pad = padding.unwrap_or(0.0);
        let available_width = (self.width - 2.0 * pad).max(1.0);
        let available_height = (self.height - 2.0 * pad).max(1.0);

        let sw_pixel = self.projection.project(&bounds.sw(), MAX_ZOOM);
        let ne_pixel = self.projection.project(&bounds.ne(), MAX_ZOOM);

        let bounds_width = (ne_pixel.x() - sw_pixel.x()).abs();
        let bounds_height = (sw_pixel.y() - ne_pixel.y()).abs();

        let zoom_x = (available_width / bounds_width).log2() + f64::from(MAX_ZOOM);
        let zoom_y = (available_height / bounds_height).log2() + f64::from(MAX_ZOOM);

        self.set_zoom(zoom_x.min(zoom_y));
        self.set_center(bounds.center());
    }
}

impl Transform {
    /// Returns the center position in world pixel coordinates.
    fn center_world(&self) -> Point {
        self.projection.project(&self.center, self.tile_zoom())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPSILON: f64 = 1e-6;

    #[test]
    fn new_transform() {
        let transform = Transform::new(800.0, 600.0);
        assert!((transform.width() - 800.0).abs() < EPSILON);
        assert!((transform.height() - 600.0).abs() < EPSILON);
        assert!((transform.zoom() - 0.0).abs() < EPSILON);
    }

    #[test]
    fn set_center_wraps() {
        let mut transform = Transform::new(800.0, 600.0);
        transform.set_center(LatLng::new(0.0, 200.0));
        assert!((transform.center().lng() - (-160.0)).abs() < EPSILON);
    }

    #[test]
    fn zoom_clamping() {
        let mut transform = Transform::new(800.0, 600.0);

        transform.set_zoom(-5.0);
        assert!((transform.zoom() - 0.0).abs() < EPSILON);

        transform.set_zoom(30.0);
        assert!((transform.zoom() - 22.0).abs() < EPSILON);
    }

    #[test]
    fn screen_center_roundtrip() {
        let mut transform = Transform::new(800.0, 600.0);
        transform.set_center(LatLng::new(55.7558, 37.6173));
        transform.set_zoom(10.0);

        let center_screen = Point::new(400.0, 300.0);
        let latlng = transform.screen_to_latlng(&center_screen);

        assert!((latlng.lat() - 55.7558).abs() < 0.001);
        assert!((latlng.lng() - 37.6173).abs() < 0.001);
    }

    #[test]
    fn pan_by() {
        let mut transform = Transform::new(800.0, 600.0);
        transform.set_center(LatLng::new(55.0, 37.0));
        transform.set_zoom(10.0);

        let before = transform.center();
        transform.pan_by(100.0, 0.0);
        let after = transform.center();

        assert!(after.lng() > before.lng());
    }

    #[test]
    fn tile_zoom() {
        let mut transform = Transform::new(800.0, 600.0);

        transform.set_zoom(10.5);
        assert_eq!(transform.tile_zoom(), 10);

        transform.set_zoom(10.9);
        assert_eq!(transform.tile_zoom(), 10);

        transform.set_zoom(11.0);
        assert_eq!(transform.tile_zoom(), 11);
    }
}
