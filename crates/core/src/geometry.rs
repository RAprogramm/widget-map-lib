/// Geometry types and projections for map rendering.
///
/// This module provides the fundamental geometric primitives and coordinate
/// transformations used throughout the map library:
///
/// - Geographic coordinates (latitude/longitude)
/// - Pixel coordinates (screen space)
/// - Bounding boxes
/// - Web Mercator projection

mod bounds;
mod point;

/// Web Mercator projection and coordinate transformations.
pub mod projection;

pub use bounds::{Bounds, LatLngBounds};
pub use point::{LatLng, Point};
