/// Event handler and callback management.
///
/// Manages map event subscriptions and dispatches events to
/// registered callbacks.
use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

use crate::geometry::{LatLng, Point};
use crate::markers::MarkerId;

/// Map event types.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[wasm_bindgen]
pub enum MapEventType {
    /// Map was clicked.
    Click,
    /// Map was double-clicked.
    DblClick,
    /// Map was right-clicked.
    ContextMenu,
    /// Mouse moved over the map.
    MouseMove,
    /// Mouse entered the map.
    MouseEnter,
    /// Mouse left the map.
    MouseLeave,
    /// Map started panning.
    MoveStart,
    /// Map is being panned.
    Move,
    /// Map finished panning.
    MoveEnd,
    /// Zoom level is changing.
    Zoom,
    /// Zoom started changing.
    ZoomStart,
    /// Zoom finished changing.
    ZoomEnd,
    /// Map is being dragged.
    Drag,
    /// Drag started.
    DragStart,
    /// Drag ended.
    DragEnd,
    /// Marker was clicked.
    MarkerClick,
    /// Marker was hovered.
    MarkerMouseEnter,
    /// Mouse left marker.
    MarkerMouseLeave,
    /// Marker was dragged.
    MarkerDrag,
    /// Tile started loading.
    TileLoadStart,
    /// Tile finished loading.
    TileLoad,
    /// Tile failed to load.
    TileError,
    /// Map container was resized.
    Resize
}

/// Event payload for map events.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[wasm_bindgen]
pub struct MapEvent {
    event_type:    MapEventType,
    latlng:        Option<LatLng>,
    screen_point:  Option<Point>,
    marker_id:     Option<MarkerId>,
    zoom:          Option<f64>,
    original_event: bool
}

#[wasm_bindgen]
impl MapEvent {
    /// Creates a new map event.
    #[wasm_bindgen(constructor)]
    #[must_use]
    pub fn new(event_type: MapEventType) -> Self {
        Self {
            event_type,
            latlng: None,
            screen_point: None,
            marker_id: None,
            zoom: None,
            original_event: false
        }
    }

    /// Returns the event type.
    #[wasm_bindgen(getter, js_name = type)]
    #[must_use]
    pub fn event_type(&self) -> MapEventType {
        self.event_type
    }

    /// Returns the geographic coordinates of the event.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn latlng(&self) -> Option<LatLng> {
        self.latlng
    }

    /// Returns the screen coordinates of the event.
    #[wasm_bindgen(getter, js_name = screenPoint)]
    #[must_use]
    pub fn screen_point(&self) -> Option<Point> {
        self.screen_point
    }

    /// Returns the marker ID if the event relates to a marker.
    #[wasm_bindgen(getter, js_name = markerId)]
    #[must_use]
    pub fn marker_id(&self) -> Option<MarkerId> {
        self.marker_id
    }

    /// Returns the zoom level if applicable.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn zoom(&self) -> Option<f64> {
        self.zoom
    }
}

impl MapEvent {
    /// Sets the geographic coordinates.
    #[must_use]
    pub fn with_latlng(mut self, latlng: LatLng) -> Self {
        self.latlng = Some(latlng);
        self
    }

    /// Sets the screen coordinates.
    #[must_use]
    pub fn with_screen_point(mut self, point: Point) -> Self {
        self.screen_point = Some(point);
        self
    }

    /// Sets the marker ID.
    #[must_use]
    pub fn with_marker_id(mut self, id: MarkerId) -> Self {
        self.marker_id = Some(id);
        self
    }

    /// Sets the zoom level.
    #[must_use]
    pub fn with_zoom(mut self, zoom: f64) -> Self {
        self.zoom = Some(zoom);
        self
    }

    /// Marks this as having an original browser event.
    #[must_use]
    pub fn with_original_event(mut self) -> Self {
        self.original_event = true;
        self
    }
}

/// Callback ID for event listeners.
pub type CallbackId = u32;

/// Internal callback storage.
struct CallbackEntry {
    id:       CallbackId,
    callback: js_sys::Function
}

/// Event handler for managing callbacks.
///
/// Stores and dispatches callbacks for various map events.
///
/// # Examples
///
/// ```
/// use widget_map_core::events::EventHandler;
///
/// let handler = EventHandler::new();
/// ```
#[wasm_bindgen]
pub struct EventHandler {
    callbacks:  HashMap<MapEventType, Vec<CallbackEntry>>,
    next_id:    CallbackId,
    is_enabled: bool
}

#[wasm_bindgen]
impl EventHandler {
    /// Creates a new event handler.
    #[wasm_bindgen(constructor)]
    #[must_use]
    pub fn new() -> Self {
        Self {
            callbacks:  HashMap::new(),
            next_id:    1,
            is_enabled: true
        }
    }

    /// Registers an event callback.
    ///
    /// # Arguments
    ///
    /// * `event_type` - Type of event to listen for
    /// * `callback` - JavaScript function to call
    ///
    /// # Returns
    ///
    /// Callback ID for later removal.
    #[wasm_bindgen(js_name = on)]
    pub fn on(&mut self, event_type: MapEventType, callback: js_sys::Function) -> CallbackId {
        let id = self.next_id;
        self.next_id += 1;

        let entry = CallbackEntry { id, callback };
        self.callbacks.entry(event_type).or_default().push(entry);

        id
    }

    /// Removes an event callback by ID.
    ///
    /// # Arguments
    ///
    /// * `event_type` - Type of event
    /// * `callback_id` - ID returned from `on()`
    ///
    /// # Returns
    ///
    /// `true` if the callback was found and removed.
    #[wasm_bindgen(js_name = off)]
    pub fn off(&mut self, event_type: MapEventType, callback_id: CallbackId) -> bool {
        if let Some(callbacks) = self.callbacks.get_mut(&event_type) {
            let initial_len = callbacks.len();
            callbacks.retain(|entry| entry.id != callback_id);
            return callbacks.len() < initial_len;
        }
        false
    }

    /// Removes all callbacks for an event type.
    ///
    /// # Arguments
    ///
    /// * `event_type` - Type of event
    #[wasm_bindgen(js_name = offAll)]
    pub fn off_all(&mut self, event_type: MapEventType) {
        self.callbacks.remove(&event_type);
    }

    /// Checks if any callbacks are registered for an event type.
    ///
    /// # Arguments
    ///
    /// * `event_type` - Type of event
    ///
    /// # Returns
    ///
    /// `true` if there are registered callbacks.
    #[wasm_bindgen(js_name = hasListeners)]
    #[must_use]
    pub fn has_listeners(&self, event_type: MapEventType) -> bool {
        self.callbacks.get(&event_type).map_or(false, |c| !c.is_empty())
    }

    /// Returns the number of callbacks for an event type.
    #[wasm_bindgen(js_name = listenerCount)]
    #[must_use]
    pub fn listener_count(&self, event_type: MapEventType) -> usize {
        self.callbacks.get(&event_type).map_or(0, Vec::len)
    }

    /// Enables or disables event dispatching.
    #[wasm_bindgen(setter)]
    pub fn set_enabled(&mut self, enabled: bool) {
        self.is_enabled = enabled;
    }

    /// Returns whether event dispatching is enabled.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn enabled(&self) -> bool {
        self.is_enabled
    }

    /// Removes all callbacks.
    pub fn clear(&mut self) {
        self.callbacks.clear();
    }
}

impl EventHandler {
    /// Dispatches an event to all registered callbacks.
    ///
    /// # Arguments
    ///
    /// * `event` - Event to dispatch
    pub fn emit(&self, event: &MapEvent) {
        if !self.is_enabled {
            return;
        }

        if let Some(callbacks) = self.callbacks.get(&event.event_type) {
            let event_js = serde_wasm_bindgen::to_value(event).ok();

            for entry in callbacks {
                if let Some(ref val) = event_js {
                    let _ = entry.callback.call1(&JsValue::NULL, val);
                }
            }
        }
    }

    /// Dispatches an event and returns whether any callback handled it.
    ///
    /// # Arguments
    ///
    /// * `event` - Event to dispatch
    ///
    /// # Returns
    ///
    /// `true` if any callbacks were invoked.
    pub fn emit_with_result(&self, event: &MapEvent) -> bool {
        if !self.is_enabled {
            return false;
        }

        if let Some(callbacks) = self.callbacks.get(&event.event_type) {
            if callbacks.is_empty() {
                return false;
            }

            let event_js = serde_wasm_bindgen::to_value(event).ok();

            for entry in callbacks {
                if let Some(ref val) = event_js {
                    let _ = entry.callback.call1(&JsValue::NULL, val);
                }
            }
            return true;
        }
        false
    }
}

impl Default for EventHandler {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn event_creation() {
        let event = MapEvent::new(MapEventType::Click)
            .with_latlng(LatLng::new(55.0, 37.0))
            .with_screen_point(Point::new(100.0, 100.0))
            .with_zoom(10.0);

        assert_eq!(event.event_type(), MapEventType::Click);
        assert!(event.latlng().is_some());
        assert!(event.screen_point().is_some());
        assert!(event.zoom().is_some());
    }

    #[test]
    fn marker_event() {
        let event = MapEvent::new(MapEventType::MarkerClick).with_marker_id(42);

        assert_eq!(event.event_type(), MapEventType::MarkerClick);
        assert_eq!(event.marker_id(), Some(42));
    }
}
