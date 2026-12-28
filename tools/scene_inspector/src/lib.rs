//  LIB.rs
//    by Lut99
//
//  Description:
//!   Defines everything except the entrypoint of the scene_inspector.
//!
//!   Thanks to <https://sotrh.github.io/learn-wgpu> for getting us started!
//

// Modules
pub mod gpu;
pub mod logic;
pub mod math;
pub mod spec;
pub mod state;
pub mod world;

// Imports
use std::path::PathBuf;

use error_trace::{ErrorTrace as _, toplevel};
use log::{debug, error, info};
use raytracer::specifications::Loadable as _;
use raytracer::specifications::scene::SceneFile;
pub use state::State;
use winit::application::ApplicationHandler;
use winit::event::{DeviceEvent, DeviceId, KeyEvent, WindowEvent};
use winit::event_loop::ActiveEventLoop;
use winit::keyboard::PhysicalKey;
use winit::window::WindowId;

use crate::logic::settings::Settings;


/***** LIBRARY *****/
/// Defines the toplevel application struct that handles everything.
pub struct App {
    /// The path, if any, of a specific settings file to load.
    settings: Option<PathBuf>,
    /// The path to the scene file to load.
    scene:    PathBuf,
    /// The render state of the app.
    state:    Option<State>,
}

// Constructors
impl App {
    /// Constructor for the App.
    ///
    /// # Arguments
    /// - `settings`: The path, if any, of a specific settings file to load.
    /// - `scene`: The path of the scene file to load.
    ///
    /// # Returns
    /// A new instance of an App.
    pub fn new(settings: Option<PathBuf>, scene: PathBuf) -> Self { Self { settings, scene, state: None } }
}

// Interfaces
impl ApplicationHandler<State> for App {
    #[inline]
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        info!("Resuming App...");

        // Create a new state with that window and that's it
        if self.state.is_none() {
            let settings = match Settings::from_path_or_any_default(self.settings.as_ref()) {
                Ok(settings) => settings,
                Err(err) => {
                    error!("{}", err.trace());
                    error!("Using default settings instead");
                    Settings::default()
                },
            };

            debug!("Loading scene file {:?}...", self.scene);
            let scene_path = match self.scene.canonicalize() {
                Ok(scene) => scene,
                Err(err) => {
                    error!("{}", toplevel!(("Failed to canonicalize {:?}", self.scene), err));
                    error!("Not loading state...");
                    return;
                },
            };
            debug!("Resolved {:?} as {scene_path:?}", self.scene);
            let mut scene: SceneFile = match SceneFile::from_path(&scene_path) {
                Ok(scene) => scene,
                Err(err) => {
                    error!("{}", err.trace());
                    error!("Not loading state...");
                    return;
                },
            };
            // Load external files
            for (i, obj) in scene.objects.iter_mut().enumerate() {
                if let Err(err) = obj.load(scene_path.parent().unwrap_or(&scene_path)) {
                    error!("{}", toplevel!(("Failed to load external references in object {i}"), err));
                    error!("Not loading state...");
                    return;
                }
            }

            debug!("Creating state...");
            self.state = match pollster::block_on(State::new(settings.into_viewer(scene_path), scene, event_loop)) {
                Ok(state) => Some(state),
                Err(err) => {
                    error!("{}", toplevel!(("Failed to create state"), err));
                    return;
                },
            };
        }
    }

    #[inline]
    fn user_event(&mut self, _event_loop: &ActiveEventLoop, event: State) {
        // Receive the new, updated state
        self.state = Some(event);
    }

    #[inline]
    fn device_event(&mut self, event_loop: &ActiveEventLoop, _device_id: DeviceId, event: DeviceEvent) {
        // Extract the internal state, or do nothing
        let Some(state) = &mut self.state else { return };

        // Match on the event
        match event {
            DeviceEvent::MouseMotion { delta } => state.handle_mouse_move(event_loop, delta),
            _ => return,
        }
    }

    #[inline]
    fn window_event(&mut self, event_loop: &ActiveEventLoop, _window_id: WindowId, event: WindowEvent) {
        // Extract the internal state, or do nothing
        let Some(state) = &mut self.state else { return };

        // First check if eGUI wants to hijack the events
        let res = state.handle_ui_event(event_loop, &event);
        if res.consumed {
            // Render if requested!
            if res.repaint {
                state.update();
                if let Err(err) = state.render(event_loop) {
                    error!("{}", toplevel!(("Failed to run a render pass"), err));
                    event_loop.exit();
                }
            }
            return;
        }

        // Match the event sent
        match event {
            WindowEvent::CloseRequested => {
                state.cleanup();
                event_loop.exit()
            },
            WindowEvent::Resized(_) => state.resize(),
            WindowEvent::RedrawRequested => {
                state.update();
                if let Err(err) = state.render(event_loop) {
                    error!("{}", toplevel!(("Failed to run a render pass"), err));
                    state.cleanup();
                    event_loop.exit();
                }
            },
            WindowEvent::KeyboardInput { event: KeyEvent { physical_key: PhysicalKey::Code(code), state: key_state, .. }, .. } => {
                state.handle_key(event_loop, code, key_state.is_pressed());
            },
            WindowEvent::MouseInput { button, state: mstate, .. } => {
                state.handle_mouse(event_loop, button, mstate);
            },
            WindowEvent::CursorMoved { position, .. } => {
                state.handle_cursor_move(event_loop, position);
            },
            WindowEvent::MouseWheel { delta, .. } => {
                state.handle_mouse_scroll(event_loop, delta);
            },
            WindowEvent::Focused(focused) => {
                state.handle_focus_change(event_loop, focused);
            },

            _ => return,
        }
    }
}
