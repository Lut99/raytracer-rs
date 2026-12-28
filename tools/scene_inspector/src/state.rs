//  STATE.rs
//    by Lut99
//
//  Description:
//!   Defines the application state.
//

use std::sync::Arc;
use std::time::Instant;

use log::{debug, info};
use raytracer::specifications::scene::SceneFile;
use thiserror::Error;
use winit::event::{ElementState, MouseButton, MouseScrollDelta};
use winit::event_loop::ActiveEventLoop;
use winit::keyboard::KeyCode;
use winit::window::Window;

use crate::gpu::Depth;
use crate::gpu::renderers::ui::{UiOutput, UiState};
use crate::gpu::renderers::{AxesRenderer, CameraRenderer, ObjectsRenderer, UiRenderer};
use crate::logic::camera_controller::CameraController;
use crate::logic::raycaster::Raycaster;
use crate::logic::settings::SettingsViewer;
use crate::math::Camera;
use crate::world::World;


/***** ERRORS *****/
#[derive(Debug, Error)]
pub enum Error {
    /// Failed to request a wgpu adapter.
    #[error("Failed to request WGPU adapter")]
    Adapter(#[source] wgpu::RequestAdapterError),
    /// Failed to request a wgpu device.
    #[error("Failed to request WGPU device")]
    Device(#[source] wgpu::RequestDeviceError),
    /// The surface did not have any alpha modes.
    #[error("No alpha modes for requested WGPU surface")]
    NoSurfaceAlphaModes,
    /// The surface did not have any formats.
    #[error("No formats for requested WGPU surface")]
    NoSurfaceFormats,
    /// The surface did not have any present modes.
    #[error("No present modes for requested WGPU surface")]
    NoSurfacePresentModes,
    /// Failed to create the wgpu surface.
    #[error("Failed to create WGPU surface")]
    Surface(#[source] wgpu::CreateSurfaceError),
    /// Lost the active surface.
    #[error("Active surface was lost")]
    SurfaceLost,
    #[error("Failed to load texture")]
    TextureLoad(#[source] super::gpu::texture::Error),
    #[error("Failed to create window")]
    Window(#[source] winit::error::OsError),
}

// Conversion
impl From<wgpu::RequestAdapterError> for Error {
    #[inline]
    fn from(value: wgpu::RequestAdapterError) -> Self { Self::Adapter(value) }
}
impl From<wgpu::RequestDeviceError> for Error {
    #[inline]
    fn from(value: wgpu::RequestDeviceError) -> Self { Self::Device(value) }
}
impl From<wgpu::CreateSurfaceError> for Error {
    #[inline]
    fn from(value: wgpu::CreateSurfaceError) -> Self { Self::Surface(value) }
}





/***** LIBRARY *****/
/// Defines the state of the [`App`](super::App).
pub struct State {
    // State
    /// Persistent state not in a scene file.
    settings: SettingsViewer,

    // Windows
    /// The window to render in.
    window: Arc<Window>,

    // Render structures
    /// A configuration used to create the surface.
    config: wgpu::SurfaceConfiguration,
    /// The device we use to render.
    device: wgpu::Device,
    /// The queue that we send commands to the device.
    queue: wgpu::Queue,
    /// The surface that WGPU draws to.
    surface: wgpu::Surface<'static>,
    /// Depth buffer for correctly ordering objects.
    depth_buffer: Depth,
    /// A controller for the camera.
    cam_controller: CameraController,
    /// The camera being controlled.
    cam: Camera,

    // Pipelines
    /// All of the things we want to render.
    world: World,
    /// A raycaster for checking object hovering.
    raycaster: Raycaster,
    /// The axis renderer.
    axes: AxesRenderer,
    /// The camera  renderer.
    camera: CameraRenderer,
    /// The objects renderer.
    objs: ObjectsRenderer,
    /// The UI renderer.
    ui: UiRenderer,

    // State
    /// Did we configure the surface yet?
    is_surface_configured: bool,
    /// Last time an update occurred.
    last_update: Instant,
    /// Current mouse press state.
    is_mouse_pressed: bool,
}

// Constructors
impl State {
    /// Creates a new State.
    ///
    /// # Arguments
    /// - `settings`: A [`Settings`] loaded from disk representing persistent state.
    /// - `scene`: A [`SceneFile`] to render.
    /// - `event_loop`: The [`ActiveEventLoop`] to use for creating windows.
    ///
    /// # Returns
    /// A new State.
    #[inline]
    pub async fn new(settings: SettingsViewer, scene: SceneFile, event_loop: &ActiveEventLoop) -> Result<Self, Error> {
        // Create a new window for us
        debug!(target: "State::new", "Creating window...");
        let mut window_attrs = Window::default_attributes();
        window_attrs.active = true;
        window_attrs.visible = true;
        let window = Arc::new(event_loop.create_window(window_attrs).map_err(Error::Window)?);
        let size = window.inner_size();
        debug!(target: "State::new", "Input window size: {}x{}", size.width, size.height);

        // Create a new WGPU instance
        debug!(target: "State::new", "Creating WGPU instance...");
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::PRIMARY,
            flags: Default::default(),
            memory_budget_thresholds: Default::default(),
            backend_options: Default::default(),
            display: None,
        });

        // Use that to create a surface & adapter
        debug!(target: "State::new", "Creating WGPU surface...");
        let surface = instance.create_surface(window.clone())?;
        debug!(target: "State::new", "Requesting WGPU adapter...");
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::LowPower,
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
                apply_limit_buckets: true,
            })
            .await?;

        // Create a device
        debug!(target: "State::new", "Requesting WGPU device...");
        let (device, queue): (wgpu::Device, wgpu::Queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: None,
                required_features: wgpu::Features::empty(),
                experimental_features: wgpu::ExperimentalFeatures::disabled(),
                required_limits: wgpu::Limits::default(),
                memory_hints: Default::default(),
                trace: wgpu::Trace::Off,
            })
            .await?;
        let ainfo = device.adapter_info();
        debug!(target: "State::new", "Device {:?} thru {:?}", ainfo.name, ainfo.backend);

        // Create surface configurations
        debug!(target: "State::new", "Generating surface config...");
        let surface_caps = surface.get_capabilities(&adapter);
        let surface_format = surface_caps
            .formats
            .iter()
            .find(|f| matches!(f, wgpu::TextureFormat::Rgba8UnormSrgb))
            .copied()
            .or_else(|| surface_caps.formats.get(0).copied())
            .ok_or(Error::NoSurfaceFormats)?;
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width: size.width,
            height: size.height,
            present_mode: surface_caps.present_modes.get(0).copied().ok_or(Error::NoSurfacePresentModes)?,
            alpha_mode: surface_caps.alpha_modes.get(0).copied().ok_or(Error::NoSurfaceAlphaModes)?,
            view_formats: vec![wgpu::TextureFormat::Rgba8Unorm, wgpu::TextureFormat::Rgba8UnormSrgb],
            desired_maximum_frame_latency: 2,
            color_space: wgpu::SurfaceColorSpace::Auto,
        };

        // Load the depth buffer
        let mut depth_buffer = Depth::new((config.width, config.height));
        depth_buffer.load_gpu(&device);

        // Create the camera
        let mut cam = Camera::from_scene_file(&scene);
        cam.load_gpu(&device);

        // Create the renderers from the scene
        let axes = AxesRenderer::new(&device, surface_format, cam.bind_group_layout());
        let camera = CameraRenderer::new(&device, surface_format, cam.bind_group_layout());
        let objs = ObjectsRenderer::new(&device, surface_format, cam.bind_group_layout());
        let ui = UiRenderer::new(event_loop, &window, &device, wgpu::TextureFormat::Rgba8Unorm, UiState::new(settings.view().scene.cam_speed as f32));

        // Create the world
        let mut world = World::from_scene_file(scene);
        world.load_gpu(
            &device,
            objs.light_bind_group_layout(),
            objs.trans_bind_group_layout(),
            objs.diffuse.mat_bind_group_layout(),
            objs.diffuse_light.mat_bind_group_layout(),
        );



        // Finally create self
        info!(target: "State::new", "Initialization success");
        let cam_speed = settings.view().scene.cam_speed;
        Ok(Self {
            settings,

            window,
            config,
            device,
            queue,
            surface,
            depth_buffer,
            cam_controller: CameraController::new(cam_speed, 1.0),
            cam,

            world,
            raycaster: Raycaster::new(),
            axes,
            camera,
            objs,
            ui,

            is_surface_configured: false,
            last_update: Instant::now(),
            is_mouse_pressed: false,
        })
    }
}

// State
impl State {
    /// Cleans up resources in the state that must be destroyed first.
    ///
    /// See: <https://github.com/emilk/egui/issues/7369>
    #[inline(always)]
    pub fn cleanup(&mut self) { self.ui.cleanup(); }
}

// Events
impl State {
    // Updating
    /// Handles an arbitrary window event.
    ///
    /// This is used to handle eGUI events.
    ///
    /// # Returns
    /// An [`egui_winit::EventResponse`] detailling if a repaint should happen and if the event
    /// should by handled by normal game logic instead.
    #[inline(always)]
    pub fn handle_ui_event(&mut self, _event_loop: &ActiveEventLoop, event: &winit::event::WindowEvent) -> egui_winit::EventResponse {
        // Special catch: remember if it's a mouse click event...!
        let is_mouse_click: bool = matches!(event, winit::event::WindowEvent::MouseInput { .. });

        // Handle as normal
        let res = self.ui.on_window_event(&self.window, event);

        // Trigger a mouse lost if eGUI didn't care about this click - and vice versa
        if is_mouse_click {
            self.ui.handle_focus_change(res.consumed);
        }

        // Return
        res
    }

    /// Handles the output of the UI.
    pub fn handle_ui_output(&mut self, _event_loop: &ActiveEventLoop, out: UiOutput) {
        if let Some(cam_speed) = out.cam_speed {
            self.settings.view_mut().scene.cam_speed = cam_speed as f64;
            self.cam_controller.speed = cam_speed as f64;
            debug!(target: "State::handle_ui_output", "Updated camera speed to {cam_speed}");
        }
    }

    /// Handles key presses.
    ///
    /// # Arguments
    /// - `event_loop`: The [`ActiveEventLoop`] that we can use to communicate with the rest of
    ///   the app.
    /// - `code`: The pressed key's code.
    /// - `is_pressed`: Whether the key is pressed or not.
    pub fn handle_key(&mut self, event_loop: &ActiveEventLoop, code: KeyCode, is_pressed: bool) {
        match (code, is_pressed) {
            (KeyCode::Escape, true) => event_loop.exit(),
            _ => {
                // Let other systems handle it
                self.cam_controller.handle_key(code, is_pressed);
                self.update();
            },
        }
    }

    /// Handles mouse presses.
    ///
    /// # Arguments
    /// - `event_loop`: The [`ActiveEventLoop`] that we can use to communicate with the rest of
    ///   the app.
    /// - `button`: The pressed button.
    /// - `state`: The [`MouseState`] that describes the update.
    pub fn handle_mouse(&mut self, _event_loop: &ActiveEventLoop, button: MouseButton, state: ElementState) {
        match button {
            MouseButton::Right => self.is_mouse_pressed = state.is_pressed(),
            _ => return,
        }
    }

    /// Handles mouse moves.
    ///
    /// This handles raw device events and is used for camera controls.
    /// [`State::handle_cursor_move()`] handles the higher level cursor moves used for UI
    /// interaction.
    ///
    /// # Arguments
    /// - `event_loop`: The [`ActiveEventLoop`] that we can use to communicate with the rest of
    ///   the app.
    /// - `delta`: The moved update of the mouse.
    pub fn handle_mouse_move(&mut self, _event_loop: &ActiveEventLoop, delta: (f64, f64)) {
        if self.is_mouse_pressed {
            self.cam_controller.handle_mouse(delta.0, delta.1);
        }
    }

    /// Handles cursor moves.
    ///
    /// This handles  the higher level cursor moves used for UI interaction.
    /// [`State::handle_mouse_move()`] handles raw device events and is used for camera controls.
    ///
    /// # Arguments
    /// - `event_loop`: The [`ActiveEventLoop`] that we can use to communicate with the rest of
    ///   the app.
    /// - `pos`: The current position of the mouse.
    pub fn handle_cursor_move(&mut self, _event_loop: &ActiveEventLoop, pos: winit::dpi::PhysicalPosition<f64>) {
        // if let Some(i) = self.raycaster.hittest((pos.x, pos.y), &self.cam, &self.world) {
        //     debug!("Highlighting object {:?}", self.world.objs[i])
        // }
    }

    /// Handles mouse scrolls.
    ///
    /// # Arguments
    /// - `event_loop`: The [`ActiveEventLoop`] that we can use to communicate with the rest of
    ///   the app.
    /// - `delta`: A [`MouseScrollDelta`] describing the move.
    pub fn handle_mouse_scroll(&mut self, _event_loop: &ActiveEventLoop, delta: MouseScrollDelta) { self.cam_controller.handle_mouse_scroll(&delta); }

    /// Handles focus changes.
    ///
    /// # Arguments
    /// - `event_loop`: The [`ActiveEventLoop`] that we can use to communicate with the rest of
    ///   the app.
    /// - `focused`: Whether or not we gained focus (true) or lost it (false).
    pub fn handle_focus_change(&mut self, _event_loop: &ActiveEventLoop, focused: bool) {
        self.cam_controller.focus_change(focused);
        self.ui.handle_focus_change(focused);
    }

    /// Handles a resize of the internal window.
    pub fn resize(&mut self) {
        let inner_size = self.window.inner_size();
        if inner_size.width == 0 || inner_size.height == 0 {
            return;
        }

        // Update the GPU resources
        self.config.width = inner_size.width;
        self.config.height = inner_size.height;
        self.depth_buffer = Depth::new((inner_size.width, inner_size.height));
        self.depth_buffer.load_gpu(&self.device);
        self.surface.configure(&self.device, &self.config);
        self.is_surface_configured = true;

        // Also update the camera
        self.cam.proj.resize((inner_size.width, inner_size.height));
        self.cam.sync_gpu(&self.queue);

        // And the UI
        self.ui.resize(&self.window, &self.queue);
    }

    /// Updates the state.
    pub fn update(&mut self) {
        let since_last_update = self.last_update.elapsed();
        self.last_update = Instant::now();

        self.cam_controller.update_camera(since_last_update, &mut self.cam);
        self.cam.sync_gpu(&self.queue);
    }


    // Rendering
    /// Renders a new frame to the internal window.
    pub fn render(&mut self, event_loop: &ActiveEventLoop) -> Result<(), Error> {
        self.window.request_redraw();

        // Render only when the surface is configured
        if !self.is_surface_configured {
            return Ok(());
        }

        // Get the texture to render to.
        let output = match self.surface.get_current_texture() {
            // Succes states
            wgpu::CurrentSurfaceTexture::Success(tex) | wgpu::CurrentSurfaceTexture::Suboptimal(tex) => tex,

            // Frames we miss
            wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Occluded | wgpu::CurrentSurfaceTexture::Validation => return Ok(()),

            // Frames we need to update for
            wgpu::CurrentSurfaceTexture::Outdated => {
                self.surface.configure(&self.device, &self.config);
                return Ok(());
            },

            // Finally, error frames
            wgpu::CurrentSurfaceTexture::Lost => return Err(Error::SurfaceLost),
        };



        // Create a view to the surface texture
        let view =
            output.texture.create_view(&wgpu::TextureViewDescriptor { format: Some(wgpu::TextureFormat::Rgba8UnormSrgb), ..Default::default() });

        // Build the encoder that creates the command buffer for rendering
        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("render encoder") });
        {
            // Create the render pass
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("3D render pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color { r: 0.1, g: 0.2, b: 0.3, a: 1.0 }), store: wgpu::StoreOp::Store },
                })],
                depth_stencil_attachment: Some(self.depth_buffer.attachment()),
                occlusion_query_set: None,
                timestamp_writes: None,
                multiview_mask: None,
            });

            // Record the renderers
            self.axes.record_on(&self.cam, &mut render_pass);
            self.camera.record_on(&self.cam, &mut render_pass);
            self.objs.record_on(&self.cam, &self.world, &mut render_pass);
        }
        self.queue.submit([encoder.finish()]);



        // Create a view to the surface texture
        let view = output.texture.create_view(&wgpu::TextureViewDescriptor { format: Some(wgpu::TextureFormat::Rgba8Unorm), ..Default::default() });

        // Do a second command encoder using a NON-SRGB view on the output texture (for the UI, who
        // prefers the linear space)
        let out: UiOutput;
        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("render encoder") });
        {
            // Create the render pass
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("ui render pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
                })],
                depth_stencil_attachment: Some(self.depth_buffer.attachment()),
                occlusion_query_set: None,
                timestamp_writes: None,
                multiview_mask: None,
            });

            // Set the viewport
            render_pass.set_viewport(0.0, 0.0, self.config.width as f32, self.config.height as f32, 0.0, 1.0);

            // Record the renderers
            out = self.ui.record_on(&self.window, &self.device, &self.queue, &mut render_pass);
        }
        self.queue.submit([encoder.finish()]);



        // Notify the window that we're about to present (and then do so)
        self.window.pre_present_notify();
        self.queue.present(output);

        // Done - but not before handling UI output
        self.handle_ui_output(event_loop, out);
        Ok(())
    }
}
