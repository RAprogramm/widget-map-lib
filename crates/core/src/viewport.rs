/// Viewport management for map rendering.
///
/// Handles the current view state including position, zoom level,
/// coordinate transformations, and animated transitions.

mod animation;
mod transform;

pub use animation::{Animation, Easing, FlyToOptions, calculate_duration, lerp};
pub use transform::{MAX_ZOOM, MIN_ZOOM, Transform};
