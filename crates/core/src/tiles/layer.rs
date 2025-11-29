/// Tile layer configuration and management.
///
/// Defines tile sources, URL templates, and layer-specific settings
/// for loading and displaying map tiles.
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

use super::coord::TileCoord;

/// Default tile size in pixels.
pub const DEFAULT_TILE_SIZE: u32 = 256;

/// Default minimum zoom level.
pub const DEFAULT_MIN_ZOOM: u8 = 0;

/// Default maximum zoom level.
pub const DEFAULT_MAX_ZOOM: u8 = 19;

/// Tile layer configuration.
///
/// Specifies the tile source URL template and layer options including
/// zoom constraints, attribution, and retina support.
///
/// # URL Template Placeholders
///
/// - `{x}` - Tile X coordinate
/// - `{y}` - Tile Y coordinate
/// - `{z}` - Zoom level
/// - `{s}` - Subdomain (for load balancing)
/// - `{r}` - Retina modifier ("@2x" for retina, empty otherwise)
///
/// # Examples
///
/// ```
/// use widget_map_core::tiles::TileLayer;
///
/// let layer = TileLayer::new("https://tiles.example.com/{z}/{x}/{y}.png");
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
#[wasm_bindgen]
pub struct TileLayer {
    url_template:    String,
    subdomains:      Vec<String>,
    tile_size:       u32,
    min_zoom:        u8,
    max_zoom:        u8,
    attribution:     Option<String>,
    retina:          bool,
    cross_origin:    Option<String>,
    opacity:         f64,
    error_tile_url:  Option<String>,
    subdomain_index: usize
}

#[wasm_bindgen]
impl TileLayer {
    /// Creates a new tile layer with the given URL template.
    ///
    /// # Arguments
    ///
    /// * `url_template` - URL template with placeholders
    ///
    /// # Examples
    ///
    /// ```
    /// use widget_map_core::tiles::TileLayer;
    ///
    /// let layer = TileLayer::new("https://tiles.example.com/{z}/{x}/{y}.png");
    /// ```
    #[wasm_bindgen(constructor)]
    #[must_use]
    pub fn new(url_template: &str) -> Self {
        Self {
            url_template:    url_template.to_owned(),
            subdomains:      vec!["a".to_owned(), "b".to_owned(), "c".to_owned()],
            tile_size:       DEFAULT_TILE_SIZE,
            min_zoom:        DEFAULT_MIN_ZOOM,
            max_zoom:        DEFAULT_MAX_ZOOM,
            attribution:     None,
            retina:          false,
            cross_origin:    Some("anonymous".to_owned()),
            opacity:         1.0,
            error_tile_url:  None,
            subdomain_index: 0
        }
    }

    /// Returns the URL template.
    #[wasm_bindgen(getter, js_name = urlTemplate)]
    #[must_use]
    pub fn url_template(&self) -> String {
        self.url_template.clone()
    }

    /// Sets the URL template.
    #[wasm_bindgen(setter, js_name = urlTemplate)]
    pub fn set_url_template(&mut self, template: &str) {
        self.url_template = template.to_owned();
    }

    /// Returns the tile size.
    #[wasm_bindgen(getter, js_name = tileSize)]
    #[must_use]
    pub fn tile_size(&self) -> u32 {
        self.tile_size
    }

    /// Sets the tile size.
    #[wasm_bindgen(setter, js_name = tileSize)]
    pub fn set_tile_size(&mut self, size: u32) {
        self.tile_size = size;
    }

    /// Returns the minimum zoom level.
    #[wasm_bindgen(getter, js_name = minZoom)]
    #[must_use]
    pub fn min_zoom(&self) -> u8 {
        self.min_zoom
    }

    /// Sets the minimum zoom level.
    #[wasm_bindgen(setter, js_name = minZoom)]
    pub fn set_min_zoom(&mut self, min: u8) {
        self.min_zoom = min;
    }

    /// Returns the maximum zoom level.
    #[wasm_bindgen(getter, js_name = maxZoom)]
    #[must_use]
    pub fn max_zoom(&self) -> u8 {
        self.max_zoom
    }

    /// Sets the maximum zoom level.
    #[wasm_bindgen(setter, js_name = maxZoom)]
    pub fn set_max_zoom(&mut self, max: u8) {
        self.max_zoom = max;
    }

    /// Returns the attribution string.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn attribution(&self) -> Option<String> {
        self.attribution.clone()
    }

    /// Sets the attribution string.
    #[wasm_bindgen(setter)]
    pub fn set_attribution(&mut self, attribution: Option<String>) {
        self.attribution = attribution;
    }

    /// Returns whether retina tiles are enabled.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn retina(&self) -> bool {
        self.retina
    }

    /// Sets whether to use retina tiles.
    #[wasm_bindgen(setter)]
    pub fn set_retina(&mut self, retina: bool) {
        self.retina = retina;
    }

    /// Returns the layer opacity.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn opacity(&self) -> f64 {
        self.opacity
    }

    /// Sets the layer opacity (0.0 - 1.0).
    #[wasm_bindgen(setter)]
    pub fn set_opacity(&mut self, opacity: f64) {
        self.opacity = opacity.clamp(0.0, 1.0);
    }

    /// Generates the URL for a specific tile.
    ///
    /// # Arguments
    ///
    /// * `coord` - Tile coordinate
    ///
    /// # Returns
    ///
    /// Full URL for the tile image.
    ///
    /// # Examples
    ///
    /// ```
    /// use widget_map_core::tiles::{TileLayer, TileCoord};
    ///
    /// let layer = TileLayer::new("https://tiles.example.com/{z}/{x}/{y}.png");
    /// let url = layer.tile_url(&TileCoord::new(618, 320, 10));
    /// assert_eq!(url, "https://tiles.example.com/10/618/320.png");
    /// ```
    #[wasm_bindgen(js_name = tileUrl)]
    #[must_use]
    pub fn tile_url(&self, coord: &TileCoord) -> String {
        let subdomain = self.next_subdomain();
        let retina = if self.retina { "@2x" } else { "" };

        self.url_template
            .replace("{x}", &coord.x().to_string())
            .replace("{y}", &coord.y().to_string())
            .replace("{z}", &coord.z().to_string())
            .replace("{s}", &subdomain)
            .replace("{r}", retina)
    }

    /// Checks if a tile is within the layer's zoom constraints.
    ///
    /// # Arguments
    ///
    /// * `coord` - Tile coordinate to check
    ///
    /// # Returns
    ///
    /// `true` if the tile zoom is within min/max range.
    #[must_use]
    pub fn is_tile_in_range(&self, coord: &TileCoord) -> bool {
        coord.z() >= self.min_zoom && coord.z() <= self.max_zoom
    }
}

impl TileLayer {
    /// Returns the next subdomain for load balancing.
    fn next_subdomain(&self) -> String {
        if self.subdomains.is_empty() {
            return String::new();
        }
        self.subdomains[self.subdomain_index % self.subdomains.len()].clone()
    }

    /// Sets subdomains for URL template.
    ///
    /// # Arguments
    ///
    /// * `subdomains` - List of subdomain strings
    pub fn set_subdomains(&mut self, subdomains: Vec<String>) {
        self.subdomains = subdomains;
    }

    /// Returns the cross-origin attribute value.
    #[must_use]
    pub fn cross_origin(&self) -> Option<&str> {
        self.cross_origin.as_deref()
    }

    /// Sets the cross-origin attribute.
    pub fn set_cross_origin(&mut self, value: Option<String>) {
        self.cross_origin = value;
    }

    /// Returns the error tile URL.
    #[must_use]
    pub fn error_tile_url(&self) -> Option<&str> {
        self.error_tile_url.as_deref()
    }

    /// Sets the fallback URL for failed tiles.
    pub fn set_error_tile_url(&mut self, url: Option<String>) {
        self.error_tile_url = url;
    }

    /// Advances the subdomain index for round-robin selection.
    pub fn advance_subdomain(&mut self) {
        self.subdomain_index = self.subdomain_index.wrapping_add(1);
    }
}

/// Builder for configuring tile layers.
///
/// Provides a fluent interface for setting layer options.
///
/// # Examples
///
/// ```
/// use widget_map_core::tiles::TileLayerBuilder;
///
/// let layer = TileLayerBuilder::new("https://tiles.example.com/{z}/{x}/{y}.png")
///     .min_zoom(5)
///     .max_zoom(18)
///     .attribution("Map data")
///     .retina(true)
///     .build();
/// ```
#[derive(Debug, Clone)]
pub struct TileLayerBuilder {
    layer: TileLayer
}

impl TileLayerBuilder {
    /// Creates a new builder with the given URL template.
    ///
    /// # Arguments
    ///
    /// * `url_template` - URL template with placeholders
    #[must_use]
    pub fn new(url_template: &str) -> Self {
        Self {
            layer: TileLayer::new(url_template)
        }
    }

    /// Sets the subdomains for load balancing.
    #[must_use]
    pub fn subdomains(mut self, subdomains: Vec<String>) -> Self {
        self.layer.set_subdomains(subdomains);
        self
    }

    /// Sets the tile size.
    #[must_use]
    pub fn tile_size(mut self, size: u32) -> Self {
        self.layer.set_tile_size(size);
        self
    }

    /// Sets the minimum zoom level.
    #[must_use]
    pub fn min_zoom(mut self, min: u8) -> Self {
        self.layer.set_min_zoom(min);
        self
    }

    /// Sets the maximum zoom level.
    #[must_use]
    pub fn max_zoom(mut self, max: u8) -> Self {
        self.layer.set_max_zoom(max);
        self
    }

    /// Sets the attribution string.
    #[must_use]
    pub fn attribution(mut self, attribution: &str) -> Self {
        self.layer.set_attribution(Some(attribution.to_owned()));
        self
    }

    /// Enables or disables retina tiles.
    #[must_use]
    pub fn retina(mut self, retina: bool) -> Self {
        self.layer.set_retina(retina);
        self
    }

    /// Sets the layer opacity.
    #[must_use]
    pub fn opacity(mut self, opacity: f64) -> Self {
        self.layer.set_opacity(opacity);
        self
    }

    /// Sets the cross-origin attribute.
    #[must_use]
    pub fn cross_origin(mut self, value: &str) -> Self {
        self.layer.set_cross_origin(Some(value.to_owned()));
        self
    }

    /// Sets the error tile URL.
    #[must_use]
    pub fn error_tile_url(mut self, url: &str) -> Self {
        self.layer.set_error_tile_url(Some(url.to_owned()));
        self
    }

    /// Builds the configured tile layer.
    #[must_use]
    pub fn build(self) -> TileLayer {
        self.layer
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tile_url_generation() {
        let layer = TileLayer::new("https://tiles.example.com/{z}/{x}/{y}.png");
        let coord = TileCoord::new(618, 320, 10);
        let url = layer.tile_url(&coord);
        assert_eq!(url, "https://tiles.example.com/10/618/320.png");
    }

    #[test]
    fn tile_url_with_subdomain() {
        let layer = TileLayer::new("https://{s}.tiles.example.com/{z}/{x}/{y}.png");
        let coord = TileCoord::new(0, 0, 0);
        let url = layer.tile_url(&coord);
        assert!(url.contains("//a.tiles") || url.contains("//b.tiles") || url.contains("//c.tiles"));
    }

    #[test]
    fn tile_url_with_retina() {
        let mut layer = TileLayer::new("https://tiles.example.com/{z}/{x}/{y}{r}.png");
        layer.set_retina(true);
        let url = layer.tile_url(&TileCoord::new(0, 0, 0));
        assert!(url.contains("@2x"));
    }

    #[test]
    fn zoom_range_check() {
        let mut layer = TileLayer::new("https://tiles.example.com/{z}/{x}/{y}.png");
        layer.set_min_zoom(5);
        layer.set_max_zoom(15);

        assert!(!layer.is_tile_in_range(&TileCoord::new(0, 0, 4)));
        assert!(layer.is_tile_in_range(&TileCoord::new(0, 0, 5)));
        assert!(layer.is_tile_in_range(&TileCoord::new(0, 0, 15)));
        assert!(!layer.is_tile_in_range(&TileCoord::new(0, 0, 16)));
    }

    #[test]
    fn builder_pattern() {
        let layer = TileLayerBuilder::new("https://tiles.example.com/{z}/{x}/{y}.png")
            .min_zoom(5)
            .max_zoom(18)
            .attribution("Test attribution")
            .retina(true)
            .opacity(0.8)
            .build();

        assert_eq!(layer.min_zoom(), 5);
        assert_eq!(layer.max_zoom(), 18);
        assert_eq!(layer.attribution(), Some("Test attribution".to_owned()));
        assert!(layer.retina());
        assert!((layer.opacity() - 0.8).abs() < f64::EPSILON);
    }
}
