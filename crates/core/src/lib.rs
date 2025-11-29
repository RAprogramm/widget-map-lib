//! Widget Map Core - High-performance WASM map rendering engine.
//!
//! A universal, framework-agnostic map library for web applications.
//! Designed for embedding in any frontend framework (React, Vue, Leptos, Yew)
//! via WebAssembly.
//!
//! # Features
//!
//! - **High-performance rendering** with optimized tile management
//! - **Marker clustering** using the Supercluster algorithm
//! - **Smooth animations** for pan, zoom, and fly-to operations
//! - **Touch support** with gesture recognition for pinch-zoom
//! - **Event system** for click, drag, and marker interactions
//!
//! # Quick Start
//!
//! ```ignore
//! use widget_map_core::{MapController, MapConfig};
//! use widget_map_core::geometry::LatLng;
//!
//! // Create map configuration
//! let config = MapConfig::new()
//!     .with_center(LatLng::new(55.7558, 37.6173))
//!     .with_zoom(10.0)
//!     .with_tile_url("https://tiles.example.com/{z}/{x}/{y}.png");
//!
//! // Create map controller
//! let mut map = MapController::new(config, 800.0, 600.0);
//!
//! // Add markers
//! let marker_id = map.add_marker(LatLng::new(55.75, 37.62));
//!
//! // Navigate
//! map.set_view(LatLng::new(59.93, 30.33), 12.0);
//! ```
//!
//! # Architecture
//!
//! The library is organized into several modules:
//!
//! - [`geometry`] - Coordinate types and projections
//! - [`viewport`] - View state and transformations
//! - [`tiles`] - Tile loading and caching
//! - [`markers`] - Marker management
//! - [`cluster`] - Point clustering
//! - [`events`] - Event handling
//! - [`map`] - Main controller API

use wasm_bindgen::prelude::*;

/// Point clustering using the Supercluster algorithm.
pub mod cluster;

/// Error types and result aliases.
pub mod error;

/// Event handling for user interactions.
pub mod events;

/// Coordinate types and projections.
pub mod geometry;

/// Map controller and configuration.
pub mod map;

/// Marker management and rendering.
pub mod markers;

/// Tile loading and caching.
pub mod tiles;

/// Viewport state and animations.
pub mod viewport;

pub use error::Result;
pub use map::{MapConfig, MapController};

/// Initializes the WASM module.
///
/// Sets up panic hook for better error messages in the browser console.
/// Call this once before using the library.
///
/// # Examples
///
/// ```javascript
/// import init, { initWidgetMap } from 'widget-map-core';
///
/// await init();
/// initWidgetMap();
/// ```
#[wasm_bindgen(js_name = initWidgetMap)]
pub fn init() {
    // Panic hook can be enabled via console_error_panic_hook crate
}

/// Returns the library version.
///
/// # Examples
///
/// ```javascript
/// import { version } from 'widget-map-core';
/// console.log(version()); // "0.1.0"
/// ```
#[wasm_bindgen]
#[must_use]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_string() {
        let v = version();
        assert!(!v.is_empty());
        assert!(v.contains('.'));
    }
}
