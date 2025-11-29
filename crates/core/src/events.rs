/// Event handling for map interactions.
///
/// Provides input event processing, gesture recognition,
/// and callback management for map user interactions.

mod handler;
mod input;

pub use handler::{CallbackId, EventHandler, MapEvent, MapEventType};
pub use input::{
    GestureState, GestureType, MouseButton, PointerEvent, PointerEventType, TouchPoint, WheelEvent
};
