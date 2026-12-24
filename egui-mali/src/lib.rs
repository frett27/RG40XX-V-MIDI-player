//! Run [egui](https://docs.rs/egui) full screen on Linux consoles and boards
//! with a Mali GPU, without X11 or Wayland.
//!
//! ```no_run
//! let display = egui_mali::Display::open(&egui_mali::Options::default())?;
//! println!("Drawn by {}", display.gpu());
//! display.run(|ui| {
//!     ui.label("Hello");
//! })?;
//! # Ok::<(), egui_mali::Error>(())
//! ```
//!
//! The usual functions of [`egui::Context`] work, from any thread:
//! `request_repaint` draws again, and `send_viewport_cmd` with
//! [`egui::ViewportCommand::Close`] ends [`Display::run`].
//!
//! The crate reads no input device: see [`Events`].

mod egl;
mod fbdev;
mod gbm;
mod kms;
mod wake;

use std::fmt;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

use egui::{Context, Event, RawInput, Rect, Ui, Vec2, ViewportCommand, ViewportId};
use egui_glow::{glow, Painter};
use glow::HasContext as _;

use wake::Wake;

/// Shortest time between two passes when nothing new is drawn. Otherwise the
/// screen gives the pace.
const IDLE_PACE: Duration = Duration::from_millis(16);

/// How to reach the screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Backend {
    /// `Kms` if there is a screen for it, else `Framebuffer`.
    #[default]
    Auto,
    /// KMS/DRM, with the open source driver: `panfrost` or `lima` in the
    /// kernel, and Mesa. Works with the other GPUs that Mesa supports.
    Kms,
    /// `/dev/fb0`, with the `libEGL.so.1` of ARM. For the old kernels of the
    /// manufacturers, which have no KMS/DRM.
    Framebuffer,
}

#[derive(Clone, Debug)]
pub struct Options {
    pub backend: Backend,
    /// KMS only: the name of the output, for example `HDMI-A-1`. By default a
    /// built-in screen is preferred to an external one.
    pub output: Option<String>,
    /// Pixels per egui point.
    pub scale: f32,
    /// Behind the interface.
    pub background: egui::Color32,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            backend: Backend::Auto,
            output: None,
            scale: 1.0,
            background: egui::Color32::BLACK,
        }
    }
}

#[derive(Debug)]
pub struct Error(String);

impl Error {
    pub(crate) fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }

    /// Say what failed, before the cause.
    pub(crate) fn during<E: fmt::Display>(what: &str) -> impl FnOnce(E) -> Self + '_ {
        move |cause| Self(format!("{what}: {cause}"))
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

/// A screen, with OpenGL ES ready in the thread that opened it.
trait Screen {
    /// In pixels.
    fn size(&self) -> [u32; 2];
    fn egl(&self) -> &egl::Egl;
    /// Show what was drawn. May wait for the screen.
    fn present(&mut self) -> Result<()>;
}

/// Gives egui the events of input devices, from any thread.
#[derive(Clone)]
pub struct Events {
    sender: Sender<Event>,
    context: Context,
}

impl Events {
    pub fn send(&self, event: Event) {
        // Fails only once the display is closed.
        if self.sender.send(event).is_ok() {
            self.context.request_repaint();
        }
    }
}

/// The whole screen. Dropping it gives the screen back.
pub struct Display {
    // Fields are dropped in this order: OpenGL goes before its screen.
    painter: PainterGuard,
    screen: Box<dyn Screen>,
    context: Context,
    wake: Arc<Wake>,
    events: Events,
    received: Receiver<Event>,
    options: Options,
    gpu: String,
}

impl Display {
    /// Take the screen. Fails if a desktop or another program holds it, or if
    /// the graphics driver is missing.
    pub fn open(options: &Options) -> Result<Self> {
        let output = options.output.as_deref();
        let screen: Box<dyn Screen> = match options.backend {
            Backend::Kms => Box::new(kms::Kms::open(output)?),
            Backend::Framebuffer => Box::new(fbdev::Framebuffer::open()?),
            Backend::Auto => match kms::Kms::open(output) {
                Ok(screen) => Box::new(screen),
                Err(kms) => Box::new(fbdev::Framebuffer::open().map_err(|framebuffer| {
                    Error::new(format!("KMS: {kms}. Framebuffer: {framebuffer}"))
                })?),
            },
        };

        // Safety: `screen` made its context current in this thread, and the
        // functions come from the driver of that context.
        let gl =
            unsafe { glow::Context::from_loader_function_cstr(|name| screen.egl().function(name)) };
        let gpu = unsafe { gl.get_parameter_string(glow::RENDERER) };
        let painter = Painter::new(Arc::new(gl), "", None, false).map_err(Error::during("egui"))?;

        let context = Context::default();
        let wake = Arc::new(Wake::default());
        let to_wake = wake.clone();
        context.set_request_repaint_callback(move |request| to_wake.after(request.delay));
        let (sender, received) = mpsc::channel();
        Ok(Self {
            painter: PainterGuard(painter),
            screen,
            events: Events {
                sender,
                context: context.clone(),
            },
            context,
            wake,
            received,
            options: options.clone(),
            gpu,
        })
    }

    /// To set the fonts and the style before [`run`](Self::run), or to ask for
    /// a repaint from another thread.
    pub fn context(&self) -> &Context {
        &self.context
    }

    /// Name given by the driver. `llvmpipe` means that there is no GPU driver,
    /// and that the processor draws.
    pub fn gpu(&self) -> &str {
        &self.gpu
    }

    /// In pixels.
    pub fn size(&self) -> [u32; 2] {
        self.screen.size()
    }

    pub fn events(&self) -> Events {
        self.events.clone()
    }

    /// Draw `ui` each time it is needed, until [`ViewportCommand::Close`].
    pub fn run(mut self, mut ui: impl FnMut(&mut Ui)) -> Result<()> {
        let start = Instant::now();
        let mut shown = Vec::new();
        self.wake.after(Duration::ZERO);
        loop {
            self.wake.wait();
            let pass_start = Instant::now();
            let input = self.input(start.elapsed());
            let mut output = self.context.run_ui(input, &mut ui);

            let mut is_closing = false;
            if let Some(viewport) = output.viewport_output.get(&ViewportId::ROOT) {
                is_closing = viewport.commands.contains(&ViewportCommand::Close);
                self.wake.after(viewport.repaint_delay);
            }
            if is_closing {
                // egui checks that they are not forgotten.
                output.textures_delta.clear();
                return Ok(());
            }

            // egui makes two passes for each request, and the second one is
            // often the same.
            if output.shapes == shown && output.textures_delta.is_empty() {
                self.wake.not_before(pass_start + IDLE_PACE);
                continue;
            }
            shown.clone_from(&output.shapes);
            let scale = output.pixels_per_point;
            let primitives = self.context.tessellate(output.shapes, scale);
            let size = self.screen.size();
            let painter = &mut self.painter.0;
            painter.clear(size, self.options.background.to_normalized_gamma_f32());
            painter.paint_and_update_textures(size, scale, &primitives, &mut output.textures_delta);
            self.screen.present()?;
        }
    }

    fn input(&self, time: Duration) -> RawInput {
        let [width, height] = self.screen.size();
        let points = Vec2::new(width as f32, height as f32) / self.options.scale;
        let mut input = RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, points)),
            max_texture_side: Some(self.painter.0.max_texture_side()),
            time: Some(time.as_secs_f64()),
            events: self.received.try_iter().collect(),
            ..RawInput::default()
        };
        let viewport = input.viewports.entry(ViewportId::ROOT).or_default();
        viewport.native_pixels_per_point = Some(self.options.scale);
        viewport.focused = Some(true);
        input
    }
}

/// egui_glow wants its painter destroyed while OpenGL still works.
struct PainterGuard(Painter);

impl Drop for PainterGuard {
    fn drop(&mut self) {
        self.0.destroy();
    }
}
