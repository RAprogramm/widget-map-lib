/// Individual marker representation.
///
/// Provides the data structure for map markers with geographic position,
/// optional properties, and rendering configuration.
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

use crate::geometry::LatLng;

/// Unique marker identifier.
pub type MarkerId = u64;

/// Marker anchor point relative to icon.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[wasm_bindgen]
pub enum MarkerAnchor {
    /// Anchor at top-left corner.
    TopLeft,
    /// Anchor at top-center.
    Top,
    /// Anchor at top-right corner.
    TopRight,
    /// Anchor at center-left.
    Left,
    /// Anchor at center.
    #[default]
    Center,
    /// Anchor at center-right.
    Right,
    /// Anchor at bottom-left corner.
    BottomLeft,
    /// Anchor at bottom-center.
    Bottom,
    /// Anchor at bottom-right corner.
    BottomRight
}

impl MarkerAnchor {
    /// Calculates the offset multipliers for this anchor.
    ///
    /// # Returns
    ///
    /// Tuple of (x_mult, y_mult) where each is 0.0, 0.5, or 1.0.
    #[must_use]
    pub fn offset_multipliers(&self) -> (f64, f64) {
        match self {
            Self::TopLeft => (0.0, 0.0),
            Self::Top => (0.5, 0.0),
            Self::TopRight => (1.0, 0.0),
            Self::Left => (0.0, 0.5),
            Self::Center => (0.5, 0.5),
            Self::Right => (1.0, 0.5),
            Self::BottomLeft => (0.0, 1.0),
            Self::Bottom => (0.5, 1.0),
            Self::BottomRight => (1.0, 1.0)
        }
    }
}

/// Icon configuration for markers.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[wasm_bindgen]
pub struct MarkerIcon {
    url:    Option<String>,
    width:  f64,
    height: f64,
    anchor: MarkerAnchor
}

#[wasm_bindgen]
impl MarkerIcon {
    /// Creates a new marker icon configuration.
    ///
    /// # Arguments
    ///
    /// * `width` - Icon width in pixels
    /// * `height` - Icon height in pixels
    #[wasm_bindgen(constructor)]
    #[must_use]
    pub fn new(width: f64, height: f64) -> Self {
        Self {
            url: None,
            width,
            height,
            anchor: MarkerAnchor::default()
        }
    }

    /// Creates a default circular marker icon.
    #[wasm_bindgen(js_name = default)]
    #[must_use]
    pub fn default_icon() -> Self {
        Self {
            url:    None,
            width:  24.0,
            height: 24.0,
            anchor: MarkerAnchor::Center
        }
    }

    /// Returns the icon URL.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn url(&self) -> Option<String> {
        self.url.clone()
    }

    /// Sets the icon URL.
    #[wasm_bindgen(setter)]
    pub fn set_url(&mut self, url: Option<String>) {
        self.url = url;
    }

    /// Returns the icon width.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn width(&self) -> f64 {
        self.width
    }

    /// Returns the icon height.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn height(&self) -> f64 {
        self.height
    }

    /// Returns the anchor point.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn anchor(&self) -> MarkerAnchor {
        self.anchor
    }

    /// Sets the anchor point.
    #[wasm_bindgen(setter)]
    pub fn set_anchor(&mut self, anchor: MarkerAnchor) {
        self.anchor = anchor;
    }
}

impl MarkerIcon {
    /// Calculates the screen offset for the anchor point.
    ///
    /// # Returns
    ///
    /// Tuple of (x_offset, y_offset) to subtract from screen position.
    #[must_use]
    pub fn anchor_offset(&self) -> (f64, f64) {
        let (mx, my) = self.anchor.offset_multipliers();
        (self.width * mx, self.height * my)
    }
}

/// Map marker with geographic position and properties.
///
/// Represents a single point of interest on the map with optional
/// custom data and rendering configuration.
///
/// # Examples
///
/// ```
/// use widget_map_core::markers::Marker;
/// use widget_map_core::geometry::LatLng;
///
/// let marker = Marker::new(1, LatLng::new(55.7558, 37.6173));
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
#[wasm_bindgen]
pub struct Marker {
    id:        MarkerId,
    position:  LatLng,
    icon:      MarkerIcon,
    title:     Option<String>,
    visible:   bool,
    draggable: bool,
    opacity:   f64,
    z_index:   i32
}

#[wasm_bindgen]
impl Marker {
    /// Creates a new marker.
    ///
    /// # Arguments
    ///
    /// * `id` - Unique marker identifier
    /// * `position` - Geographic position
    ///
    /// # Examples
    ///
    /// ```
    /// use widget_map_core::markers::Marker;
    /// use widget_map_core::geometry::LatLng;
    ///
    /// let marker = Marker::new(1, LatLng::new(55.7558, 37.6173));
    /// ```
    #[wasm_bindgen(constructor)]
    #[must_use]
    pub fn new(id: MarkerId, position: LatLng) -> Self {
        Self {
            id,
            position,
            icon: MarkerIcon::default_icon(),
            title: None,
            visible: true,
            draggable: false,
            opacity: 1.0,
            z_index: 0
        }
    }

    /// Returns the marker ID.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn id(&self) -> MarkerId {
        self.id
    }

    /// Returns the marker position.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn position(&self) -> LatLng {
        self.position
    }

    /// Sets the marker position.
    #[wasm_bindgen(setter)]
    pub fn set_position(&mut self, position: LatLng) {
        self.position = position;
    }

    /// Returns the marker title.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn title(&self) -> Option<String> {
        self.title.clone()
    }

    /// Sets the marker title.
    #[wasm_bindgen(setter)]
    pub fn set_title(&mut self, title: Option<String>) {
        self.title = title;
    }

    /// Returns whether the marker is visible.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn visible(&self) -> bool {
        self.visible
    }

    /// Sets marker visibility.
    #[wasm_bindgen(setter)]
    pub fn set_visible(&mut self, visible: bool) {
        self.visible = visible;
    }

    /// Returns whether the marker is draggable.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn draggable(&self) -> bool {
        self.draggable
    }

    /// Sets whether the marker is draggable.
    #[wasm_bindgen(setter)]
    pub fn set_draggable(&mut self, draggable: bool) {
        self.draggable = draggable;
    }

    /// Returns the marker opacity.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn opacity(&self) -> f64 {
        self.opacity
    }

    /// Sets the marker opacity (0.0 - 1.0).
    #[wasm_bindgen(setter)]
    pub fn set_opacity(&mut self, opacity: f64) {
        self.opacity = opacity.clamp(0.0, 1.0);
    }

    /// Returns the z-index for rendering order.
    #[wasm_bindgen(getter, js_name = zIndex)]
    #[must_use]
    pub fn z_index(&self) -> i32 {
        self.z_index
    }

    /// Sets the z-index for rendering order.
    #[wasm_bindgen(setter, js_name = zIndex)]
    pub fn set_z_index(&mut self, z_index: i32) {
        self.z_index = z_index;
    }

    /// Returns the marker icon configuration.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn icon(&self) -> MarkerIcon {
        self.icon.clone()
    }

    /// Sets the marker icon configuration.
    #[wasm_bindgen(setter)]
    pub fn set_icon(&mut self, icon: MarkerIcon) {
        self.icon = icon;
    }

    /// Returns latitude of the marker position.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn lat(&self) -> f64 {
        self.position.lat()
    }

    /// Returns longitude of the marker position.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn lng(&self) -> f64 {
        self.position.lng()
    }
}

impl Marker {
    /// Checks if a screen point is within the marker bounds.
    ///
    /// # Arguments
    ///
    /// * `screen_x` - Screen X coordinate of the marker
    /// * `screen_y` - Screen Y coordinate of the marker
    /// * `point_x` - Test point X coordinate
    /// * `point_y` - Test point Y coordinate
    ///
    /// # Returns
    ///
    /// `true` if the point is within the marker icon bounds.
    #[must_use]
    pub fn hit_test(&self, screen_x: f64, screen_y: f64, point_x: f64, point_y: f64) -> bool {
        let (offset_x, offset_y) = self.icon.anchor_offset();
        let left = screen_x - offset_x;
        let top = screen_y - offset_y;
        let right = left + self.icon.width();
        let bottom = top + self.icon.height();

        point_x >= left && point_x <= right && point_y >= top && point_y <= bottom
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marker_creation() {
        let marker = Marker::new(1, LatLng::new(55.0, 37.0));
        assert_eq!(marker.id(), 1);
        assert!((marker.lat() - 55.0).abs() < f64::EPSILON);
        assert!((marker.lng() - 37.0).abs() < f64::EPSILON);
        assert!(marker.visible());
    }

    #[test]
    fn marker_properties() {
        let mut marker = Marker::new(1, LatLng::new(55.0, 37.0));
        marker.set_title(Some("Test".to_owned()));
        marker.set_opacity(0.5);
        marker.set_draggable(true);

        assert_eq!(marker.title(), Some("Test".to_owned()));
        assert!((marker.opacity() - 0.5).abs() < f64::EPSILON);
        assert!(marker.draggable());
    }

    #[test]
    fn anchor_offsets() {
        let icon = MarkerIcon::new(100.0, 100.0);
        let (ox, oy) = icon.anchor_offset();
        assert!((ox - 50.0).abs() < f64::EPSILON);
        assert!((oy - 50.0).abs() < f64::EPSILON);
    }

    #[test]
    fn hit_test() {
        let marker = Marker::new(1, LatLng::new(55.0, 37.0));

        assert!(marker.hit_test(100.0, 100.0, 100.0, 100.0));
        assert!(!marker.hit_test(100.0, 100.0, 200.0, 200.0));
    }
}
