//  UI - UI.rs
//    by Lut99
//
//  Description:
//!   Part of the UI not doing GPU stuff but rather implementing [`egui`].
//

use egui::{Color32, Shadow};

use super::UiRenderer;


/***** HELPERS *****/
/// The possible top menus.
#[derive(Eq, PartialEq)]
enum TopMenu {
    Camera,
}





/***** AUXILLARY *****/
/// The (mutable) state of the UI to render.
pub struct UiState {
    // Output
    /// New camera speed.
    cam_speed: f32,

    // Viewable
    /// The currently opened top pane menu, if any.
    top_menu: Option<TopMenu>,
}

// Constructors
impl UiState {
    pub const fn new(cam_speed: f32) -> Self { Self { cam_speed, top_menu: None } }
}

// UI state
impl UiState {
    /// The user has moved focus to/away from the UI.
    pub fn handle_focus_change(&mut self, focused: bool) {
        if !focused {
            self.top_menu = None;
        }
    }
}



/// The output commands of the UI - changes things about the state of the renderer.
pub struct UiOutput {
    // Any update to the camera speed.
    pub cam_speed: Option<f32>,
}

impl Default for UiOutput {
    #[inline(always)]
    fn default() -> Self { Self::new() }
}
impl UiOutput {
    #[inline(always)]
    pub const fn new() -> Self { Self { cam_speed: None } }
}





/***** IMPLS *****/
impl UiRenderer {
    /// Draws the UI.
    ///
    /// # Arguments
    /// - `ui`: The [`egui::Ui`] to draw on.
    pub(super) fn draw_ui(state: &mut UiState, ui: &mut egui::Ui) -> UiOutput {
        let mut out = UiOutput::new();

        // SETTINGS
        ui.style_mut().visuals.override_text_color = Some(Color32::WHITE);

        // TOP BAR
        ui.columns(1, |columns| {
            columns[0].vertical_centered(|ui| {
                egui::Frame::new()
                    .inner_margin(5.0)
                    .outer_margin(egui::Margin { left: 5, top: 5, right: 5, bottom: 0 })
                    // .corner_radius(15.0)
                    .fill(Color32::from_rgba_unmultiplied(75, 75, 75, 255))
                    .shadow(Shadow { offset: [5, 5], blur: 2, spread: 0, color: Color32::from_rgba_unmultiplied(0, 0, 0, 200) })
                    .show(ui, |ui| {
                        ui.style_mut().override_text_style = Some(egui::TextStyle::Heading);
                        if ui.button("🎥").on_hover_text("Camera settings").clicked() {
                            if state.top_menu != Some(TopMenu::Camera) {
                                state.top_menu = Some(TopMenu::Camera);
                            } else {
                                state.top_menu = None;
                            }
                        }
                    });
            });
        });

        // TOP BAR - MENU
        match state.top_menu {
            Some(TopMenu::Camera) => {
                ui.columns(1, |columns| {
                    columns[0].vertical_centered(|ui| {
                        let old_cam_speed = state.cam_speed;
                        egui::Frame::new()
                            .inner_margin(5.0)
                            .outer_margin(egui::Margin { left: 5, top: 0, right: 5, bottom: 0 })
                            // .corner_radius(15.0)
                            .fill(Color32::from_rgba_unmultiplied(100, 100, 100, 255))
                            .shadow(Shadow { offset: [5, 5], blur: 2, spread: 0, color: Color32::from_rgba_unmultiplied(0, 0, 0, 200) })
                            .show(ui, |ui| ui.add(egui::Slider::new(&mut state.cam_speed, 0.0..=250.0).text("Camera speed")));
                        if old_cam_speed != state.cam_speed {
                            out.cam_speed = Some(state.cam_speed);
                        }
                    });
                });
            },
            None => {},
        }

        // Done
        out
    }
}
