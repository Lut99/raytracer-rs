//  CAMERA CONTROLLER.rs
//    by Lut99
//
//  Description:
//!   Implements the part of the app that handles user input s.t. the camera
//!   moves.
//

use std::time::Duration;

use winit::dpi::PhysicalPosition;
use winit::event::MouseScrollDelta;
use winit::keyboard::KeyCode;

use crate::math::{Camera, Mat3, Rad, Vec3};


/***** HELPERS *****/
/// Collects information about all modifiers.
struct Modifiers {
    alt_left:      bool,
    alt_right:     bool,
    control_left:  bool,
    control_right: bool,
    super_left:    bool,
    super_right:   bool,
}

impl Default for Modifiers {
    #[inline(always)]
    fn default() -> Self { Self::new() }
}
impl Modifiers {
    /// Constructor for the Modifiers setting all to "unpressed".
    #[inline(always)]
    pub const fn new() -> Self {
        Self { alt_left: false, alt_right: false, control_left: false, control_right: false, super_left: false, super_right: false }
    }
}

impl Modifiers {
    /// Resets all modifiers back to `false`.
    #[inline(always)]
    pub const fn reset(&mut self) { *self = Self::new(); }



    /// Checks whether any modifier is pressed.
    #[inline(always)]
    pub const fn any_pressed(&self) -> bool {
        self.alt_left | self.alt_right | self.control_left | self.control_right | self.super_left | self.super_right
    }
}





/***** LIBRARY *****/
pub struct CameraController {
    // Modifiers
    mods: Modifiers,
    // Positional movement.
    amount_left: f64,
    amount_right: f64,
    amount_forward: f64,
    amount_backward: f64,
    amount_up: f64,
    amount_down: f64,
    // Rotational movement.
    rotate_horizontal: f32,
    rotate_vertical: f32,
    // Scrolling
    scroll: f64,
    // Speed & sensitivity settings
    speed: f64,
    sensitivity: f64,
}

// Constructors
impl Default for CameraController {
    #[inline]
    fn default() -> Self { Self::new(5.0, 1.0) }
}
impl CameraController {
    /// Constructor for the CameraController.
    ///
    /// # Arguments
    /// - `speed`: The speed with which the camera moves. Measured at distance units per second.
    /// - `sensitivity`: The speed with which the camera moves. Measured at distance units per second.
    ///
    /// # Returns
    /// A new CameraController.
    #[inline]
    pub const fn new(speed: f64, sensitivity: f64) -> Self {
        Self {
            mods: Modifiers::new(),
            amount_left: 0.0,
            amount_right: 0.0,
            amount_forward: 0.0,
            amount_backward: 0.0,
            amount_up: 0.0,
            amount_down: 0.0,
            rotate_horizontal: 0.0,
            rotate_vertical: 0.0,
            scroll: 0.0,
            speed,
            sensitivity,
        }
    }
}

// Updates
impl CameraController {
    /// Handles a key (un)press.
    ///
    /// # Arguments
    /// - `code`: The [`KeyCode`] that was (un)pressed.
    /// - `is_pressed`: Whether it was actually pressed.
    pub const fn handle_key(&mut self, code: KeyCode, is_pressed: bool) {
        // Don't process anything while a modifier is pressed
        if self.mods.any_pressed() {
            self.reset();
            return;
        }

        // Otherwise, map the correct keypress to the correct movement
        let amount = if is_pressed { 1.0 } else { 0.0 };
        match code {
            // Triggers
            KeyCode::KeyW | KeyCode::ArrowUp => self.amount_forward = amount,
            KeyCode::KeyS | KeyCode::ArrowDown => self.amount_backward = amount,
            KeyCode::KeyA | KeyCode::ArrowLeft => self.amount_left = amount,
            KeyCode::KeyD | KeyCode::ArrowRight => self.amount_right = amount,
            KeyCode::Space => self.amount_up = amount,
            KeyCode::ShiftLeft => self.amount_down = amount,

            // Modifiers
            KeyCode::SuperLeft => self.mods.super_left = is_pressed,
            KeyCode::SuperRight => self.mods.super_right = is_pressed,
            KeyCode::ControlLeft => self.mods.control_left = is_pressed,
            KeyCode::ControlRight => self.mods.control_right = is_pressed,
            KeyCode::AltLeft => self.mods.alt_left = is_pressed,
            KeyCode::AltRight => self.mods.alt_right = is_pressed,

            // Remainder
            _ => return,
        }
    }

    /// Handles a mouse move.
    ///
    /// # Arguments
    /// - `mouse_dx`: The movement of the mouse horizontally.
    /// - `mouse_dy`: The movement of the mouse vertically.
    pub const fn handle_mouse(&mut self, mouse_dx: f64, mouse_dy: f64) {
        self.rotate_horizontal = mouse_dx as f32;
        self.rotate_vertical = mouse_dy as f32;
    }

    /// Handles a mouse move.
    ///
    /// # Arguments
    /// - `delta`: Something describing how much has been scrolled.
    pub const fn handle_mouse_scroll(&mut self, delta: &MouseScrollDelta) {
        self.scroll = match delta {
            MouseScrollDelta::LineDelta(_, scroll) => *scroll as f64 * 100.0,
            MouseScrollDelta::PixelDelta(PhysicalPosition { y: scroll, .. }) => *scroll,
        }
    }

    /// Handles focus changed.
    #[inline(always)]
    pub const fn focus_change(&mut self, _focused: bool) {
        self.mods.reset();
        self.reset();
    }



    /// Resets all movement trackers to 0.
    ///
    /// Used to stop moving when eg focus changes or a modifier is pressed.
    ///
    /// Does NOT update [`CameraController::mods`]!
    pub const fn reset(&mut self) {
        self.amount_left = 0.0;
        self.amount_right = 0.0;
        self.amount_forward = 0.0;
        self.amount_backward = 0.0;
        self.amount_up = 0.0;
        self.amount_down = 0.0;
        self.rotate_horizontal = 0.0;
        self.rotate_vertical = 0.0;
        self.scroll = 0.0;
    }
}

// Effect
impl CameraController {
    /// Updates a given [`Camera`] to move based on the pressed keys.
    ///
    /// # Arguments
    /// - `since_last_update`: How much time has progressed since the last update.
    /// - `cam`: The [`Camera`] to update.
    pub fn update_camera(&mut self, since_last_update: Duration, cam: &mut Camera) {
        // Compute some stuff apriori
        let speed = self.speed as f64 * since_last_update.as_secs_f64();
        let sensitivity = self.sensitivity as f64 * since_last_update.as_secs_f64();

        // Move forward/backward, left/right, up/down
        let forward = cam.lookat - cam.lookfrom;
        let absforward = Vec3::new(forward.x, 0.0, forward.z).unit();
        let absup = Vec3::new(0.0, 1.0, 0.0);
        let absright = absforward.cross(absup).unit();
        cam.lookat += absforward * (self.amount_forward - self.amount_backward) * speed;
        cam.lookat += absright * (self.amount_right - self.amount_left) * speed;
        cam.lookat += absup * (self.amount_up - self.amount_down) * speed;
        cam.lookfrom = cam.lookat - forward;

        // Zoom the camera
        cam.lookfrom += (sensitivity * self.scroll).min(1.0) * forward;

        // Rotate the camera horizontally
        let backward = cam.lookfrom - cam.lookat;
        let backward = Mat3::y_rotation(1.5 * sensitivity * -self.rotate_horizontal as f64).vecmul(backward);

        // Rotate the camera vertically
        let angle = Rad::new(1.5 * sensitivity * -self.rotate_vertical as f64);
        let axis = cam.lookup.cross(backward).unit();
        let backward = backward.length() * Mat3::axis_rotation(angle, axis).vecmul(backward).unit();
        cam.lookfrom = cam.lookat + backward;

        // Reset the mouse values, as these aren't reset by the updator
        self.rotate_horizontal = 0.0;
        self.rotate_vertical = 0.0;
        self.scroll = 0.0;
    }
}
