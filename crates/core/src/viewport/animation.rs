/// Viewport animation utilities.
///
/// Provides easing functions and animation state management for smooth
/// pan, zoom, and fly-to transitions.
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

use crate::geometry::LatLng;

/// Animation easing function types.
///
/// Determines how the animation interpolates between start and end values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[wasm_bindgen]
pub enum Easing {
    /// Linear interpolation with constant speed.
    #[default]
    Linear,
    /// Slow start, fast end.
    EaseIn,
    /// Fast start, slow end.
    EaseOut,
    /// Slow start and end, fast middle.
    EaseInOut,
    /// Cubic ease in.
    CubicIn,
    /// Cubic ease out.
    CubicOut,
    /// Cubic ease in and out.
    CubicInOut
}

impl Easing {
    /// Applies the easing function to a progress value.
    ///
    /// # Arguments
    ///
    /// * `t` - Progress value in range [0, 1]
    ///
    /// # Returns
    ///
    /// Eased value in range [0, 1].
    ///
    /// # Examples
    ///
    /// ```
    /// use widget_map_core::viewport::Easing;
    ///
    /// let easing = Easing::EaseInOut;
    /// let value = easing.apply(0.5);
    /// ```
    #[must_use]
    pub fn apply(&self, t: f64) -> f64 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Self::Linear => t,
            Self::EaseIn => t * t,
            Self::EaseOut => t * (2.0 - t),
            Self::EaseInOut => {
                if t < 0.5 {
                    2.0 * t * t
                } else {
                    -1.0 + (4.0 - 2.0 * t) * t
                }
            }
            Self::CubicIn => t * t * t,
            Self::CubicOut => {
                let t1 = t - 1.0;
                t1 * t1 * t1 + 1.0
            }
            Self::CubicInOut => {
                if t < 0.5 {
                    4.0 * t * t * t
                } else {
                    let t1 = 2.0 * t - 2.0;
                    0.5 * t1 * t1 * t1 + 1.0
                }
            }
        }
    }
}

/// Animation state for viewport transitions.
///
/// Tracks the progress of an animation from start to end state,
/// including center position and zoom level.
///
/// # Examples
///
/// ```
/// use widget_map_core::viewport::{Animation, Easing};
/// use widget_map_core::geometry::LatLng;
///
/// let animation = Animation::new(
///     LatLng::new(55.0, 37.0),
///     10.0,
///     LatLng::new(59.0, 30.0),
///     12.0,
///     1000.0,
///     Easing::EaseInOut
/// );
/// ```
#[derive(Debug, Clone)]
#[wasm_bindgen]
pub struct Animation {
    start_center: LatLng,
    start_zoom:   f64,
    end_center:   LatLng,
    end_zoom:     f64,
    duration:     f64,
    easing:       Easing,
    start_time:   f64,
    completed:    bool
}

#[wasm_bindgen]
impl Animation {
    /// Creates a new viewport animation.
    ///
    /// # Arguments
    ///
    /// * `start_center` - Starting geographic center
    /// * `start_zoom` - Starting zoom level
    /// * `end_center` - Target geographic center
    /// * `end_zoom` - Target zoom level
    /// * `duration` - Animation duration in milliseconds
    /// * `easing` - Easing function to use
    ///
    /// # Examples
    ///
    /// ```
    /// use widget_map_core::viewport::{Animation, Easing};
    /// use widget_map_core::geometry::LatLng;
    ///
    /// let animation = Animation::new(
    ///     LatLng::new(55.0, 37.0),
    ///     10.0,
    ///     LatLng::new(59.0, 30.0),
    ///     12.0,
    ///     1000.0,
    ///     Easing::EaseInOut
    /// );
    /// ```
    #[wasm_bindgen(constructor)]
    #[must_use]
    pub fn new(
        start_center: LatLng,
        start_zoom: f64,
        end_center: LatLng,
        end_zoom: f64,
        duration: f64,
        easing: Easing
    ) -> Self {
        Self {
            start_center,
            start_zoom,
            end_center,
            end_zoom,
            duration,
            easing,
            start_time: 0.0,
            completed: false
        }
    }

    /// Starts the animation at the given timestamp.
    ///
    /// # Arguments
    ///
    /// * `time` - Current timestamp in milliseconds (from performance.now())
    pub fn start(&mut self, time: f64) {
        self.start_time = time;
        self.completed = false;
    }

    /// Checks if the animation has completed.
    #[wasm_bindgen(js_name = isCompleted)]
    #[must_use]
    pub fn is_completed(&self) -> bool {
        self.completed
    }

    /// Returns the animation duration in milliseconds.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn duration(&self) -> f64 {
        self.duration
    }

    /// Returns the target center position.
    #[wasm_bindgen(js_name = getEndCenter)]
    #[must_use]
    pub fn end_center(&self) -> LatLng {
        self.end_center
    }

    /// Returns the target zoom level.
    #[wasm_bindgen(js_name = getEndZoom)]
    #[must_use]
    pub fn end_zoom(&self) -> f64 {
        self.end_zoom
    }

    /// Cancels the animation and marks it as completed.
    pub fn cancel(&mut self) {
        self.completed = true;
    }
}

impl Animation {
    /// Updates the animation state and returns the current position.
    ///
    /// # Arguments
    ///
    /// * `time` - Current timestamp in milliseconds
    ///
    /// # Returns
    ///
    /// Tuple of (center, zoom) at the current animation frame.
    ///
    /// # Examples
    ///
    /// ```
    /// use widget_map_core::viewport::{Animation, Easing};
    /// use widget_map_core::geometry::LatLng;
    ///
    /// let mut animation = Animation::new(
    ///     LatLng::new(55.0, 37.0),
    ///     10.0,
    ///     LatLng::new(59.0, 30.0),
    ///     12.0,
    ///     1000.0,
    ///     Easing::EaseInOut
    /// );
    /// animation.start(0.0);
    /// let (center, zoom) = animation.update(500.0);
    /// ```
    #[must_use]
    pub fn update(&mut self, time: f64) -> (LatLng, f64) {
        if self.completed {
            return (self.end_center, self.end_zoom);
        }

        let elapsed = time - self.start_time;
        let progress = (elapsed / self.duration).min(1.0);
        let eased = self.easing.apply(progress);

        if progress >= 1.0 {
            self.completed = true;
            return (self.end_center, self.end_zoom);
        }

        let lat =
            self.start_center.lat() + (self.end_center.lat() - self.start_center.lat()) * eased;
        let lng =
            self.start_center.lng() + (self.end_center.lng() - self.start_center.lng()) * eased;
        let zoom = self.start_zoom + (self.end_zoom - self.start_zoom) * eased;

        (LatLng::new(lat, lng), zoom)
    }
}

/// Options for fly-to animation.
///
/// Configures the behavior of animated transitions between map positions.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[wasm_bindgen]
pub struct FlyToOptions {
    /// Animation duration in milliseconds.
    pub duration: f64,
    /// Easing function.
    pub easing: Easing,
    /// Curve parameter for fly animation (controls zoom out amount).
    pub curve: f64,
    /// Minimum zoom level during animation.
    pub min_zoom: Option<f64>,
    /// Speed factor for automatic duration calculation.
    pub speed: f64
}

#[wasm_bindgen]
impl FlyToOptions {
    /// Creates default fly-to options.
    #[wasm_bindgen(constructor)]
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the animation duration.
    #[must_use]
    pub fn with_duration(mut self, duration: f64) -> Self {
        self.duration = duration;
        self
    }

    /// Sets the easing function.
    #[must_use]
    pub fn with_easing(mut self, easing: Easing) -> Self {
        self.easing = easing;
        self
    }

    /// Sets the curve parameter.
    #[must_use]
    pub fn with_curve(mut self, curve: f64) -> Self {
        self.curve = curve;
        self
    }
}

impl Default for FlyToOptions {
    fn default() -> Self {
        Self {
            duration: 1500.0,
            easing:   Easing::CubicInOut,
            curve:    1.42,
            min_zoom: None,
            speed:    1.2
        }
    }
}

/// Interpolates between two values.
///
/// # Arguments
///
/// * `start` - Starting value
/// * `end` - Ending value
/// * `t` - Progress value in range [0, 1]
///
/// # Returns
///
/// Interpolated value.
#[inline]
#[must_use]
pub fn lerp(start: f64, end: f64, t: f64) -> f64 {
    start + (end - start) * t
}

/// Calculates automatic animation duration based on distance.
///
/// # Arguments
///
/// * `distance` - Distance in degrees
/// * `zoom_change` - Absolute zoom level change
/// * `speed` - Speed factor (higher = faster)
///
/// # Returns
///
/// Suggested duration in milliseconds.
#[must_use]
pub fn calculate_duration(distance: f64, zoom_change: f64, speed: f64) -> f64 {
    let base_duration = 500.0;
    let distance_factor = distance * 100.0;
    let zoom_factor = zoom_change.abs() * 200.0;
    ((base_duration + distance_factor + zoom_factor) / speed).min(5000.0).max(300.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPSILON: f64 = 1e-6;

    #[test]
    fn easing_bounds() {
        for easing in [
            Easing::Linear,
            Easing::EaseIn,
            Easing::EaseOut,
            Easing::EaseInOut,
            Easing::CubicIn,
            Easing::CubicOut,
            Easing::CubicInOut
        ] {
            assert!((easing.apply(0.0) - 0.0).abs() < EPSILON);
            assert!((easing.apply(1.0) - 1.0).abs() < EPSILON);

            let mid = easing.apply(0.5);
            assert!(mid >= 0.0 && mid <= 1.0);
        }
    }

    #[test]
    fn animation_progress() {
        let mut anim = Animation::new(
            LatLng::new(0.0, 0.0),
            0.0,
            LatLng::new(10.0, 10.0),
            10.0,
            1000.0,
            Easing::Linear
        );

        anim.start(0.0);

        let (center, zoom) = anim.update(0.0);
        assert!((center.lat() - 0.0).abs() < EPSILON);
        assert!((zoom - 0.0).abs() < EPSILON);

        let (center, zoom) = anim.update(500.0);
        assert!((center.lat() - 5.0).abs() < EPSILON);
        assert!((zoom - 5.0).abs() < EPSILON);

        let (center, zoom) = anim.update(1000.0);
        assert!((center.lat() - 10.0).abs() < EPSILON);
        assert!((zoom - 10.0).abs() < EPSILON);
        assert!(anim.is_completed());
    }

    #[test]
    fn animation_overshoot() {
        let mut anim = Animation::new(
            LatLng::new(0.0, 0.0),
            0.0,
            LatLng::new(10.0, 10.0),
            10.0,
            1000.0,
            Easing::Linear
        );

        anim.start(0.0);
        let (center, zoom) = anim.update(2000.0);

        assert!((center.lat() - 10.0).abs() < EPSILON);
        assert!((zoom - 10.0).abs() < EPSILON);
        assert!(anim.is_completed());
    }

    #[test]
    fn lerp_values() {
        assert!((lerp(0.0, 10.0, 0.0) - 0.0).abs() < EPSILON);
        assert!((lerp(0.0, 10.0, 0.5) - 5.0).abs() < EPSILON);
        assert!((lerp(0.0, 10.0, 1.0) - 10.0).abs() < EPSILON);
    }
}
