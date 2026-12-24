//! Display for tests under muOS: its kernel has no KMS/DRM, but its Mali driver
//! draws straight to the framebuffer. Only built with `--cfg muos`.

use std::cell::Cell;
use std::error::Error;
use std::ffi::{c_void, CStr};
use std::num::NonZeroU32;
use std::rc::{Rc, Weak};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::time::Duration;

use khronos_egl as egl;
use slint::platform::femtovg_renderer::{FemtoVGRenderer, OpenGLInterface};
use slint::platform::{EventLoopProxy, Platform, Renderer, WindowAdapter, WindowEvent};
use slint::{EventLoopError, PhysicalSize, PlatformError, Window};

const WIDTH: u16 = 640;
const HEIGHT: u16 = 480;
/// Both EGL and OpenGL ES are in this library of the driver.
const DRIVER: &str = "libEGL.so.1";

type Egl = egl::DynamicInstance<egl::EGL1_4>;
type BoxError = Box<dyn Error + Send + Sync>;

/// Draw on the framebuffer from now on. To be called before the first window.
pub fn install() -> Result<(), Box<dyn Error>> {
    let (sender, received) = mpsc::channel();
    let renderer = FemtoVGRenderer::new(Screen::open()?)?;
    let window = Rc::new_cyclic(|weak: &Weak<FbWindow>| FbWindow {
        window: Window::new(weak.clone()),
        renderer,
        needs_redraw: Cell::new(true),
    });
    slint::platform::set_platform(Box::new(Fbdev {
        window,
        sender,
        received,
    }))?;
    Ok(())
}

enum Task {
    Run(Box<dyn FnOnce() + Send>),
    Quit,
}

struct Fbdev {
    window: Rc<FbWindow>,
    sender: Sender<Task>,
    received: Receiver<Task>,
}

impl Platform for Fbdev {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, PlatformError> {
        let window = self.window.clone();
        window.window.dispatch_event(WindowEvent::Resized {
            size: window.size().to_logical(1.0),
        });
        Ok(window)
    }

    fn run_event_loop(&self) -> Result<(), PlatformError> {
        loop {
            slint::platform::update_timers_and_animations();
            if self.window.needs_redraw.take() {
                self.window.renderer.render()?;
            }
            let wait =
                if self.window.needs_redraw.get() || self.window.window.has_active_animations() {
                    Duration::ZERO
                } else {
                    slint::platform::duration_until_next_timer_update().unwrap_or(Duration::MAX)
                };
            let mut task = match self.received.recv_timeout(wait) {
                Ok(task) => Some(task),
                Err(RecvTimeoutError::Timeout) => None,
                Err(RecvTimeoutError::Disconnected) => return Ok(()),
            };
            while let Some(current) = task {
                match current {
                    Task::Run(function) => function(),
                    Task::Quit => return Ok(()),
                }
                task = self.received.try_recv().ok();
            }
        }
    }

    fn new_event_loop_proxy(&self) -> Option<Box<dyn EventLoopProxy>> {
        Some(Box::new(Proxy(self.sender.clone())))
    }
}

struct Proxy(Sender<Task>);

impl EventLoopProxy for Proxy {
    fn quit_event_loop(&self) -> Result<(), EventLoopError> {
        self.0
            .send(Task::Quit)
            .map_err(|_| EventLoopError::EventLoopTerminated)
    }

    fn invoke_from_event_loop(
        &self,
        function: Box<dyn FnOnce() + Send>,
    ) -> Result<(), EventLoopError> {
        self.0
            .send(Task::Run(function))
            .map_err(|_| EventLoopError::EventLoopTerminated)
    }
}

struct FbWindow {
    window: Window,
    renderer: FemtoVGRenderer,
    needs_redraw: Cell<bool>,
}

impl WindowAdapter for FbWindow {
    fn window(&self) -> &Window {
        &self.window
    }

    fn size(&self) -> PhysicalSize {
        PhysicalSize::new(WIDTH.into(), HEIGHT.into())
    }

    fn renderer(&self) -> &dyn Renderer {
        &self.renderer
    }

    fn request_redraw(&self) {
        self.needs_redraw.set(true);
    }
}

/// `fbdev_window` of the Mali driver.
#[repr(C)]
struct NativeWindow {
    width: u16,
    height: u16,
}

struct Screen {
    egl: Egl,
    display: egl::Display,
    surface: egl::Surface,
    context: egl::Context,
    /// The driver keeps a pointer to it.
    _native: Box<NativeWindow>,
    driver: libloading::Library,
}

impl Screen {
    fn open() -> Result<Self, Box<dyn Error>> {
        // Safety: this is the graphics driver of the system, and `native` has
        // the layout it expects and lives as long as the surface.
        unsafe {
            let driver = libloading::Library::new(DRIVER)?;
            let egl = Egl::load_required_from_filename(DRIVER)
                .map_err(|error| format!("{DRIVER}: {error:?}"))?;
            let display = egl
                .get_display(egl::DEFAULT_DISPLAY)
                .ok_or("No EGL display")?;
            egl.initialize(display)?;
            egl.bind_api(egl::OPENGL_ES_API)?;
            let attributes = [
                egl::SURFACE_TYPE,
                egl::WINDOW_BIT,
                egl::RENDERABLE_TYPE,
                egl::OPENGL_ES2_BIT,
                egl::RED_SIZE,
                8,
                egl::GREEN_SIZE,
                8,
                egl::BLUE_SIZE,
                8,
                egl::ALPHA_SIZE,
                8,
                egl::STENCIL_SIZE,
                8,
                egl::NONE,
            ];
            let config = egl
                .choose_first_config(display, &attributes)?
                .ok_or("No suitable EGL configuration")?;
            let mut native = Box::new(NativeWindow {
                width: WIDTH,
                height: HEIGHT,
            });
            let window = std::ptr::from_mut(&mut *native).cast::<c_void>();
            let surface = egl.create_window_surface(display, config, window, None)?;
            let version = [egl::CONTEXT_CLIENT_VERSION, 2, egl::NONE];
            let context = egl.create_context(display, config, None, &version)?;
            // The renderer reads the OpenGL version before `ensure_current`.
            egl.make_current(display, Some(surface), Some(surface), Some(context))?;
            Ok(Self {
                egl,
                display,
                surface,
                context,
                _native: native,
                driver,
            })
        }
    }
}

// Safety: `ensure_current` makes our only context current in this thread, and
// the functions come from the driver that made it.
unsafe impl OpenGLInterface for Screen {
    fn ensure_current(&self) -> Result<(), BoxError> {
        let surface = Some(self.surface);
        self.egl
            .make_current(self.display, surface, surface, Some(self.context))?;
        Ok(())
    }

    fn swap_buffers(&self) -> Result<(), BoxError> {
        self.egl.swap_buffers(self.display, self.surface)?;
        Ok(())
    }

    fn resize(&self, _width: NonZeroU32, _height: NonZeroU32) -> Result<(), BoxError> {
        Ok(())
    }

    fn get_proc_address(&self, name: &CStr) -> *const c_void {
        // EGL 1.4 only promises the extensions, so look in the library first.
        let symbol = unsafe {
            self.driver
                .get::<*const c_void>(name.to_bytes_with_nul())
                .map(|symbol| symbol.try_as_raw_ptr())
        };
        match symbol {
            Ok(Some(address)) => address.cast_const(),
            _ => name
                .to_str()
                .ok()
                .and_then(|name| self.egl.get_proc_address(name))
                .map_or(std::ptr::null(), |function| function as *const c_void),
        }
    }
}
