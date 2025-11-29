/// Map state management.
///
/// Tracks the current state of the map including interaction mode,
/// animation state, and pending operations.
use crate::geometry::Point;
use crate::viewport::Animation;

/// Current interaction mode of the map.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InteractionMode {
    /// No active interaction.
    #[default]
    Idle,
    /// User is dragging/panning the map.
    Dragging,
    /// Pinch-zoom gesture in progress.
    Pinching,
    /// Animation is playing (fly-to, etc).
    Animating,
    /// Inertia scroll is active.
    Inertia
}

/// Drag state for tracking pan gestures.
#[derive(Debug, Clone)]
pub struct DragState {
    /// Starting screen position.
    pub start_pos: Point,
    /// Previous frame position.
    pub last_pos: Point,
    /// Timestamp of last movement.
    pub last_time: f64,
    /// Velocity for inertia calculation.
    pub velocity: Point,
    /// Whether we've moved enough to be considered dragging.
    pub is_significant: bool
}

impl DragState {
    /// Creates a new drag state.
    #[must_use]
    pub fn new(pos: Point, time: f64) -> Self {
        Self {
            start_pos:      pos,
            last_pos:       pos,
            last_time:      time,
            velocity:       Point::zero(),
            is_significant: false
        }
    }

    /// Updates the drag state with a new position.
    pub fn update(&mut self, pos: Point, time: f64) {
        let dt = (time - self.last_time).max(1.0);
        let dx = pos.x() - self.last_pos.x();
        let dy = pos.y() - self.last_pos.y();

        self.velocity = Point::new(dx / dt * 1000.0, dy / dt * 1000.0);
        self.last_pos = pos;
        self.last_time = time;

        if !self.is_significant {
            let total_dx = pos.x() - self.start_pos.x();
            let total_dy = pos.y() - self.start_pos.y();
            let distance = (total_dx * total_dx + total_dy * total_dy).sqrt();
            self.is_significant = distance > 3.0;
        }
    }

    /// Returns the total drag offset.
    #[must_use]
    pub fn offset(&self) -> Point {
        self.last_pos.subtract(&self.start_pos)
    }
}

/// Inertia state for momentum scrolling.
#[derive(Debug, Clone)]
pub struct InertiaState {
    /// Current velocity.
    pub velocity: Point,
    /// Deceleration rate.
    pub deceleration: f64,
    /// Start timestamp.
    pub start_time: f64,
    /// Whether inertia is active.
    pub active: bool
}

impl InertiaState {
    /// Creates a new inertia state.
    #[must_use]
    pub fn new(velocity: Point, deceleration: f64, time: f64) -> Self {
        Self {
            velocity,
            deceleration,
            start_time: time,
            active: true
        }
    }

    /// Updates inertia and returns the frame offset.
    ///
    /// # Arguments
    ///
    /// * `time` - Current timestamp
    ///
    /// # Returns
    ///
    /// Offset to apply this frame, or `None` if inertia has stopped.
    pub fn update(&mut self, time: f64) -> Option<Point> {
        if !self.active {
            return None;
        }

        let elapsed = (time - self.start_time) / 1000.0;
        let factor = (-self.deceleration * elapsed).exp();

        if factor < 0.01 {
            self.active = false;
            return None;
        }

        let vx = self.velocity.x() * factor;
        let vy = self.velocity.y() * factor;

        let dt = 1.0 / 60.0;
        Some(Point::new(vx * dt, vy * dt))
    }

    /// Stops the inertia.
    pub fn stop(&mut self) {
        self.active = false;
    }
}

/// Complete map state.
#[derive(Debug)]
pub struct MapState {
    /// Current interaction mode.
    pub mode: InteractionMode,
    /// Active drag state.
    pub drag: Option<DragState>,
    /// Active inertia state.
    pub inertia: Option<InertiaState>,
    /// Active animation.
    pub animation: Option<Animation>,
    /// Whether the map needs redrawing.
    pub needs_render: bool,
    /// Last render timestamp.
    pub last_render_time: f64,
    /// Frame count for debugging.
    pub frame_count: u64
}

impl MapState {
    /// Creates a new map state.
    #[must_use]
    pub fn new() -> Self {
        Self {
            mode:             InteractionMode::Idle,
            drag:             None,
            inertia:          None,
            animation:        None,
            needs_render:     true,
            last_render_time: 0.0,
            frame_count:      0
        }
    }

    /// Starts a drag operation.
    pub fn start_drag(&mut self, pos: Point, time: f64) {
        self.mode = InteractionMode::Dragging;
        self.drag = Some(DragState::new(pos, time));
        self.inertia = None;
        self.animation = None;
    }

    /// Updates the drag position.
    pub fn update_drag(&mut self, pos: Point, time: f64) {
        if let Some(ref mut drag) = self.drag {
            drag.update(pos, time);
            self.needs_render = true;
        }
    }

    /// Ends the drag operation and optionally starts inertia.
    ///
    /// # Arguments
    ///
    /// * `time` - Current timestamp
    /// * `enable_inertia` - Whether to start inertia scrolling
    /// * `deceleration` - Deceleration rate for inertia
    /// * `max_speed` - Maximum inertia speed
    pub fn end_drag(&mut self, time: f64, enable_inertia: bool, deceleration: f64, max_speed: f64) {
        if let Some(drag) = self.drag.take() {
            if enable_inertia && drag.is_significant {
                let mut vx = drag.velocity.x();
                let mut vy = drag.velocity.y();

                let speed = (vx * vx + vy * vy).sqrt();
                if speed > max_speed {
                    let scale = max_speed / speed;
                    vx *= scale;
                    vy *= scale;
                }

                if speed > 10.0 {
                    self.mode = InteractionMode::Inertia;
                    self.inertia = Some(InertiaState::new(Point::new(vx, vy), deceleration, time));
                } else {
                    self.mode = InteractionMode::Idle;
                }
            } else {
                self.mode = InteractionMode::Idle;
            }
        }

        self.needs_render = true;
    }

    /// Starts an animation.
    pub fn start_animation(&mut self, animation: Animation, time: f64) {
        self.mode = InteractionMode::Animating;
        self.drag = None;
        self.inertia = None;

        let mut anim = animation;
        anim.start(time);
        self.animation = Some(anim);
        self.needs_render = true;
    }

    /// Updates the animation and returns the current state.
    ///
    /// # Arguments
    ///
    /// * `time` - Current timestamp
    ///
    /// # Returns
    ///
    /// Tuple of (center, zoom) if animation is active.
    pub fn update_animation(&mut self, time: f64) -> Option<(crate::geometry::LatLng, f64)> {
        if let Some(ref mut anim) = self.animation {
            let result = anim.update(time);

            if anim.is_completed() {
                self.animation = None;
                self.mode = InteractionMode::Idle;
            }

            self.needs_render = true;
            return Some(result);
        }
        None
    }

    /// Updates inertia and returns the offset.
    pub fn update_inertia(&mut self, time: f64) -> Option<Point> {
        if let Some(ref mut inertia) = self.inertia {
            let result = inertia.update(time);

            if !inertia.active {
                self.inertia = None;
                self.mode = InteractionMode::Idle;
            }

            self.needs_render = result.is_some();
            return result;
        }
        None
    }

    /// Stops all active interactions.
    pub fn stop_all(&mut self) {
        self.mode = InteractionMode::Idle;
        self.drag = None;
        self.inertia = None;
        self.animation = None;
        self.needs_render = true;
    }

    /// Returns whether any interaction is active.
    #[must_use]
    pub fn is_interacting(&self) -> bool {
        !matches!(self.mode, InteractionMode::Idle)
    }

    /// Returns whether animation is playing.
    #[must_use]
    pub fn is_animating(&self) -> bool {
        matches!(self.mode, InteractionMode::Animating)
    }

    /// Marks the map as needing a render.
    pub fn request_render(&mut self) {
        self.needs_render = true;
    }

    /// Called after rendering.
    pub fn did_render(&mut self, time: f64) {
        self.needs_render = false;
        self.last_render_time = time;
        self.frame_count += 1;
    }
}

impl Default for MapState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initial_state() {
        let state = MapState::new();
        assert_eq!(state.mode, InteractionMode::Idle);
        assert!(state.drag.is_none());
        assert!(state.animation.is_none());
    }

    #[test]
    fn drag_lifecycle() {
        let mut state = MapState::new();

        state.start_drag(Point::new(100.0, 100.0), 0.0);
        assert_eq!(state.mode, InteractionMode::Dragging);

        state.update_drag(Point::new(150.0, 150.0), 100.0);
        assert!(state.drag.as_ref().unwrap().is_significant);

        state.end_drag(200.0, false, 3000.0, 1500.0);
        assert_eq!(state.mode, InteractionMode::Idle);
    }

    #[test]
    fn inertia_start() {
        let mut state = MapState::new();

        state.start_drag(Point::new(0.0, 0.0), 0.0);
        state.update_drag(Point::new(100.0, 0.0), 50.0);
        state.end_drag(100.0, true, 3.0, 2000.0);

        assert_eq!(state.mode, InteractionMode::Inertia);
        assert!(state.inertia.is_some());
    }

    #[test]
    fn stop_all() {
        let mut state = MapState::new();
        state.start_drag(Point::new(0.0, 0.0), 0.0);

        state.stop_all();

        assert_eq!(state.mode, InteractionMode::Idle);
        assert!(state.drag.is_none());
    }
}
