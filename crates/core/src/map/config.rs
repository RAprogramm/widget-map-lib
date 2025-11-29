/// Map configuration and options.
///
/// Provides configuration structures for initializing and
/// customizing map behavior.
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

use crate::cluster::ClusterOptions;
use crate::geometry::LatLng;
use crate::tiles::TileLayer;

/// Map configuration options.
///
/// Used when creating a new map instance to set initial view,
/// tile source, and behavior options.
///
/// # Examples
///
/// ```
/// use widget_map_core::map::MapConfig;
/// use widget_map_core::geometry::LatLng;
///
/// let config = MapConfig::new()
///     .with_center(LatLng::new(55.7558, 37.6173))
///     .with_zoom(10.0);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
#[wasm_bindgen]
pub struct MapConfig {
    center:                  LatLng,
    zoom:                    f64,
    min_zoom:                u8,
    max_zoom:                u8,
    tile_url:                Option<String>,
    scroll_wheel_zoom:       bool,
    double_click_zoom:       bool,
    dragging:                bool,
    inertia:                 bool,
    inertia_deceleration:    f64,
    inertia_max_speed:       f64,
    touch_zoom:              bool,
    bounce_at_zoom_limits:   bool,
    keyboard:                bool,
    keyboard_pan_delta:      f64,
    max_bounds:              Option<String>,
    cluster_enabled:         bool,
    cluster_radius:          f64,
    attribution:             Option<String>,
    zoom_animation:          bool,
    zoom_animation_threshold: u8,
    fade_animation:          bool
}

#[wasm_bindgen]
impl MapConfig {
    /// Creates a new map configuration with default values.
    #[wasm_bindgen(constructor)]
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the initial center position.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn center(&self) -> LatLng {
        self.center
    }

    /// Sets the initial center position.
    #[wasm_bindgen(setter)]
    pub fn set_center(&mut self, center: LatLng) {
        self.center = center;
    }

    /// Returns the initial zoom level.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn zoom(&self) -> f64 {
        self.zoom
    }

    /// Sets the initial zoom level.
    #[wasm_bindgen(setter)]
    pub fn set_zoom(&mut self, zoom: f64) {
        self.zoom = zoom;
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
        self.min_zoom = min_zoom;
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
        self.max_zoom = max_zoom;
    }

    /// Returns the tile server URL template.
    #[wasm_bindgen(getter, js_name = tileUrl)]
    #[must_use]
    pub fn tile_url(&self) -> Option<String> {
        self.tile_url.clone()
    }

    /// Sets the tile server URL template.
    #[wasm_bindgen(setter, js_name = tileUrl)]
    pub fn set_tile_url(&mut self, url: Option<String>) {
        self.tile_url = url;
    }

    /// Returns whether scroll wheel zoom is enabled.
    #[wasm_bindgen(getter, js_name = scrollWheelZoom)]
    #[must_use]
    pub fn scroll_wheel_zoom(&self) -> bool {
        self.scroll_wheel_zoom
    }

    /// Sets whether scroll wheel zoom is enabled.
    #[wasm_bindgen(setter, js_name = scrollWheelZoom)]
    pub fn set_scroll_wheel_zoom(&mut self, enabled: bool) {
        self.scroll_wheel_zoom = enabled;
    }

    /// Returns whether double-click zoom is enabled.
    #[wasm_bindgen(getter, js_name = doubleClickZoom)]
    #[must_use]
    pub fn double_click_zoom(&self) -> bool {
        self.double_click_zoom
    }

    /// Sets whether double-click zoom is enabled.
    #[wasm_bindgen(setter, js_name = doubleClickZoom)]
    pub fn set_double_click_zoom(&mut self, enabled: bool) {
        self.double_click_zoom = enabled;
    }

    /// Returns whether dragging is enabled.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn dragging(&self) -> bool {
        self.dragging
    }

    /// Sets whether dragging is enabled.
    #[wasm_bindgen(setter)]
    pub fn set_dragging(&mut self, enabled: bool) {
        self.dragging = enabled;
    }

    /// Returns whether inertia is enabled.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn inertia(&self) -> bool {
        self.inertia
    }

    /// Sets whether inertia is enabled.
    #[wasm_bindgen(setter)]
    pub fn set_inertia(&mut self, enabled: bool) {
        self.inertia = enabled;
    }

    /// Returns whether touch zoom is enabled.
    #[wasm_bindgen(getter, js_name = touchZoom)]
    #[must_use]
    pub fn touch_zoom(&self) -> bool {
        self.touch_zoom
    }

    /// Sets whether touch zoom is enabled.
    #[wasm_bindgen(setter, js_name = touchZoom)]
    pub fn set_touch_zoom(&mut self, enabled: bool) {
        self.touch_zoom = enabled;
    }

    /// Returns whether clustering is enabled.
    #[wasm_bindgen(getter, js_name = clusterEnabled)]
    #[must_use]
    pub fn cluster_enabled(&self) -> bool {
        self.cluster_enabled
    }

    /// Sets whether clustering is enabled.
    #[wasm_bindgen(setter, js_name = clusterEnabled)]
    pub fn set_cluster_enabled(&mut self, enabled: bool) {
        self.cluster_enabled = enabled;
    }

    /// Returns the cluster radius.
    #[wasm_bindgen(getter, js_name = clusterRadius)]
    #[must_use]
    pub fn cluster_radius(&self) -> f64 {
        self.cluster_radius
    }

    /// Sets the cluster radius.
    #[wasm_bindgen(setter, js_name = clusterRadius)]
    pub fn set_cluster_radius(&mut self, radius: f64) {
        self.cluster_radius = radius;
    }

    /// Returns the attribution text.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn attribution(&self) -> Option<String> {
        self.attribution.clone()
    }

    /// Sets the attribution text.
    #[wasm_bindgen(setter)]
    pub fn set_attribution(&mut self, attribution: Option<String>) {
        self.attribution = attribution;
    }
}

impl MapConfig {
    /// Sets the center and returns self for chaining.
    #[must_use]
    pub fn with_center(mut self, center: LatLng) -> Self {
        self.center = center;
        self
    }

    /// Sets the zoom and returns self for chaining.
    #[must_use]
    pub fn with_zoom(mut self, zoom: f64) -> Self {
        self.zoom = zoom;
        self
    }

    /// Sets the zoom range and returns self for chaining.
    #[must_use]
    pub fn with_zoom_range(mut self, min: u8, max: u8) -> Self {
        self.min_zoom = min;
        self.max_zoom = max;
        self
    }

    /// Sets the tile URL and returns self for chaining.
    #[must_use]
    pub fn with_tile_url(mut self, url: &str) -> Self {
        self.tile_url = Some(url.to_owned());
        self
    }

    /// Enables or disables dragging.
    #[must_use]
    pub fn with_dragging(mut self, enabled: bool) -> Self {
        self.dragging = enabled;
        self
    }

    /// Enables or disables inertia.
    #[must_use]
    pub fn with_inertia(mut self, enabled: bool) -> Self {
        self.inertia = enabled;
        self
    }

    /// Enables or disables clustering.
    #[must_use]
    pub fn with_clustering(mut self, enabled: bool, radius: f64) -> Self {
        self.cluster_enabled = enabled;
        self.cluster_radius = radius;
        self
    }

    /// Sets the attribution text.
    #[must_use]
    pub fn with_attribution(mut self, attribution: &str) -> Self {
        self.attribution = Some(attribution.to_owned());
        self
    }

    /// Creates a TileLayer from this configuration.
    #[must_use]
    pub fn create_tile_layer(&self) -> Option<TileLayer> {
        self.tile_url.as_ref().map(|url| {
            let mut layer = TileLayer::new(url);
            layer.set_min_zoom(self.min_zoom);
            layer.set_max_zoom(self.max_zoom);
            if let Some(ref attr) = self.attribution {
                layer.set_attribution(Some(attr.clone()));
            }
            layer
        })
    }

    /// Creates ClusterOptions from this configuration.
    #[must_use]
    pub fn create_cluster_options(&self) -> ClusterOptions {
        ClusterOptions::new().with_radius(self.cluster_radius).with_max_zoom(self.max_zoom)
    }

    /// Returns inertia deceleration factor.
    #[must_use]
    pub fn inertia_deceleration(&self) -> f64 {
        self.inertia_deceleration
    }

    /// Returns maximum inertia speed.
    #[must_use]
    pub fn inertia_max_speed(&self) -> f64 {
        self.inertia_max_speed
    }

    /// Returns keyboard pan delta.
    #[must_use]
    pub fn keyboard_pan_delta(&self) -> f64 {
        self.keyboard_pan_delta
    }
}

impl Default for MapConfig {
    fn default() -> Self {
        Self {
            center:                   LatLng::new(0.0, 0.0),
            zoom:                     1.0,
            min_zoom:                 0,
            max_zoom:                 19,
            tile_url:                 None,
            scroll_wheel_zoom:        true,
            double_click_zoom:        true,
            dragging:                 true,
            inertia:                  true,
            inertia_deceleration:     3000.0,
            inertia_max_speed:        1500.0,
            touch_zoom:               true,
            bounce_at_zoom_limits:    true,
            keyboard:                 true,
            keyboard_pan_delta:       80.0,
            max_bounds:               None,
            cluster_enabled:          false,
            cluster_radius:           40.0,
            attribution:              None,
            zoom_animation:           true,
            zoom_animation_threshold: 4,
            fade_animation:           true
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config() {
        let config = MapConfig::new();
        assert!((config.zoom() - 1.0).abs() < f64::EPSILON);
        assert_eq!(config.min_zoom(), 0);
        assert_eq!(config.max_zoom(), 19);
        assert!(config.dragging());
        assert!(config.scroll_wheel_zoom());
    }

    #[test]
    fn builder_pattern() {
        let config = MapConfig::new()
            .with_center(LatLng::new(55.0, 37.0))
            .with_zoom(10.0)
            .with_tile_url("https://tiles.example.com/{z}/{x}/{y}.png")
            .with_clustering(true, 50.0);

        assert!((config.center().lat() - 55.0).abs() < f64::EPSILON);
        assert!((config.zoom() - 10.0).abs() < f64::EPSILON);
        assert!(config.tile_url().is_some());
        assert!(config.cluster_enabled());
        assert!((config.cluster_radius() - 50.0).abs() < f64::EPSILON);
    }

    #[test]
    fn create_tile_layer() {
        let config =
            MapConfig::new().with_tile_url("https://tiles.example.com/{z}/{x}/{y}.png").with_zoom_range(5, 18);

        let layer = config.create_tile_layer();
        assert!(layer.is_some());

        let layer = layer.unwrap();
        assert_eq!(layer.min_zoom(), 5);
        assert_eq!(layer.max_zoom(), 18);
    }
}
