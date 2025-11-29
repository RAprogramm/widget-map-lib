/// Marker collection management.
///
/// Provides efficient storage, retrieval, and spatial queries
/// for collections of map markers.
use std::collections::HashMap;

use wasm_bindgen::prelude::*;

use super::marker::{Marker, MarkerId};
use crate::geometry::{LatLng, LatLngBounds, Point};
use crate::viewport::Transform;

/// Collection of map markers with spatial indexing.
///
/// Manages a set of markers with efficient lookups by ID and
/// spatial queries for visible markers.
///
/// # Examples
///
/// ```
/// use widget_map_core::markers::MarkerCollection;
///
/// let mut collection = MarkerCollection::new();
/// ```
#[wasm_bindgen]
pub struct MarkerCollection {
    markers:     HashMap<MarkerId, Marker>,
    next_id:     MarkerId,
    bounds_cache: Option<LatLngBounds>
}

#[wasm_bindgen]
impl MarkerCollection {
    /// Creates a new empty marker collection.
    #[wasm_bindgen(constructor)]
    #[must_use]
    pub fn new() -> Self {
        Self {
            markers:      HashMap::new(),
            next_id:      1,
            bounds_cache: None
        }
    }

    /// Returns the number of markers in the collection.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn len(&self) -> usize {
        self.markers.len()
    }

    /// Returns whether the collection is empty.
    #[wasm_bindgen(js_name = isEmpty)]
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.markers.is_empty()
    }

    /// Adds a marker at the specified position.
    ///
    /// # Arguments
    ///
    /// * `position` - Geographic position for the marker
    ///
    /// # Returns
    ///
    /// The ID of the newly created marker.
    #[wasm_bindgen(js_name = addAt)]
    pub fn add_at(&mut self, position: LatLng) -> MarkerId {
        let id = self.next_id;
        self.next_id += 1;
        self.markers.insert(id, Marker::new(id, position));
        self.bounds_cache = None;
        id
    }

    /// Checks if a marker with the given ID exists.
    #[wasm_bindgen(js_name = contains)]
    #[must_use]
    pub fn contains(&self, id: MarkerId) -> bool {
        self.markers.contains_key(&id)
    }

    /// Removes a marker by ID.
    ///
    /// # Arguments
    ///
    /// * `id` - Marker ID to remove
    ///
    /// # Returns
    ///
    /// `true` if the marker was removed.
    pub fn remove(&mut self, id: MarkerId) -> bool {
        let removed = self.markers.remove(&id).is_some();
        if removed {
            self.bounds_cache = None;
        }
        removed
    }

    /// Removes all markers.
    pub fn clear(&mut self) {
        self.markers.clear();
        self.bounds_cache = None;
    }

    /// Updates the position of a marker.
    ///
    /// # Arguments
    ///
    /// * `id` - Marker ID
    /// * `position` - New geographic position
    ///
    /// # Returns
    ///
    /// `true` if the marker was found and updated.
    #[wasm_bindgen(js_name = setPosition)]
    pub fn set_position(&mut self, id: MarkerId, position: LatLng) -> bool {
        if let Some(marker) = self.markers.get_mut(&id) {
            marker.set_position(position);
            self.bounds_cache = None;
            true
        } else {
            false
        }
    }

    /// Sets the visibility of a marker.
    ///
    /// # Arguments
    ///
    /// * `id` - Marker ID
    /// * `visible` - New visibility state
    #[wasm_bindgen(js_name = setVisible)]
    pub fn set_visible(&mut self, id: MarkerId, visible: bool) -> bool {
        if let Some(marker) = self.markers.get_mut(&id) {
            marker.set_visible(visible);
            true
        } else {
            false
        }
    }

    /// Returns the geographic bounds containing all markers.
    ///
    /// # Returns
    ///
    /// Bounding box, or `None` if the collection is empty.
    #[wasm_bindgen(js_name = getBounds)]
    #[must_use]
    pub fn bounds(&mut self) -> Option<LatLngBounds> {
        if self.markers.is_empty() {
            return None;
        }

        if let Some(cached) = self.bounds_cache {
            return Some(cached);
        }

        let mut min_lat = f64::MAX;
        let mut max_lat = f64::MIN;
        let mut min_lng = f64::MAX;
        let mut max_lng = f64::MIN;

        for marker in self.markers.values() {
            let pos = marker.position();
            min_lat = min_lat.min(pos.lat());
            max_lat = max_lat.max(pos.lat());
            min_lng = min_lng.min(pos.lng());
            max_lng = max_lng.max(pos.lng());
        }

        let bounds = LatLngBounds::from_coordinates(min_lat, min_lng, max_lat, max_lng);
        self.bounds_cache = Some(bounds);
        Some(bounds)
    }
}

impl MarkerCollection {
    /// Adds a marker to the collection.
    ///
    /// # Arguments
    ///
    /// * `marker` - Marker to add
    ///
    /// # Returns
    ///
    /// The ID of the added marker.
    pub fn add(&mut self, marker: Marker) -> MarkerId {
        let id = marker.id();
        self.markers.insert(id, marker);
        self.bounds_cache = None;
        if id >= self.next_id {
            self.next_id = id + 1;
        }
        id
    }

    /// Gets a reference to a marker by ID.
    #[must_use]
    pub fn get(&self, id: MarkerId) -> Option<&Marker> {
        self.markers.get(&id)
    }

    /// Gets a mutable reference to a marker by ID.
    pub fn get_mut(&mut self, id: MarkerId) -> Option<&mut Marker> {
        self.markers.get_mut(&id)
    }

    /// Returns an iterator over all markers.
    pub fn iter(&self) -> impl Iterator<Item = &Marker> {
        self.markers.values()
    }

    /// Returns markers within the given geographic bounds.
    ///
    /// # Arguments
    ///
    /// * `bounds` - Geographic bounds to query
    ///
    /// # Returns
    ///
    /// Vector of markers within the bounds.
    pub fn in_bounds(&self, bounds: &LatLngBounds) -> Vec<&Marker> {
        self.markers.values().filter(|m| m.visible() && bounds.contains(&m.position())).collect()
    }

    /// Returns visible markers sorted by z-index.
    ///
    /// # Returns
    ///
    /// Vector of visible markers sorted for rendering.
    pub fn visible_sorted(&self) -> Vec<&Marker> {
        let mut markers: Vec<_> = self.markers.values().filter(|m| m.visible()).collect();
        markers.sort_by_key(|m| m.z_index());
        markers
    }

    /// Finds a marker at the given screen position.
    ///
    /// # Arguments
    ///
    /// * `transform` - Current viewport transform
    /// * `screen_pos` - Screen position to test
    ///
    /// # Returns
    ///
    /// ID of the topmost marker at the position, if any.
    pub fn find_at_screen_pos(&self, transform: &Transform, screen_pos: &Point) -> Option<MarkerId> {
        let bounds = transform.bounds();
        let mut candidates: Vec<_> = self
            .markers
            .values()
            .filter(|m| m.visible() && bounds.contains(&m.position()))
            .collect();

        candidates.sort_by_key(|m| std::cmp::Reverse(m.z_index()));

        for marker in candidates {
            let marker_screen = transform.latlng_to_screen(&marker.position());
            if marker.hit_test(marker_screen.x(), marker_screen.y(), screen_pos.x(), screen_pos.y())
            {
                return Some(marker.id());
            }
        }

        None
    }

    /// Returns all marker IDs.
    pub fn ids(&self) -> Vec<MarkerId> {
        self.markers.keys().copied().collect()
    }

    /// Returns visible markers in the given viewport bounds.
    ///
    /// # Arguments
    ///
    /// * `bounds` - Viewport pixel bounds
    /// * `transform` - Current viewport transform
    ///
    /// # Returns
    ///
    /// Vector of (marker_id, screen_position) for visible markers.
    pub fn visible_in_viewport(
        &self,
        transform: &Transform
    ) -> Vec<(MarkerId, Point)> {
        let geo_bounds = transform.bounds();

        self.markers
            .values()
            .filter(|m| m.visible() && geo_bounds.contains(&m.position()))
            .map(|m| (m.id(), transform.latlng_to_screen(&m.position())))
            .collect()
    }
}

impl Default for MarkerCollection {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_and_remove() {
        let mut collection = MarkerCollection::new();

        let id1 = collection.add_at(LatLng::new(55.0, 37.0));
        let id2 = collection.add_at(LatLng::new(56.0, 38.0));

        assert_eq!(collection.len(), 2);
        assert!(collection.contains(id1));
        assert!(collection.contains(id2));

        assert!(collection.remove(id1));
        assert_eq!(collection.len(), 1);
        assert!(!collection.contains(id1));
    }

    #[test]
    fn bounds_calculation() {
        let mut collection = MarkerCollection::new();

        collection.add_at(LatLng::new(55.0, 37.0));
        collection.add_at(LatLng::new(56.0, 38.0));

        let bounds = collection.bounds();
        assert!(bounds.is_some());

        let bounds = bounds.unwrap();
        assert!((bounds.sw().lat() - 55.0).abs() < f64::EPSILON);
        assert!((bounds.ne().lat() - 56.0).abs() < f64::EPSILON);
    }

    #[test]
    fn in_bounds_query() {
        let mut collection = MarkerCollection::new();

        collection.add_at(LatLng::new(55.0, 37.0));
        collection.add_at(LatLng::new(56.0, 38.0));
        collection.add_at(LatLng::new(60.0, 40.0));

        let query_bounds = LatLngBounds::from_coordinates(54.0, 36.0, 57.0, 39.0);
        let in_bounds = collection.in_bounds(&query_bounds);

        assert_eq!(in_bounds.len(), 2);
    }

    #[test]
    fn empty_collection() {
        let mut collection = MarkerCollection::new();
        assert!(collection.is_empty());
        assert!(collection.bounds().is_none());
    }

    #[test]
    fn update_position() {
        let mut collection = MarkerCollection::new();
        let id = collection.add_at(LatLng::new(55.0, 37.0));

        assert!(collection.set_position(id, LatLng::new(60.0, 40.0)));

        let marker = collection.get(id);
        assert!(marker.is_some());
        assert!((marker.unwrap().lat() - 60.0).abs() < f64::EPSILON);
    }
}
