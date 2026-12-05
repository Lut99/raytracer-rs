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


/***** HELPER FUNCTIONS *****/
/// Rotates a vector around the Y-axis.
fn rotate_y(vec: Vec3, angle: Rad) -> Vec3 {
    let (cos_theta, sin_theta) = (angle.as_fty().cos(), angle.as_fty().sin());
    let mat = Mat3::new(Vec3::new(cos_theta, 0.0, sin_theta), Vec3::new(0.0, 1.0, 0.0), Vec3::new(-sin_theta, 0.0, cos_theta));
    mat.vecmul(vec)
}

/// Rotates a vector around the given axis.
fn rotate_any(vec: Vec3, axis: Vec3, angle: Rad) -> Vec3 {
    let (cos_theta, sin_theta) = (angle.as_fty().cos(), angle.as_fty().sin());
    let one_cos_theta = 1.0 - cos_theta;
    let mat = Mat3::new(
        Vec3::new(
            axis.x * axis.x * one_cos_theta + cos_theta,
            axis.x * axis.y * one_cos_theta - axis.z * sin_theta,
            axis.x * axis.z * one_cos_theta + axis.y * sin_theta,
        ),
        Vec3::new(
            axis.x * axis.y * one_cos_theta + axis.z * sin_theta,
            axis.y * axis.y * one_cos_theta + cos_theta,
            axis.y * axis.z * one_cos_theta - axis.x * sin_theta,
        ),
        Vec3::new(
            axis.x * axis.z * one_cos_theta - axis.y * sin_theta,
            axis.y * axis.z * one_cos_theta * axis.z * sin_theta,
            axis.z * axis.z * one_cos_theta + cos_theta,
        ),
    );
    mat.vecmul(vec)
}





/***** LIBRARY *****/
pub struct CameraController {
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
    pub fn handle_key(&mut self, code: KeyCode, is_pressed: bool) {
        let amount = if is_pressed { 1.0 } else { 0.0 };
        match code {
            KeyCode::KeyW | KeyCode::ArrowUp => self.amount_forward = amount,
            KeyCode::KeyS | KeyCode::ArrowDown => self.amount_backward = amount,
            KeyCode::KeyA | KeyCode::ArrowLeft => self.amount_left = amount,
            KeyCode::KeyD | KeyCode::ArrowRight => self.amount_right = amount,
            KeyCode::Space => self.amount_up = amount,
            KeyCode::ShiftLeft => self.amount_down = amount,
            _ => return,
        }
    }

    /// Handles a mouse move.
    ///
    /// # Arguments
    /// - `mouse_dx`: The movement of the mouse horizontally.
    /// - `mouse_dy`: The movement of the mouse vertically.
    pub fn handle_mouse(&mut self, mouse_dx: f64, mouse_dy: f64) {
        self.rotate_horizontal = mouse_dx as f32;
        self.rotate_vertical = mouse_dy as f32;
    }

    /// Handles a mouse move.
    ///
    /// # Arguments
    /// - `delta`: Something describing how much has been scrolled.
    pub fn handle_mouse_scroll(&mut self, delta: &MouseScrollDelta) {
        self.scroll = match delta {
            MouseScrollDelta::LineDelta(_, scroll) => *scroll as f64 * 100.0,
            MouseScrollDelta::PixelDelta(PhysicalPosition { y: scroll, .. }) => *scroll,
        }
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
        let backward = rotate_y(backward, Rad::new(1.5 * sensitivity * -self.rotate_horizontal as f64));

        // Rotate the camera vertically
        let angle = Rad::new(1.5 * sensitivity * -self.rotate_vertical as f64);
        let axis = cam.lookup.cross(backward).unit();
        let backward = backward.length() * rotate_any(backward, axis, angle).unit();
        cam.lookfrom = cam.lookat + backward;
        cam.lookat = rotate_any(cam.lookat, axis, angle);

        // Reset the mouse values, as these aren't reset by the updator
        self.rotate_horizontal = 0.0;
        self.rotate_vertical = 0.0;
        self.scroll = 0.0;
    }
}
