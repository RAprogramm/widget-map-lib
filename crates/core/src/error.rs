/// Error types for widget-map-core.
///
/// Provides unified error handling using masterror framework
/// with WASM-compatible error propagation.
use masterror::{AppError, AppErrorKind, prelude::AppResult};

/// Result type alias for widget-map operations.
pub type Result<T> = AppResult<T>;

/// Creates a validation error for invalid input parameters.
///
/// # Arguments
///
/// * `message` - Description of the validation failure
///
/// # Examples
///
/// ```
/// use widget_map_core::error::validation;
///
/// let err = validation("zoom level must be between 0 and 22");
/// ```
#[inline]
pub fn validation(message: impl Into<String>) -> AppError {
    AppError::new(AppErrorKind::BadRequest, message.into())
}

/// Creates an error for invalid geographic coordinates.
///
/// # Arguments
///
/// * `lat` - Latitude value that was invalid
/// * `lng` - Longitude value that was invalid
///
/// # Examples
///
/// ```
/// use widget_map_core::error::invalid_coordinates;
///
/// let err = invalid_coordinates(91.0, 0.0);
/// ```
#[inline]
pub fn invalid_coordinates(lat: f64, lng: f64) -> AppError {
    AppError::new(
        AppErrorKind::BadRequest,
        format!("Invalid coordinates: lat={lat}, lng={lng}")
    )
}

/// Creates an error for tile loading failures.
///
/// # Arguments
///
/// * `x` - Tile X coordinate
/// * `y` - Tile Y coordinate
/// * `z` - Zoom level
///
/// # Examples
///
/// ```
/// use widget_map_core::error::tile_load_failed;
///
/// let err = tile_load_failed(10, 20, 5);
/// ```
#[inline]
pub fn tile_load_failed(x: u32, y: u32, z: u8) -> AppError {
    AppError::new(
        AppErrorKind::Service,
        format!("Failed to load tile: x={x}, y={y}, z={z}")
    )
}

/// Creates an error for canvas context acquisition failures.
///
/// # Examples
///
/// ```
/// use widget_map_core::error::canvas_context_failed;
///
/// let err = canvas_context_failed();
/// ```
#[inline]
pub fn canvas_context_failed() -> AppError {
    AppError::new(AppErrorKind::Internal, "Failed to get canvas 2D context")
}

/// Creates an error for DOM element not found.
///
/// # Arguments
///
/// * `selector` - CSS selector that failed to match
///
/// # Examples
///
/// ```
/// use widget_map_core::error::element_not_found;
///
/// let err = element_not_found("#map-container");
/// ```
#[inline]
pub fn element_not_found(selector: impl Into<String>) -> AppError {
    AppError::new(
        AppErrorKind::NotFound,
        format!("Element not found: {}", selector.into())
    )
}

/// Creates an error for invalid zoom level.
///
/// # Arguments
///
/// * `zoom` - The invalid zoom level
/// * `min` - Minimum allowed zoom
/// * `max` - Maximum allowed zoom
///
/// # Examples
///
/// ```
/// use widget_map_core::error::invalid_zoom;
///
/// let err = invalid_zoom(25, 0, 22);
/// ```
#[inline]
pub fn invalid_zoom(zoom: u8, min: u8, max: u8) -> AppError {
    AppError::new(
        AppErrorKind::BadRequest,
        format!("Invalid zoom level {zoom}, must be between {min} and {max}")
    )
}

/// Converts AppError to string for WASM boundary crossing.
///
/// # Arguments
///
/// * `err` - AppError to convert
///
/// # Returns
///
/// String representation of the error.
#[must_use]
pub fn error_to_string(err: &AppError) -> String {
    err.to_string()
}
