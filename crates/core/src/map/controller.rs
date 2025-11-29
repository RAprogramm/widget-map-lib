/// Map controller for coordinating components.
///
/// Main entry point for map interactions, coordinating viewport,
/// markers, tiles, and event handling.
use wasm_bindgen::prelude::*;

use super::config::MapConfig;
use super::state::{InteractionMode, MapState};
use crate::cluster::{ClusterPoint, Clusterer};
use crate::events::{EventHandler, MapEvent, MapEventType};
use crate::geometry::{LatLng, LatLngBounds, Point};
use crate::markers::{MarkerCollection, MarkerId};
use crate::tiles::{TileLayer, TileLoader, TileRange};
use crate::viewport::{Animation, Easing, Transform};

/// Main map controller.
///
/// Coordinates all map components and provides the public API
/// for map interactions.
///
/// # Examples
///
/// ```
/// use widget_map_core::map::{MapController, MapConfig};
/// use widget_map_core::geometry::LatLng;
///
/// let config = MapConfig::new()
///     .with_center(LatLng::new(55.7558, 37.6173))
///     .with_zoom(10.0);
///
/// let mut controller = MapController::new(config, 800.0, 600.0);
/// ```
#[wasm_bindgen]
pub struct MapController {
    config:     MapConfig,
    transform:  Transform,
    state:      MapState,
    markers:    MarkerCollection,
    clusterer:  Option<Clusterer>,
    tile_layer:  Option<TileLayer>,
    tile_loader: TileLoader,
    events:      EventHandler
}

#[wasm_bindgen]
impl MapController {
    /// Creates a new map controller.
    ///
    /// # Arguments
    ///
    /// * `config` - Map configuration
    /// * `width` - Container width in pixels
    /// * `height` - Container height in pixels
    #[wasm_bindgen(constructor)]
    #[must_use]
    pub fn new(config: MapConfig, width: f64, height: f64) -> Self {
        let mut transform = Transform::new(width, height);
        transform.set_center(config.center());
        transform.set_zoom(config.zoom());
        transform.set_min_zoom(config.min_zoom());
        transform.set_max_zoom(config.max_zoom());

        let tile_layer = config.create_tile_layer();

        let clusterer = if config.cluster_enabled() {
            Some(Clusterer::new(config.create_cluster_options()))
        } else {
            None
        };

        Self {
            config,
            transform,
            state: MapState::new(),
            markers: MarkerCollection::new(),
            clusterer,
            tile_layer,
            tile_loader: TileLoader::new(),
            events:      EventHandler::new()
        }
    }

    /// Returns the current center position.
    #[wasm_bindgen(js_name = getCenter)]
    #[must_use]
    pub fn center(&self) -> LatLng {
        self.transform.center()
    }

    /// Sets the map center position.
    #[wasm_bindgen(js_name = setCenter)]
    pub fn set_center(&mut self, center: LatLng) {
        self.transform.set_center(center);
        self.state.request_render();
        self.emit_move_event();
    }

    /// Returns the current zoom level.
    #[wasm_bindgen(js_name = getZoom)]
    #[must_use]
    pub fn zoom(&self) -> f64 {
        self.transform.zoom()
    }

    /// Sets the zoom level.
    #[wasm_bindgen(js_name = setZoom)]
    pub fn set_zoom(&mut self, zoom: f64) {
        self.transform.set_zoom(zoom);
        self.state.request_render();
        self.emit_zoom_event();
    }

    /// Sets both center and zoom.
    #[wasm_bindgen(js_name = setView)]
    pub fn set_view(&mut self, center: LatLng, zoom: f64) {
        self.transform.set_center(center);
        self.transform.set_zoom(zoom);
        self.state.request_render();
        self.emit_move_event();
        self.emit_zoom_event();
    }

    /// Returns the visible geographic bounds.
    #[wasm_bindgen(js_name = getBounds)]
    #[must_use]
    pub fn bounds(&self) -> LatLngBounds {
        self.transform.bounds()
    }

    /// Fits the view to contain the given bounds.
    #[wasm_bindgen(js_name = fitBounds)]
    pub fn fit_bounds(&mut self, bounds: &LatLngBounds, padding: Option<f64>) {
        self.transform.fit_bounds(bounds, padding);
        self.state.request_render();
        self.emit_move_event();
        self.emit_zoom_event();
    }

    /// Pans to a new center position.
    #[wasm_bindgen(js_name = panTo)]
    pub fn pan_to(&mut self, center: LatLng) {
        self.set_center(center);
    }

    /// Zooms in by one level.
    #[wasm_bindgen(js_name = zoomIn)]
    pub fn zoom_in(&mut self) {
        self.set_zoom(self.transform.zoom() + 1.0);
    }

    /// Zooms out by one level.
    #[wasm_bindgen(js_name = zoomOut)]
    pub fn zoom_out(&mut self) {
        self.set_zoom(self.transform.zoom() - 1.0);
    }

    /// Animates to a new view.
    #[wasm_bindgen(js_name = flyTo)]
    pub fn fly_to(&mut self, center: LatLng, zoom: f64, duration: Option<f64>, timestamp: f64) {
        let duration = duration.unwrap_or(1500.0);

        let animation = Animation::new(
            self.transform.center(),
            self.transform.zoom(),
            center,
            zoom,
            duration,
            Easing::CubicInOut
        );

        self.state.start_animation(animation, timestamp);
    }

    /// Resizes the map container.
    pub fn resize(&mut self, width: f64, height: f64) {
        self.transform.resize(width, height);
        self.state.request_render();
        self.events.emit(&MapEvent::new(MapEventType::Resize));
    }

    /// Adds a marker at the given position.
    ///
    /// # Returns
    ///
    /// The marker ID.
    #[wasm_bindgen(js_name = addMarker)]
    pub fn add_marker(&mut self, position: LatLng) -> MarkerId {
        let id = self.markers.add_at(position);
        self.update_clusters();
        self.state.request_render();
        id
    }

    /// Removes a marker by ID.
    #[wasm_bindgen(js_name = removeMarker)]
    pub fn remove_marker(&mut self, id: MarkerId) -> bool {
        let removed = self.markers.remove(id);
        if removed {
            self.update_clusters();
            self.state.request_render();
        }
        removed
    }

    /// Clears all markers.
    #[wasm_bindgen(js_name = clearMarkers)]
    pub fn clear_markers(&mut self) {
        self.markers.clear();
        self.update_clusters();
        self.state.request_render();
    }

    /// Returns the number of markers.
    #[wasm_bindgen(js_name = markerCount)]
    #[must_use]
    pub fn marker_count(&self) -> usize {
        self.markers.len()
    }

    /// Registers an event callback.
    #[wasm_bindgen(js_name = on)]
    pub fn on(&mut self, event_type: MapEventType, callback: js_sys::Function) -> u32 {
        self.events.on(event_type, callback)
    }

    /// Removes an event callback.
    #[wasm_bindgen(js_name = off)]
    pub fn off(&mut self, event_type: MapEventType, callback_id: u32) -> bool {
        self.events.off(event_type, callback_id)
    }

    /// Handles pointer down event.
    #[wasm_bindgen(js_name = onPointerDown)]
    pub fn on_pointer_down(&mut self, x: f64, y: f64, timestamp: f64) {
        if !self.config.dragging() {
            return;
        }

        self.state.stop_all();
        self.state.start_drag(Point::new(x, y), timestamp);
        self.events.emit(&MapEvent::new(MapEventType::DragStart));
    }

    /// Handles pointer move event.
    #[wasm_bindgen(js_name = onPointerMove)]
    pub fn on_pointer_move(&mut self, x: f64, y: f64, timestamp: f64) {
        let pos = Point::new(x, y);

        if self.state.mode == InteractionMode::Dragging {
            if let Some(ref drag) = self.state.drag {
                let offset = pos.subtract(&drag.last_pos);
                self.transform.pan_by(-offset.x(), -offset.y());
            }
            self.state.update_drag(pos, timestamp);
            self.events.emit(&MapEvent::new(MapEventType::Drag));
            self.emit_move_event();
        } else {
            let latlng = self.transform.screen_to_latlng(&pos);
            let event = MapEvent::new(MapEventType::MouseMove)
                .with_latlng(latlng)
                .with_screen_point(pos);
            self.events.emit(&event);
        }
    }

    /// Handles pointer up event.
    #[wasm_bindgen(js_name = onPointerUp)]
    pub fn on_pointer_up(&mut self, timestamp: f64) {
        if self.state.mode == InteractionMode::Dragging {
            self.state.end_drag(
                timestamp,
                self.config.inertia(),
                self.config.inertia_deceleration(),
                self.config.inertia_max_speed()
            );
            self.events.emit(&MapEvent::new(MapEventType::DragEnd));
            self.emit_move_event();
        }
    }

    /// Handles wheel event.
    #[wasm_bindgen(js_name = onWheel)]
    pub fn on_wheel(&mut self, delta_y: f64, x: f64, y: f64, _timestamp: f64) {
        if !self.config.scroll_wheel_zoom() {
            return;
        }

        let zoom_delta = -delta_y / 100.0;
        let anchor = Point::new(x, y);

        self.transform.zoom_around(zoom_delta, &anchor);
        self.state.request_render();
        self.emit_zoom_event();
        self.emit_move_event();
    }

    /// Handles click event.
    #[wasm_bindgen(js_name = onClick)]
    pub fn on_click(&mut self, x: f64, y: f64) {
        let pos = Point::new(x, y);
        let latlng = self.transform.screen_to_latlng(&pos);

        if let Some(marker_id) = self.markers.find_at_screen_pos(&self.transform, &pos) {
            let event = MapEvent::new(MapEventType::MarkerClick)
                .with_marker_id(marker_id)
                .with_latlng(latlng)
                .with_screen_point(pos);
            self.events.emit(&event);
        } else {
            let event =
                MapEvent::new(MapEventType::Click).with_latlng(latlng).with_screen_point(pos);
            self.events.emit(&event);
        }
    }

    /// Handles double-click event.
    #[wasm_bindgen(js_name = onDblClick)]
    pub fn on_dbl_click(&mut self, x: f64, y: f64, timestamp: f64) {
        if !self.config.double_click_zoom() {
            return;
        }

        let pos = Point::new(x, y);
        let target = self.transform.screen_to_latlng(&pos);

        self.fly_to(target, self.transform.zoom() + 1.0, Some(300.0), timestamp);
    }

    /// Updates animation/inertia state.
    ///
    /// Call this on every animation frame.
    ///
    /// # Returns
    ///
    /// `true` if the map needs to be redrawn.
    pub fn update(&mut self, timestamp: f64) -> bool {
        if let Some((center, zoom)) = self.state.update_animation(timestamp) {
            self.transform.set_center(center);
            self.transform.set_zoom(zoom);
            self.emit_move_event();
            self.emit_zoom_event();
        }

        if let Some(offset) = self.state.update_inertia(timestamp) {
            self.transform.pan_by(-offset.x(), -offset.y());
            self.emit_move_event();
        }

        self.state.needs_render
    }

    /// Returns the tiles that need to be rendered.
    #[wasm_bindgen(js_name = getVisibleTiles)]
    pub fn visible_tiles(&self) -> Vec<JsValue> {
        let bounds = self.transform.bounds();
        let zoom = self.transform.tile_zoom();

        let (min_x, min_y, max_x, max_y) =
            crate::geometry::projection::bounds_to_tile_range(&bounds.sw(), &bounds.ne(), zoom);

        let range = TileRange::new(min_x, max_x, min_y, max_y, zoom);

        range
            .iter()
            .map(|coord| {
                let obj = js_sys::Object::new();
                let _ = js_sys::Reflect::set(&obj, &"x".into(), &coord.x().into());
                let _ = js_sys::Reflect::set(&obj, &"y".into(), &coord.y().into());
                let _ = js_sys::Reflect::set(&obj, &"z".into(), &coord.z().into());
                obj.into()
            })
            .collect()
    }

    /// Converts screen coordinates to geographic.
    #[wasm_bindgen(js_name = screenToLatLng)]
    #[must_use]
    pub fn screen_to_latlng(&self, x: f64, y: f64) -> LatLng {
        self.transform.screen_to_latlng(&Point::new(x, y))
    }

    /// Converts geographic coordinates to screen.
    #[wasm_bindgen(js_name = latLngToScreen)]
    #[must_use]
    pub fn latlng_to_screen(&self, latlng: &LatLng) -> Point {
        self.transform.latlng_to_screen(latlng)
    }

    /// Returns whether the map needs rendering.
    #[wasm_bindgen(js_name = needsRender)]
    #[must_use]
    pub fn needs_render(&self) -> bool {
        self.state.needs_render
    }

    /// Marks rendering as complete.
    #[wasm_bindgen(js_name = didRender)]
    pub fn did_render(&mut self, timestamp: f64) {
        self.state.did_render(timestamp);
    }

    /// Returns the tile URL template.
    #[wasm_bindgen(js_name = getTileUrl)]
    #[must_use]
    pub fn tile_url(&self) -> Option<String> {
        self.tile_layer.as_ref().map(|l| l.url_template())
    }

    /// Sets the tile URL template.
    #[wasm_bindgen(js_name = setTileUrl)]
    pub fn set_tile_url(&mut self, url: &str) {
        if let Some(ref mut layer) = self.tile_layer {
            layer.set_url_template(url);
        } else {
            self.tile_layer = Some(TileLayer::new(url));
        }
        self.tile_loader.clear_cache();
        self.state.request_render();
    }

    /// Returns the container width.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn width(&self) -> f64 {
        self.transform.width()
    }

    /// Returns the container height.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn height(&self) -> f64 {
        self.transform.height()
    }
}

impl MapController {
    /// Updates the cluster index.
    fn update_clusters(&mut self) {
        if let Some(ref mut clusterer) = self.clusterer {
            let positions: Vec<_> = self.markers.iter().map(|m| m.position()).collect();
            clusterer.load(&positions);
        }
    }

    /// Emits a move event.
    fn emit_move_event(&self) {
        let event = MapEvent::new(MapEventType::Move)
            .with_latlng(self.transform.center())
            .with_zoom(self.transform.zoom());
        self.events.emit(&event);
    }

    /// Emits a zoom event.
    fn emit_zoom_event(&self) {
        let event = MapEvent::new(MapEventType::Zoom).with_zoom(self.transform.zoom());
        self.events.emit(&event);
    }

    /// Returns clusters for the current view.
    pub fn get_clusters(&self) -> Vec<ClusterPoint> {
        if let Some(ref clusterer) = self.clusterer {
            let bounds = self.transform.bounds();
            clusterer.get_clusters(
                bounds.sw().lng(),
                bounds.sw().lat(),
                bounds.ne().lng(),
                bounds.ne().lat(),
                self.transform.tile_zoom()
            )
        } else {
            vec![]
        }
    }

    /// Returns a reference to the transform.
    #[must_use]
    pub fn transform(&self) -> &Transform {
        &self.transform
    }

    /// Returns a reference to the marker collection.
    #[must_use]
    pub fn markers(&self) -> &MarkerCollection {
        &self.markers
    }

    /// Returns a mutable reference to the marker collection.
    pub fn markers_mut(&mut self) -> &mut MarkerCollection {
        &mut self.markers
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_controller() {
        let config = MapConfig::new().with_center(LatLng::new(55.0, 37.0)).with_zoom(10.0);

        let controller = MapController::new(config, 800.0, 600.0);

        assert!((controller.center().lat() - 55.0).abs() < f64::EPSILON);
        assert!((controller.zoom() - 10.0).abs() < f64::EPSILON);
    }

    #[test]
    fn set_view() {
        let config = MapConfig::new();
        let mut controller = MapController::new(config, 800.0, 600.0);

        controller.set_view(LatLng::new(60.0, 30.0), 12.0);

        assert!((controller.center().lat() - 60.0).abs() < f64::EPSILON);
        assert!((controller.zoom() - 12.0).abs() < f64::EPSILON);
    }

    #[test]
    fn add_remove_markers() {
        let config = MapConfig::new();
        let mut controller = MapController::new(config, 800.0, 600.0);

        let id1 = controller.add_marker(LatLng::new(55.0, 37.0));
        let _id2 = controller.add_marker(LatLng::new(56.0, 38.0));

        assert_eq!(controller.marker_count(), 2);

        controller.remove_marker(id1);
        assert_eq!(controller.marker_count(), 1);

        controller.clear_markers();
        assert_eq!(controller.marker_count(), 0);
    }

    #[test]
    fn zoom_in_out() {
        let config = MapConfig::new().with_zoom(10.0);
        let mut controller = MapController::new(config, 800.0, 600.0);

        controller.zoom_in();
        assert!((controller.zoom() - 11.0).abs() < f64::EPSILON);

        controller.zoom_out();
        assert!((controller.zoom() - 10.0).abs() < f64::EPSILON);
    }

    #[test]
    fn coordinate_conversion() {
        let config = MapConfig::new().with_center(LatLng::new(0.0, 0.0)).with_zoom(0.0);
        let controller = MapController::new(config, 800.0, 600.0);

        let latlng = controller.screen_to_latlng(400.0, 300.0);
        assert!(latlng.lat().abs() < 1.0);
        assert!(latlng.lng().abs() < 1.0);
    }
}
