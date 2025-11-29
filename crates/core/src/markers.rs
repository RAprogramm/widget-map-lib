/// Marker management for map overlays.
///
/// Provides marker data structures, collections, and spatial queries
/// for efficient marker rendering and interaction.

mod collection;
mod marker;

pub use collection::MarkerCollection;
pub use marker::{Marker, MarkerAnchor, MarkerIcon, MarkerId};
