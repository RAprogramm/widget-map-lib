/// Input event types and processing.
///
/// Handles mouse, touch, and wheel events from the browser,
/// converting them to map interaction commands.
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

use crate::geometry::Point;

/// Mouse button identifiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[wasm_bindgen]
pub enum MouseButton {
    /// Left mouse button.
    Left,
    /// Middle mouse button (wheel click).
    Middle,
    /// Right mouse button.
    Right
}

impl MouseButton {
    /// Creates a MouseButton from the browser button code.
    #[must_use]
    pub fn from_code(code: i16) -> Option<Self> {
        match code {
            0 => Some(Self::Left),
            1 => Some(Self::Middle),
            2 => Some(Self::Right),
            _ => None
        }
    }
}

/// Pointer event types for unified mouse/touch handling.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[wasm_bindgen]
pub enum PointerEventType {
    /// Pointer pressed down.
    Down,
    /// Pointer moved.
    Move,
    /// Pointer released.
    Up,
    /// Pointer cancelled (e.g., by system gesture).
    Cancel
}

/// Processed pointer event.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[wasm_bindgen]
pub struct PointerEvent {
    event_type: PointerEventType,
    position:   Point,
    pointer_id: i32,
    button:     Option<MouseButton>,
    is_primary: bool,
    timestamp:  f64
}

#[wasm_bindgen]
impl PointerEvent {
    /// Creates a new pointer event.
    #[wasm_bindgen(constructor)]
    #[must_use]
    pub fn new(
        event_type: PointerEventType,
        x: f64,
        y: f64,
        pointer_id: i32,
        is_primary: bool,
        timestamp: f64
    ) -> Self {
        Self {
            event_type,
            position: Point::new(x, y),
            pointer_id,
            button: None,
            is_primary,
            timestamp
        }
    }

    /// Returns the event type.
    #[wasm_bindgen(getter, js_name = eventType)]
    #[must_use]
    pub fn event_type(&self) -> PointerEventType {
        self.event_type
    }

    /// Returns the pointer position.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn position(&self) -> Point {
        self.position
    }

    /// Returns the X coordinate.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn x(&self) -> f64 {
        self.position.x()
    }

    /// Returns the Y coordinate.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn y(&self) -> f64 {
        self.position.y()
    }

    /// Returns the pointer ID.
    #[wasm_bindgen(getter, js_name = pointerId)]
    #[must_use]
    pub fn pointer_id(&self) -> i32 {
        self.pointer_id
    }

    /// Returns whether this is the primary pointer.
    #[wasm_bindgen(getter, js_name = isPrimary)]
    #[must_use]
    pub fn is_primary(&self) -> bool {
        self.is_primary
    }

    /// Returns the event timestamp.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn timestamp(&self) -> f64 {
        self.timestamp
    }

    /// Returns the mouse button if applicable.
    #[must_use]
    pub fn button(&self) -> Option<MouseButton> {
        self.button
    }

    /// Sets the mouse button.
    pub fn set_button(&mut self, button: Option<MouseButton>) {
        self.button = button;
    }
}

/// Wheel/scroll event.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[wasm_bindgen]
pub struct WheelEvent {
    delta_x:   f64,
    delta_y:   f64,
    position:  Point,
    timestamp: f64,
    ctrl_key:  bool
}

#[wasm_bindgen]
impl WheelEvent {
    /// Creates a new wheel event.
    #[wasm_bindgen(constructor)]
    #[must_use]
    pub fn new(delta_x: f64, delta_y: f64, x: f64, y: f64, timestamp: f64, ctrl_key: bool) -> Self {
        Self {
            delta_x,
            delta_y,
            position: Point::new(x, y),
            timestamp,
            ctrl_key
        }
    }

    /// Returns the horizontal scroll delta.
    #[wasm_bindgen(getter, js_name = deltaX)]
    #[must_use]
    pub fn delta_x(&self) -> f64 {
        self.delta_x
    }

    /// Returns the vertical scroll delta.
    #[wasm_bindgen(getter, js_name = deltaY)]
    #[must_use]
    pub fn delta_y(&self) -> f64 {
        self.delta_y
    }

    /// Returns the pointer position.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn position(&self) -> Point {
        self.position
    }

    /// Returns the event timestamp.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn timestamp(&self) -> f64 {
        self.timestamp
    }

    /// Returns whether the Ctrl key was pressed.
    #[wasm_bindgen(getter, js_name = ctrlKey)]
    #[must_use]
    pub fn ctrl_key(&self) -> bool {
        self.ctrl_key
    }

    /// Calculates the zoom delta from the wheel event.
    ///
    /// # Returns
    ///
    /// Zoom level change (negative = zoom out, positive = zoom in).
    #[wasm_bindgen(js_name = zoomDelta)]
    #[must_use]
    pub fn zoom_delta(&self) -> f64 {
        -self.delta_y / 100.0
    }
}

/// Touch point for multi-touch gestures.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct TouchPoint {
    /// Touch identifier.
    pub id: i32,
    /// Touch position.
    pub position: Point
}

impl TouchPoint {
    /// Creates a new touch point.
    #[must_use]
    pub fn new(id: i32, x: f64, y: f64) -> Self {
        Self {
            id,
            position: Point::new(x, y)
        }
    }
}

/// Multi-touch gesture state.
#[derive(Debug, Clone)]
pub struct GestureState {
    /// Active touch points.
    pub touches: Vec<TouchPoint>,
    /// Initial center point of the gesture.
    pub initial_center: Option<Point>,
    /// Initial distance between touches (for pinch).
    pub initial_distance: Option<f64>,
    /// Current gesture type.
    pub gesture_type: GestureType
}

/// Type of multi-touch gesture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GestureType {
    /// No active gesture.
    None,
    /// Single touch drag/pan.
    Pan,
    /// Two-finger pinch zoom.
    Pinch,
    /// Two-finger rotation (not yet implemented).
    Rotate
}

impl GestureState {
    /// Creates a new gesture state.
    #[must_use]
    pub fn new() -> Self {
        Self {
            touches:          Vec::with_capacity(2),
            initial_center:   None,
            initial_distance: None,
            gesture_type:     GestureType::None
        }
    }

    /// Updates the gesture state with new touch points.
    pub fn update(&mut self, touches: Vec<TouchPoint>) {
        self.touches = touches;

        match self.touches.len() {
            0 => {
                self.gesture_type = GestureType::None;
                self.initial_center = None;
                self.initial_distance = None;
            }
            1 => {
                self.gesture_type = GestureType::Pan;
                self.initial_center = Some(self.touches[0].position);
                self.initial_distance = None;
            }
            _ => {
                if self.gesture_type != GestureType::Pinch {
                    self.gesture_type = GestureType::Pinch;
                    self.initial_center = Some(self.center());
                    self.initial_distance = Some(self.distance());
                }
            }
        }
    }

    /// Returns the center point of all active touches.
    #[must_use]
    pub fn center(&self) -> Point {
        if self.touches.is_empty() {
            return Point::zero();
        }

        let sum_x: f64 = self.touches.iter().map(|t| t.position.x()).sum();
        let sum_y: f64 = self.touches.iter().map(|t| t.position.y()).sum();
        let count = self.touches.len() as f64;

        Point::new(sum_x / count, sum_y / count)
    }

    /// Returns the distance between the first two touches.
    #[must_use]
    pub fn distance(&self) -> f64 {
        if self.touches.len() < 2 {
            return 0.0;
        }

        self.touches[0].position.distance_to(&self.touches[1].position)
    }

    /// Calculates the zoom scale from the initial pinch distance.
    ///
    /// # Returns
    ///
    /// Scale factor (>1 = zoom in, <1 = zoom out).
    #[must_use]
    pub fn pinch_scale(&self) -> f64 {
        if let Some(initial) = self.initial_distance {
            if initial > 0.0 {
                return self.distance() / initial;
            }
        }
        1.0
    }

    /// Calculates the pan offset from the initial center.
    ///
    /// # Returns
    ///
    /// Offset in pixels.
    #[must_use]
    pub fn pan_offset(&self) -> Point {
        if let Some(initial) = self.initial_center {
            let current = self.center();
            return current.subtract(&initial);
        }
        Point::zero()
    }

    /// Resets the initial values to the current state.
    pub fn reset_initial(&mut self) {
        self.initial_center = Some(self.center());
        if self.touches.len() >= 2 {
            self.initial_distance = Some(self.distance());
        }
    }
}

impl Default for GestureState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mouse_button_from_code() {
        assert_eq!(MouseButton::from_code(0), Some(MouseButton::Left));
        assert_eq!(MouseButton::from_code(1), Some(MouseButton::Middle));
        assert_eq!(MouseButton::from_code(2), Some(MouseButton::Right));
        assert_eq!(MouseButton::from_code(5), None);
    }

    #[test]
    fn wheel_zoom_delta() {
        let wheel = WheelEvent::new(0.0, 100.0, 0.0, 0.0, 0.0, false);
        assert!((wheel.zoom_delta() - (-1.0)).abs() < f64::EPSILON);

        let wheel_up = WheelEvent::new(0.0, -100.0, 0.0, 0.0, 0.0, false);
        assert!((wheel_up.zoom_delta() - 1.0).abs() < f64::EPSILON);
    }

    #[test]
    fn gesture_center() {
        let mut state = GestureState::new();
        state.update(vec![TouchPoint::new(0, 0.0, 0.0), TouchPoint::new(1, 100.0, 100.0)]);

        let center = state.center();
        assert!((center.x() - 50.0).abs() < f64::EPSILON);
        assert!((center.y() - 50.0).abs() < f64::EPSILON);
    }

    #[test]
    fn gesture_distance() {
        let mut state = GestureState::new();
        state.update(vec![TouchPoint::new(0, 0.0, 0.0), TouchPoint::new(1, 100.0, 0.0)]);

        assert!((state.distance() - 100.0).abs() < f64::EPSILON);
    }

    #[test]
    fn pinch_scale() {
        let mut state = GestureState::new();
        state.update(vec![TouchPoint::new(0, 0.0, 0.0), TouchPoint::new(1, 100.0, 0.0)]);

        state.update(vec![TouchPoint::new(0, 0.0, 0.0), TouchPoint::new(1, 200.0, 0.0)]);

        assert!((state.pinch_scale() - 2.0).abs() < f64::EPSILON);
    }
}
